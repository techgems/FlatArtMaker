// Public surface of the router module. Other modules import only from here;
// none of them imports `sv-router`.
export type { AppRouter, LazyPage, RouteTable } from './app-router.svelte';
export { createAppRouter } from './app-router.svelte';
export type { Route, RoutedApplet } from './parse-path';
export { appletUrl, parsePath } from './parse-path';
export { getAppRouter, setAppRouter } from './context';
/** Renders the page for the current URL inside the route table's layout. */
export { Router as RouterView } from 'sv-router';
