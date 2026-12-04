/**
 * The applet that made every project saved before projects named their
 * applet: flat art was the only one (SPEC "Saved projects").
 */
export const LEGACY_APPLET = 'flat-art';

/** Version 2 → 3: a project names its applet. */
export function addApplet(record: Record<string, unknown>): Record<string, unknown> {
  return { ...record, applet: LEGACY_APPLET };
}
