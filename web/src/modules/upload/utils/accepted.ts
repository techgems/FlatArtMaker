/** The file types the app reads (SPEC "Scope"): raster images, and finished SVGs. */
export const ACCEPTED_TYPES = ['image/png', 'image/jpeg', 'image/webp', 'image/svg+xml'] as const;

/** Some systems give an SVG no type, so its name counts too. */
export function isAcceptedImage(file: File): boolean {
  return (ACCEPTED_TYPES as readonly string[]).includes(file.type) || /\.svg$/i.test(file.name);
}
