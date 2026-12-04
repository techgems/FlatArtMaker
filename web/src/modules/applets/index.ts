// Public surface of the applets module: the registry of every applet.
// Other modules import only from here.
export type { Applet, AppletId, AppletPage, ReadyApplet, SoonApplet } from './registry';
export { APPLETS, findApplet, readyApplets } from './registry';
