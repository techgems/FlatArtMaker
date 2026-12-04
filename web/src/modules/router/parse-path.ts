/** Where the app is. Every path maps to exactly one of these. */
export type Route =
  | { readonly kind: 'home' }
  | { readonly kind: 'applet'; readonly appletId: string; readonly projectId: string | null }
  | { readonly kind: 'notFound' };

/** An applet the router can reach, and the path its pages live under. */
export interface RoutedApplet {
  readonly id: string;
  /** One segment, e.g. `/flat-art`. */
  readonly path: `/${string}`;
}

const NOT_FOUND: Route = { kind: 'notFound' };

function decode(segment: string): string | null {
  try {
    return decodeURIComponent(segment);
  } catch {
    return null;
  }
}

/**
 * The route for `pathname`: `/` is home, `/<applet>` an applet's project
 * list and `/<applet>/<projectId>` one of its projects. A trailing slash is
 * ignored and applet paths match in any case, as the browser router does.
 */
export function parsePath(pathname: string, applets: readonly RoutedApplet[]): Route {
  const segments = pathname.split('/').filter((segment) => segment !== '');
  const [first, second] = segments;
  if (first === undefined) return { kind: 'home' };
  if (segments.length > 2) return NOT_FOUND;

  const applet = applets.find((a) => a.path.slice(1).toLowerCase() === first.toLowerCase());
  if (applet === undefined) return NOT_FOUND;
  if (second === undefined) return { kind: 'applet', appletId: applet.id, projectId: null };

  const projectId = decode(second);
  if (projectId === null || projectId === '') return NOT_FOUND;
  return { kind: 'applet', appletId: applet.id, projectId };
}

/** The URL of an applet's project list, or of one of its projects. */
export function appletUrl(applet: RoutedApplet, projectId: string | null = null): string {
  return projectId === null ? applet.path : `${applet.path}/${encodeURIComponent(projectId)}`;
}
