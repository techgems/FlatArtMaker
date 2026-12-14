import type { ColourInventory } from '../../engine';

/** Where an opened SVG goes, and whether its colours get the warning. */
export interface OpenRoute {
  /** `preScreen`: the user chooses roles before any model is built. */
  readonly to: 'model' | 'preScreen';
  /** Not exactly black and white: say how each colour was read. */
  readonly colourWarning: boolean;
}

/**
 * The spec's routing after upload ("Colours"): exactly black and white goes
 * straight to the model; two colours the engine can decide go there with
 * the colour warning; anything that needs a choice opens the pre-screen.
 */
export function routeAfterOpen(inventory: ColourInventory): OpenRoute {
  return {
    to: inventory.verdict === 'ready' ? 'model' : 'preScreen',
    colourWarning: !inventory.blackAndWhite,
  };
}
