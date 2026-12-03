import type { SessionStage } from '../session';

export type PreviewTab = 'original' | '3d';

/** `shows`: the engine results the tab waits for while a change is processed; `null` for the upload itself. */
export const PREVIEW_TABS: ReadonlyArray<{
  id: PreviewTab;
  label: string;
  shows: SessionStage | null;
}> = [
  { id: 'original', label: 'Original', shows: null },
  { id: '3d', label: '3D', shows: 'outputs' },
];

/** Which preview is showing. A project opens on 3D (SPEC "UI"). */
export class PreviewTabs {
  current = $state<PreviewTab>('3d');
}
