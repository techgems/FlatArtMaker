/** Under the app's storage prefix (SPEC "Saved projects"). */
const KEY = 'flatart:sidebar';

/** The slice of `Storage` the preference needs, so tests can pass their own. */
export type PreferenceStorage = Pick<Storage, 'getItem' | 'setItem'>;

/** The browser's `localStorage`, or `null` where it's blocked. */
export function browserStorage(): PreferenceStorage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

/** Whether the sidebar starts expanded: only if the user left it so. */
export function readSidebarOpen(storage: PreferenceStorage | null): boolean {
  try {
    return storage?.getItem(KEY) === 'expanded';
  } catch {
    return false;
  }
}

/** Remembers the sidebar's state for the next visit, where storage allows. */
export function writeSidebarOpen(storage: PreferenceStorage | null, open: boolean): void {
  try {
    storage?.setItem(KEY, open ? 'expanded' : 'collapsed');
  } catch {
    // Not kept: the next visit starts collapsed.
  }
}
