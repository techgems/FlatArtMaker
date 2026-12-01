import type {
  ColourPreview,
  EditLog,
  EditOp,
  EngineClient,
  OutputColourId,
  Rgb,
  Settings,
} from '../engine';
import type { SessionSource } from '../session';
import type { Cell } from './canvas-view.svelte';
import { toOklab } from './utils/colour';
import {
  EMPTY_LOG,
  canRedo,
  canUndo,
  nextOutputId,
  pins,
  push,
  redo,
  undo,
} from './utils/edit-log';
import { applyLocally } from './utils/optimistic';

/** The most output colours an image can have (SPEC "Colour count"). An SVG has no limit. */
export const MAX_COLOURS = 16;

/** What the editor reads from and commits to: the session. */
export interface EditorSource {
  readonly client: EngineClient;
  /** What the project starts from: an SVG's colours have no limit and no count. */
  readonly source: SessionSource;
  readonly settings: Settings | null;
  readonly edits: EditLog;
  /** The latest colour mapping, without tracing. */
  readonly colours: ColourPreview | null;
  update(settings: Settings): void;
  applyEdits(edits: EditLog): void;
}

/** What a click with the eyedropper does with the picked colour. */
export type Eyedropper = { readonly kind: 'add' } | { readonly kind: 'pin' };

/** The colour menu that opens on a clicked area. */
export interface AreaMenu {
  /** The clicked source-image cell. */
  readonly cell: Cell;
  /** Where to show the menu, in the canvas's own pixels. */
  readonly x: number;
  readonly y: number;
}

export interface EditorOptions {
  /** How long edits must stop before the engine re-runs. */
  readonly delayMs?: number;
  /** Called after Confirm hands the draft to the session. */
  readonly onconfirm?: () => void;
}

function message(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * The "Edit colours" modal. It works on a draft of the edit log (and of
 * the colour count). Each edit shows at once, applied locally, and the
 * engine's colour stages confirm it a moment later; nothing is traced or
 * meshed until Confirm hands the draft to the session. Cancel puts the
 * engine back as the session had it.
 */
export class ColourEditor {
  isOpen = $state(false);
  draft = $state.raw<EditLog>(EMPTY_LOG);
  /** The user's "Output colours" count. */
  count = $state(8);
  preview = $state.raw<ColourPreview | null>(null);
  /** The detected label map, for highlighting a detected colour. */
  detected = $state.raw<Uint16Array | null>(null);
  refreshing = $state(false);
  error = $state<string | null>(null);

  /** The area whose colour menu is open. */
  menu = $state.raw<AreaMenu | null>(null);
  /** Where the New colour form is open: under "Colours in use", or in the area menu. */
  newColourIn = $state<'panel' | 'menu' | null>(null);
  /** The colour last painted with, which shift-drag paints with. */
  paintColour = $state<OutputColourId | null>(null);
  eyedropper = $state.raw<Eyedropper | null>(null);
  /** The chip whose details are open. */
  selected = $state<OutputColourId | null>(null);
  /** The detected colour whose pixels are highlighted. */
  hoverDetected = $state<number | null>(null);
  /** "Reset mapping" also clears painted areas. */
  resetClearsPaint = $state(false);
  /** The detected colour whose target picker is open. */
  targetFor = $state<number | null>(null);

  readonly #source: EditorSource;
  readonly #delayMs: number;
  readonly #onconfirm: () => void;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** Bumped by every change; an older preview is dropped. */
  #generation = 0;
  /** Detection depends on the pins; its labels are fetched again when they change. */
  #pinsKey = '';

  constructor(source: EditorSource, options: EditorOptions = {}) {
    this.#source = source;
    this.#delayMs = options.delayMs ?? 120;
    this.#onconfirm = options.onconfirm ?? (() => undefined);
  }

  get canUndo(): boolean {
    return canUndo(this.draft);
  }

  get canRedo(): boolean {
    return canRedo(this.draft);
  }

  get palette(): ColourPreview['mapped']['palette'] | null {
    return this.preview?.mapped.palette ?? null;
  }

  /** Whether the 16-colour limit applies: only to an image. */
  get limited(): boolean {
    return this.#source.source === 'image';
  }

  get atLimit(): boolean {
    return this.limited && (this.palette?.colours.length ?? 0) >= MAX_COLOURS;
  }

  /** B = 0: there is no base colour to set. */
  get noBase(): boolean {
    return this.#source.settings?.baseHeight === undefined;
  }

  /** Opens on a copy of the session's work. */
  open(): void {
    const settings = this.#source.settings;
    if (settings === null) return;
    this.draft = this.#source.edits;
    this.count = settings.advanced.outputColours;
    this.preview = this.#source.colours;
    this.detected = null;
    this.#pinsKey = '';
    this.error = null;
    this.#resetTools();
    this.isOpen = true;
    void this.#refresh();
  }

  /** Adds an edit to the draft. It shows at once; the engine follows. */
  apply(op: EditOp): void {
    if (this.preview) this.preview = applyLocally(this.preview, op, this.detected);
    this.#set(push(this.draft, op));
  }

  undo(): void {
    this.#set(undo(this.draft));
  }

  redo(): void {
    this.#set(redo(this.draft));
  }

  setCount(count: number): void {
    const next = Math.min(MAX_COLOURS, Math.max(1, Math.round(count)));
    if (!Number.isFinite(count) || next === this.count) return;
    this.count = next;
    this.#schedule();
  }

  /** Adds an output colour and returns its ID, or `null` at the limit. */
  addColour(display: Rgb): OutputColourId | null {
    if (this.atLimit) return null;
    const id = nextOutputId(this.draft);
    this.apply({ op: 'addOutput', id, display });
    return id;
  }

  /** Paints the area under `cell` with `colour` (the last colour used if left out). */
  paint(cell: Cell, colour: OutputColourId | null = this.paintColour): void {
    this.menu = null;
    if (this.newColourIn === 'menu') this.newColourIn = null;
    if (colour === null) return;
    this.paintColour = colour;
    this.apply({ op: 'paintRegion', at: { x: cell.x + 0.5, y: cell.y + 0.5 }, colour });
  }

  /** Adds a colour and paints the area under `cell` with it. */
  paintNew(cell: Cell, display: Rgb): void {
    const id = this.addColour(display);
    if (id !== null) this.paint(cell, id);
  }

  openMenu(menu: AreaMenu): void {
    this.eyedropper = null;
    if (this.newColourIn === 'menu') this.newColourIn = null;
    this.menu = menu;
  }

  /** Uses a colour picked with the eyedropper. */
  pick(colour: Rgb): void {
    const target = this.eyedropper;
    this.eyedropper = null;
    if (target === null) return;
    switch (target.kind) {
      case 'add': {
        const id = this.addColour(colour);
        if (id !== null) this.selected = id;
        break;
      }
      case 'pin':
        this.apply({ op: 'pinDetected', colour: toOklab(colour) });
        break;
      default: {
        const unknown: never = target;
        throw new Error(`Unknown eyedropper target ${JSON.stringify(unknown)}`);
      }
    }
  }

  /** Moves output colour `id` to just before `before` (or to the end), so its slot changes. */
  move(id: OutputColourId, before: OutputColourId | null): void {
    const order = (this.palette?.colours ?? []).map((c) => c.id).filter((c) => c !== id);
    const at = before === null ? order.length : order.indexOf(before);
    if (at < 0) return;
    order.splice(at, 0, id);
    const current = (this.palette?.colours ?? []).map((c) => c.id);
    if (order.every((c, i) => c === current[i])) return;
    this.apply({ op: 'reorder', order });
  }

  /** Closes the area menu, the eyedropper or a colour popover; false if none was open. */
  leaveTool(): boolean {
    const was =
      this.menu !== null ||
      this.eyedropper !== null ||
      this.newColourIn !== null ||
      this.selected !== null;
    this.menu = null;
    this.eyedropper = null;
    this.newColourIn = null;
    this.selected = null;
    return was;
  }

  /** Commits the draft to the session, which saves and re-runs it. */
  confirm(): void {
    if (!this.isOpen) return;
    this.#stop();
    const settings = this.#source.settings;
    if (settings && settings.advanced.outputColours !== this.count) {
      this.#source.update({
        ...settings,
        advanced: { ...settings.advanced, outputColours: this.count },
      });
    }
    this.#source.applyEdits(this.draft);
    this.isOpen = false;
    this.#onconfirm();
  }

  /** Throws the draft away and puts the engine back as the session has it. */
  async cancel(): Promise<void> {
    if (!this.isOpen) return;
    this.#stop();
    this.isOpen = false;
    const settings = this.#source.settings;
    try {
      if (settings) await this.#source.client.setSettings(settings);
      await this.#source.client.applyEdits(this.#source.edits);
    } catch (cause) {
      this.error = message(cause);
    }
  }

  #set(draft: EditLog): void {
    if (draft === this.draft) return;
    this.draft = draft;
    this.#schedule();
  }

  #schedule(): void {
    clearTimeout(this.#timer);
    // An answer already on its way is for an older draft: drop it, so it
    // can't undo what's on screen.
    this.#generation++;
    this.refreshing = true;
    this.#timer = setTimeout(() => void this.#refresh(), this.#delayMs);
  }

  #stop(): void {
    clearTimeout(this.#timer);
    this.#generation++;
    this.refreshing = false;
  }

  #resetTools(): void {
    this.menu = null;
    this.newColourIn = null;
    this.paintColour = null;
    this.eyedropper = null;
    this.selected = null;
    this.hoverDetected = null;
    this.targetFor = null;
  }

  #draftSettings(): Settings | null {
    const settings = this.#source.settings;
    return (
      settings && { ...settings, advanced: { ...settings.advanced, outputColours: this.count } }
    );
  }

  /** Runs the draft in the engine and shows the result. */
  async #refresh(): Promise<void> {
    const generation = ++this.#generation;
    const settings = this.#draftSettings();
    const { client } = this.#source;
    if (settings === null) return;
    this.refreshing = true;
    try {
      await client.setSettings(settings);
      await client.applyEdits(this.draft);
      const preview = await client.colourPreview();
      const pinsKey = JSON.stringify(pins(this.draft));
      const detected =
        pinsKey === this.#pinsKey && this.detected ? this.detected : await client.detectedLabels();
      if (generation !== this.#generation) return;
      this.preview = preview;
      this.detected = detected;
      this.#pinsKey = pinsKey;
      this.error = null;
    } catch (cause) {
      if (generation === this.#generation) this.error = message(cause);
    } finally {
      if (generation === this.#generation) this.refreshing = false;
    }
  }
}
