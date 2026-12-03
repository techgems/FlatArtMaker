import type {
  ColourPreview,
  EditLog,
  EditOp,
  EngineClient,
  OutputColourId,
  Rgb,
  Settings,
} from '../engine';
import type { Cell } from './canvas-view.svelte';
import { EMPTY_LOG, canRedo, canUndo, nextOutputId, push, redo, undo } from './utils/edit-log';
import { applyLocally } from './utils/optimistic';

/** What the editor reads from and commits to: the session. */
export interface EditorSource {
  readonly client: EngineClient;
  readonly settings: Settings | null;
  readonly edits: EditLog;
  /** The latest colour mapping, without the border map. */
  readonly colours: ColourPreview | null;
  update(settings: Settings): void;
  applyEdits(edits: EditLog): void;
}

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
}

function message(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * The "Edit colours" modal. It works on a draft of the edit log (and of
 * the colour count). Each edit shows at once, applied locally, and the
 * engine's colour stages confirm it a moment later; no border map or mesh
 * is built until Confirm hands the draft to the session. Cancel puts the
 * engine back as the session had it.
 */
export class ColourEditor {
  isOpen = $state(false);
  draft = $state.raw<EditLog>(EMPTY_LOG);
  /**
   * The draft colour count (SPEC "Pipeline", step 4). `undefined`: not set,
   * so it is the number of detected colours and nothing merges.
   */
  count = $state<number | undefined>(undefined);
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
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** Bumped by every change; an older preview is dropped. */
  #generation = 0;

  constructor(source: EditorSource, options: EditorOptions = {}) {
    this.#source = source;
    this.#delayMs = options.delayMs ?? 120;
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

  /** How many colours detection found: the highest colour count. */
  get detectedCount(): number {
    return this.preview?.mapped.detected.colours.length ?? 0;
  }

  /** The colour count in effect: the one set, else (and at most) the number of detected colours. */
  get colourCount(): number {
    const top = this.detectedCount;
    return Math.min(this.count ?? top, top);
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

  /**
   * Sets the colour count, from 1 to the number of detected colours. At
   * that number it's unset again, as for a new project: nothing merges.
   */
  setCount(count: number): void {
    const top = this.detectedCount;
    if (!Number.isFinite(count) || top < 1) return;
    const fitted = Math.min(top, Math.max(1, Math.round(count)));
    const next = fitted === top ? undefined : fitted;
    if (next === this.count) return;
    this.count = next;
    this.#schedule();
  }

  /** Adds an output colour and returns its ID. There is no limit. */
  addColour(display: Rgb): OutputColourId {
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
    this.paint(cell, this.addColour(display));
  }

  openMenu(menu: AreaMenu): void {
    if (this.newColourIn === 'menu') this.newColourIn = null;
    this.menu = menu;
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

  /** Closes the area menu or a colour popover; false if none was open. */
  leaveTool(): boolean {
    const was = this.menu !== null || this.newColourIn !== null || this.selected !== null;
    this.menu = null;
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
      // No edit changes detection, so its labels are fetched once per opening.
      const detected = this.detected ?? (await client.detectedLabels());
      if (generation !== this.#generation) return;
      this.preview = preview;
      this.detected = detected;
      this.error = null;
    } catch (cause) {
      if (generation === this.#generation) this.error = message(cause);
    } finally {
      if (generation === this.#generation) this.refreshing = false;
    }
  }
}
