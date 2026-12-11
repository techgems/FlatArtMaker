import type { Component } from 'svelte';
import BrushIcon from '@lucide/svelte/icons/brush';
import LayersIcon from '@lucide/svelte/icons/layers';

export type AppletId = 'flat-art' | 'acrylic-flat-to-paint';

/** An applet's page, loaded only when the applet is opened. */
export type AppletPage = () => Promise<{ readonly default: Component }>;

interface AppletBase {
  readonly id: AppletId;
  /** Display name, in sentence case. */
  readonly name: string;
  /** One short line on what it makes. */
  readonly description: string;
  readonly icon: Component;
  /** One lowercase segment, e.g. `/flat-art`. Its projects live under it. */
  readonly path: `/${string}`;
}

/** An applet with a page: listed, routed and linked. */
export interface ReadyApplet extends AppletBase {
  readonly status: 'ready';
  readonly page: AppletPage;
}

/** Listed in the sidebar as coming soon; nothing routes or links to it. */
export interface SoonApplet extends AppletBase {
  readonly status: 'soon';
}

export type Applet = ReadyApplet | SoonApplet;

/** Every applet, in sidebar order. Nothing else names an applet. */
export const APPLETS: readonly Applet[] = [
  {
    id: 'flat-art',
    name: 'Flat art',
    description: 'A flat colour SVG to an editable STEP model and a colour separated 3MF.',
    icon: LayersIcon,
    path: '/flat-art',
    status: 'ready',
    page: () => import('../flat-art').then((module) => ({ default: module.FlatArtPage })),
  },
  {
    id: 'acrylic-flat-to-paint',
    name: 'Acrylic flat to paint',
    description: 'Black and white line art to raised lines you paint by hand.',
    icon: BrushIcon,
    path: '/acrylic-flat-to-paint',
    status: 'ready',
    page: () => import('../acrylic').then((module) => ({ default: module.AcrylicPage })),
  },
];

/** The applets that can be opened. */
export function readyApplets(applets: readonly Applet[] = APPLETS): readonly ReadyApplet[] {
  return applets.filter((applet): applet is ReadyApplet => applet.status === 'ready');
}

export function findApplet(id: string, applets: readonly Applet[] = APPLETS): Applet | undefined {
  return applets.find((applet) => applet.id === id);
}
