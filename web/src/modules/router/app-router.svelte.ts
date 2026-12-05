import type { Component, Snippet } from 'svelte';
import { createRouter, type Routes } from 'sv-router';
import { appletUrl, parsePath, type Route, type RoutedApplet } from './parse-path';

/** A page loaded the first time it's opened: the home page, or an applet's. */
export type LazyPage = () => Promise<{ readonly default: Component }>;

/** What the app routes to. Only the wiring (App.svelte) builds one. */
export interface RouteTable {
  /** Wraps every page: the app shell. */
  readonly layout: Component<{ children: Snippet }>;
  readonly home: LazyPage;
  readonly notFound: Component;
  readonly applets: readonly (RoutedApplet & { readonly page: LazyPage })[];
}

/** The app's only way to read and change the URL. */
export interface AppRouter {
  /** The current place, kept in step with the address bar. */
  readonly route: Route;
  /** The address bar's path. */
  readonly pathname: string;
  /** What `go` stored with the current history entry, if anything. */
  readonly state: unknown;
  /** Goes to `path` in a new history entry, storing `state` with it. */
  go(path: string, state?: unknown): void;
  /** Goes to `path` in place of the current history entry. */
  replace(path: string): void;
  /** The browser's Back. */
  back(): void;
  /** The URL of an applet's project list, or of one of its projects; `null` for an unknown applet. */
  appletUrl(appletId: string, projectId?: string | null): string | null;
}

/**
 * The router, on `sv-router` in history mode. `sv-router` matches paths,
 * loads pages lazily and drives the history; `parsePath` turns the same
 * path into the `Route` the app reads. Render `RouterView` to show pages.
 */
export function createAppRouter(table: RouteTable): AppRouter {
  const routes: Routes = { '/': table.home, '*': table.notFound, layout: table.layout };
  for (const applet of table.applets) {
    // The list and an open project share one page, so moving between them
    // keeps the page (and its state) instead of mounting it again.
    routes[applet.path] = applet.page;
    routes[`${applet.path}/:projectId`] = applet.page;
  }
  return new SvAppRouter(createRouter(routes), table.applets);
}

type SvRouter = ReturnType<typeof createRouter<Routes>>;

class SvAppRouter implements AppRouter {
  readonly #router: SvRouter;
  readonly #applets: readonly RoutedApplet[];
  readonly #route = $derived.by(() => parsePath(this.#router.route.pathname, this.#applets));

  constructor(router: SvRouter, applets: readonly RoutedApplet[]) {
    this.#router = router;
    this.#applets = applets;
  }

  get route(): Route {
    return this.#route;
  }

  get pathname(): string {
    return this.#router.route.pathname;
  }

  get state(): unknown {
    return this.#router.route.state;
  }

  // `navigate` types its paths from a literal route table; this one is built
  // at run time, so its paths are plain strings.
  go(path: string, state?: unknown): void {
    void this.#router.navigate(path as never, { state });
  }

  replace(path: string): void {
    void this.#router.navigate(path as never, { replace: true });
  }

  back(): void {
    history.back();
  }

  appletUrl(appletId: string, projectId: string | null = null): string | null {
    const applet = this.#applets.find((a) => a.id === appletId);
    return applet === undefined ? null : appletUrl(applet, projectId);
  }
}
