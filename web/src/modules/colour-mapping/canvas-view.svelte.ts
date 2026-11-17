const MIN_SCALE = 0.05;
const MAX_SCALE = 64;

/** A source-image cell. */
export interface Cell {
  readonly x: number;
  readonly y: number;
}

/**
 * The editor canvas's zoom and pan: an image pixel at (u, v) shows at
 * (x + u·scale, y + v·scale) in the viewport. Also the cell under the pointer.
 */
export class CanvasView {
  scale = $state(1);
  x = $state(0);
  y = $state(0);
  /** The cell under the pointer, as a label-map index, if it's over the image. */
  hover = $state<number | null>(null);
  /** The user has zoomed or panned, so resizing no longer re-fits the image. */
  moved = false;

  /** Shows the whole `width` × `height` image, centred in the viewport. */
  fit(viewWidth: number, viewHeight: number, width: number, height: number): void {
    if (viewWidth <= 0 || viewHeight <= 0 || width <= 0 || height <= 0) return;
    this.moved = false;
    this.scale = Math.min(viewWidth / width, viewHeight / height) * 0.95;
    this.x = (viewWidth - width * this.scale) / 2;
    this.y = (viewHeight - height * this.scale) / 2;
  }

  /** Zooms by `factor`, keeping the point (`px`, `py`) of the viewport still. */
  zoomAt(factor: number, px: number, py: number): void {
    const scale = Math.min(MAX_SCALE, Math.max(MIN_SCALE, this.scale * factor));
    const k = scale / this.scale;
    this.moved = true;
    this.x = px - (px - this.x) * k;
    this.y = py - (py - this.y) * k;
    this.scale = scale;
  }

  pan(dx: number, dy: number): void {
    this.moved = true;
    this.x += dx;
    this.y += dy;
  }

  /** The cell at viewport point (`px`, `py`), if it's on the `width` × `height` image. */
  cellAt(px: number, py: number, width: number, height: number): Cell | null {
    const x = Math.floor((px - this.x) / this.scale);
    const y = Math.floor((py - this.y) / this.scale);
    return x >= 0 && y >= 0 && x < width && y < height ? { x, y } : null;
  }
}
