// Types shared with the engine. The Rust-side ones are generated (tsify) and
// only re-exported here; the rest add the typed-array buffers that cross the
// worker boundary separately, so they can be transferred instead of copied.
import type {
  DroppedEdit,
  MappedInfo,
  MeshPartInfo,
  Report,
  VectorModel,
} from '../../generated/step-studio-wasm/step_studio_wasm';

export type {
  AcrylicReport,
  AcrylicSettings,
  Advanced,
  ArtBounds,
  Border,
  BorderMap,
  ColourInventory,
  ColourRoles,
  CubicBezier,
  DetectedColour,
  DetectedPalette,
  DropReason,
  DroppedEdit,
  EditLog,
  EditOp,
  Face,
  InventoryColour,
  LoadedAcrylicSvg,
  LoadedSvgInfo,
  MappedInfo,
  MeshPartInfo,
  Oklab,
  OutputColour,
  OutputColourId,
  OutputPalette,
  PartKind,
  PxPoint,
  Report,
  Rgb,
  Role,
  RoleChoice,
  Settings,
  SimilarityTree,
  Slicer,
  VectorModel,
  Verdict,
} from '../../generated/step-studio-wasm/step_studio_wasm';

/**
 * A decoded image: 4 bytes per pixel (RGBA, straight alpha), row by row.
 * Only `decodeImage` makes one, kept for the acrylic applet's image input.
 */
export interface RgbaPixels {
  readonly width: number;
  readonly height: number;
  readonly data: Uint8Array;
}

/** The colour-mapping result with its output label map. */
export interface MappedPreview extends MappedInfo {
  /**
   * The output label map after painting, as the user sees it:
   * one cell per source pixel, an `OutputColourId`, or `outside`.
   */
  readonly labels: Uint16Array;
}

/**
 * What the colour editor needs after each edit: the colour stages only
 * (detect, map, paint), with no border map, mesh or files.
 */
export interface ColourPreview {
  readonly mapped: MappedPreview;
  /** Edit-log operations that couldn't be applied. */
  readonly droppedEdits: readonly DroppedEdit[];
}

/** What the 2D previews and warnings need after any change. */
export interface Previews {
  readonly mapped: MappedPreview;
  readonly vector: VectorModel;
  readonly report: Report;
}

/** One printable part, ready for a three.js `BufferGeometry`. */
export interface MeshPartBuffers extends MeshPartInfo {
  /** x, y, z per vertex, in mm, z up. */
  readonly positions: Float32Array;
  /** Vertex-index triples, anticlockwise seen from outside. */
  readonly indices: Uint32Array;
}

export interface MeshBuffers {
  readonly parts: readonly MeshPartBuffers[];
}
