import { SvelteMap } from 'svelte/reactivity';
import type { AcrylicSettings, ColourInventory, InventoryColour, Role } from '../engine';
import { fit, type Limit } from '../controls';

/** The brightness slider: an HSL lightness, 0 (black) to 1 (white). */
export const BRIGHTNESS_LIMIT = { min: 0, max: 1, step: 0.01 } as const satisfies Limit;

/** One colour's row in the pre-screen. */
export interface PreScreenRow {
  /** The colour's label in the detected label map: its index in the inventory. */
  readonly label: number;
  readonly colour: InventoryColour;
  readonly role: Role;
  /** The role is the slider's suggestion, not one the user set on this row. */
  readonly suggested: boolean;
}

/** Where the pre-screen reads the label map from (the engine client). */
export interface LabelSource {
  detectedLabels(): Promise<Uint16Array>;
}

function message(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * The colour pre-screen's draft (`specs/acrylic-flat-to-paint.md`,
 * "Pre-screen"): the brightness slider sets every colour's role (darker than
 * it is lines), and a row's switch overrides one colour. Moving the slider
 * again resets every row to it. Nothing reaches the engine until `apply`, so
 * the picture redraws at once.
 */
export class PreScreen {
  cutoff = $state(0.5);
  /** The colour whose row is under the pointer or in focus, highlighted in the picture. */
  hovered = $state<number | null>(null);
  labels = $state.raw<Uint16Array | null>(null);
  error = $state<string | null>(null);

  readonly colours: readonly InventoryColour[];
  /** Roles the user set on a row, by label, where they differ from the slider. */
  readonly #overrides = new SvelteMap<number, Role>();

  /** Starts from the current `inventory` and slider position: roles that differ from it are kept. */
  constructor(inventory: ColourInventory, cutoff: number) {
    this.colours = inventory.colours;
    this.cutoff = cutoff;
    inventory.colours.forEach((colour, label) => {
      if (colour.chosen !== this.#byBrightness(colour)) this.#overrides.set(label, colour.chosen);
    });
  }

  /** Fetches the label map the picture is drawn from. */
  async load(source: LabelSource): Promise<void> {
    try {
      this.labels = await source.detectedLabels();
    } catch (cause) {
      this.error = message(cause);
    }
  }

  roleOf(label: number): Role {
    const colour = this.colours[label];
    if (colour === undefined) throw new Error(`No colour ${label}`);
    return this.#overrides.get(label) ?? this.#byBrightness(colour);
  }

  /** Every colour's role, by label: what the picture draws. */
  get roles(): Role[] {
    return this.colours.map((_, label) => this.roleOf(label));
  }

  /** One row per colour, largest area first. */
  get rows(): PreScreenRow[] {
    return this.colours
      .map((colour, label) => ({
        label,
        colour,
        role: this.roleOf(label),
        suggested: !this.#overrides.has(label),
      }))
      .sort((a, b) => b.colour.share - a.colour.share);
  }

  get linesCount(): number {
    return this.roles.filter((role) => role === 'lines').length;
  }

  /** Why Continue is disabled, or `null` when it isn't. */
  get blocked(): string | null {
    return this.linesCount === 0
      ? 'Set at least one colour as Lines: the lines are what hold the paint back.'
      : null;
  }

  /** Moves the slider, setting every row to it. Ignores what isn't a number. */
  setCutoff(value: number): void {
    const cutoff = fit(value, BRIGHTNESS_LIMIT);
    if (cutoff === null) return;
    this.cutoff = cutoff;
    this.#overrides.clear();
  }

  /** Sets one colour's role; the slider's own choice isn't an override. */
  setRole(label: number, role: Role): void {
    const colour = this.colours[label];
    if (colour === undefined) return;
    if (role === this.#byBrightness(colour)) this.#overrides.delete(label);
    else this.#overrides.set(label, role);
  }

  /** `settings` with the slider and a role for every colour: what Continue sends. */
  apply(settings: AcrylicSettings): AcrylicSettings {
    return {
      ...settings,
      brightnessCutoff: this.cutoff,
      roles: this.colours.map((colour, label) => ({
        colour: colour.colour,
        role: this.roleOf(label),
      })),
    };
  }

  #byBrightness(colour: InventoryColour): Role {
    return colour.lightness < this.cutoff ? 'lines' : 'base';
  }
}
