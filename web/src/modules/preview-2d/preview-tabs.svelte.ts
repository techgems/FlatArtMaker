import type { SessionStage } from '../session';

export type PreviewTab = 'original' | 'mapped' | 'vector' | '3d';

/** `shows`: the engine results the tab waits for while a change is processed; `null` for the upload itself. */
export const PREVIEW_TABS: ReadonlyArray<{
  id: PreviewTab;
  label: string;
  shows: SessionStage | null;
}> = [
  { id: 'original', label: 'Original', shows: null },
  { id: 'mapped', label: 'Mapped colours', shows: 'colours' },
  { id: 'vector', label: 'Vector (SVG)', shows: 'outputs' },
  { id: '3d', label: '3D', shows: 'outputs' },
];

/** Which preview is showing. Shared, so other parts of the app can switch it. */
export class PreviewTabs {
  current = $state<PreviewTab>('mapped');

  /** Shows the uploaded image: the one tab that never waits on processing. */
  showOriginal(): void {
    this.current = 'original';
  }
}
