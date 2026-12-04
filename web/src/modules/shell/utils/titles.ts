import type { Applet } from '../../applets';
import type { Route } from '../../router';

const APP_NAME = 'StepStudio';

/** The top bar's heading for `route`. */
export function pageTitle(route: Route, applets: readonly Applet[]): string {
  switch (route.kind) {
    case 'home':
      return APP_NAME;
    case 'applet':
      return applets.find((applet) => applet.id === route.appletId)?.name ?? APP_NAME;
    case 'notFound':
      return 'Page not found';
    default: {
      const unknown: never = route;
      return unknown;
    }
  }
}

/** The browser tab's title: `StepStudio` at home, `<Page> · StepStudio` elsewhere. */
export function documentTitle(route: Route, applets: readonly Applet[]): string {
  const title = pageTitle(route, applets);
  return title === APP_NAME ? APP_NAME : `${title} · ${APP_NAME}`;
}
