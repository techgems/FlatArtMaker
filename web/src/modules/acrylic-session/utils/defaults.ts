import type { AcrylicSettings, ArtBounds } from '../../engine';

/**
 * What a new acrylic project opens with in the app, set by the user
 * (2026-12-11): a thin base to paint and art large enough to paint by hand.
 * The engine's and the CLI's own defaults (3.4 mm, 100 mm) stay as they are.
 */
export const ACRYLIC_DEFAULTS = {
  /** Base height B, in mm. */
  baseHeight: 1,
  /** The art's longest side, in mm. */
  longestSide: 200,
} as const;

/**
 * `settings` with what the app always uses: holes in the base are always
 * filled (set by the user, 2026-12-11), so the app has no control for it.
 * Saved projects made with it off open with it on.
 */
export function withFixedSettings(settings: AcrylicSettings): AcrylicSettings {
  return { ...settings, fillBaseHoles: true };
}

/** The engine's default `settings` for art of `bounds`, with the app's defaults applied. */
export function withAcrylicDefaults(settings: AcrylicSettings, bounds: ArtBounds): AcrylicSettings {
  return {
    ...withFixedSettings(settings),
    baseHeight: ACRYLIC_DEFAULTS.baseHeight,
    scale: ACRYLIC_DEFAULTS.longestSide / Math.max(bounds.width, bounds.height),
  };
}
