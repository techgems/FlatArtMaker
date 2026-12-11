import { asSvgFile, isSvg, refusal } from './utils/accepted';

/** The drop zone's state: whether a file is over it, and why the last one was refused. */
export class UploadZone {
  dragging = $state(false);
  rejected = $state<string | null>(null);

  readonly #onfile: (file: File) => void;
  readonly #refuse: (file: File) => string;

  /** `refuse` says why a file that isn't an SVG was refused; flat art's message by default. */
  constructor(onfile: (file: File) => void, refuse: (file: File) => string = refusal) {
    this.#onfile = onfile;
    this.#refuse = refuse;
  }

  /** Takes the first file if it's an SVG, typed as one; refuses anything else. */
  take(files: FileList | readonly File[] | null | undefined): void {
    this.dragging = false;
    const file = files?.[0];
    if (file === undefined) return;
    if (!isSvg(file)) {
      this.rejected = this.#refuse(file);
      return;
    }
    this.rejected = null;
    this.#onfile(asSvgFile(file));
  }
}
