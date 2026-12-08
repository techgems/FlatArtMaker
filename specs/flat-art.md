# Flat art applet: Specification

The first applet of the app (see the [master spec](../SPEC.md)), and the whole app until 2026-11-24.

Turn a finished colour SVG of flat, logo-style art into a colour-separated, flat-backed 3MF ready for multi-material printing as wall art or a coaster. A STEP file of the same model is also available for editing in CAD software. Everything runs in the browser and the app is hosted as a static site.

Everything in the [master spec](../SPEC.md) applies here: the shared constraints, the stack, the architecture and the coding standards.

## Scope and constraints
- **Input:** one colour SVG, such as one exported from Affinity or Illustrator (see **SVG input**). Images (PNG, JPG, WebP) aren't inputs: the user vectorises an image first, in another app (see **UI**, **Start screen**). Image input was dropped on 2026-11-28 (see **Milestones**).
- **Supported art:** flat, vector-like art in solid fills. The UI says this before upload; photos and gradients are out of scope.
- **Colours:** every colour the SVG shows starts as its own output colour, with **no limit** on how many there are. The user can then lower the **colour count** to merge the most similar colours, and raise it again (see **Pipeline**, step 4). Set by the user, 2026-11-28 and 2026-12-03.
- **A colour is one colour, wherever it appears:** separate areas of the same colour, however far apart, are one output colour, one filament slot and one part. They never count as different colours.
- **Outputs:**
  - a `.3mf` (primary) that opens as separate bodies, one per output colour, each on its colour's extruder (output colour slot *n* on extruder *n*). Slots count only the output colours that reach the model: an empty colour takes no slot, so the extruders run 1, 2, 3, … without gaps. It comes in two formats, picked at download: one for **PrusaSlicer**, and one for **Bambu Studio and Orca-based slicers**. Exact behaviour in every other slicer is out of scope.
  - a `.step` of the same model with real curves, so it can be edited in CAD (secondary). It must open cleanly in **Fusion**; anything that passes there is expected to work in Onshape.
  - the generated colour `.svg` (bonus)

## Crates
Third-party crates, one per job. Each one is used **only inside its own adapter crate**. The STEP library policy and the licence rule are in the master spec.

| Job (interface) | First implementation | Dependency | Swap-in candidates |
|---|---|---|---|
| Reading the SVG (`ShapeReader`) | `step-studio-read-usvg` | `usvg` (no text, so no fonts and no file system) | – |
| Flattening the shapes (`ShapeFlattener`) | `step-studio-flatten-linesweeper` | `linesweeper`, `kurbo` | – |
| Triangulating faces (`Triangulator`) | `step-studio-tri-itriangle` | `i_triangle` | `lyon_tessellation`, `earcutr` |
| SVG output (`Exporter<VectorModel>`) | `step-studio-svg` | none (string writer) | `svg` crate |
| 3MF output (`Exporter<MeshModel>`) | `step-studio-3mf` | `zip`, `quick-xml` | `threemf` crate |
| STEP output (`Exporter<VectorModel>`) | `step-studio-step-truck` | `truck` (`truck-modeling` + `truck-stepio` + `truck-assembly`), pinned to a git commit (see the master spec's STEP library policy) | 1. `step-studio-step-monstertruck` (`monstertruck` 0.4.x from crates.io); 2. `step-studio-step-native`, a hand-written AP214 writer |

**In the workspace, not used by flat art:** the crates that served flat art's image input until 2026-11-28 stay, as shared crates (see the master spec's **Crates**), built and tested, with no wiring using them: `step-studio-raster`'s other stages (load, speckle merging, printability), `step-studio-trace-graph` (`BorderTracer`), `step-studio-fit-kurbo`, `step-studio-fit-visioncortex` and `step-studio-fit-support` (`CurveFitter`), the CLI's PNG reader and the web app's image decoding. Flat art still uses one pixel stage, `paint` (see **Interfaces**).

## Engine layout
### Workspace layout
```
crates/
  step-studio-domain/          data types only: Rgba, DetectedPalette, OutputPalette, ColourMapping, SimilarityTree, EditLog, LabelMap, BorderMap (Junction, Border, Face),
                           VectorModel, MeshModel, Settings, units (Mm, Px), errors. No third-party deps except serde.
  step-studio-ports/           the interfaces (traits) and their documented contracts, plus `testkit`,
                           the shared conformance tests every adapter must pass
  step-studio-pipelines/       one pipeline type per applet, named for it (flat art's is `flat_art::FlatArtPipeline`):
                           runs that applet's stages and caches each result; depends only on domain + ports.
                           The stage cache and the thumbnail builder sit at its root, shared by every applet
  step-studio-read-usvg/       adapter: ShapeReader
  step-studio-flatten-linesweeper/  adapter: ShapeFlattener
  step-studio-vector/          in-house vector stages (rasterise, recolour): implements VectorStages
  step-studio-mapping/         in-house colour mapping (edit-log replay): implements ColourMapper
  step-studio-raster/          in-house pixel stages: implements RasterStages. Flat art uses only paint
  step-studio-trace-graph/     adapter: BorderTracer (not used by flat art)
  step-studio-fit-*/           adapters: CurveFitter (not used by flat art)
  step-studio-tri-itriangle/   adapter: Triangulator
  step-studio-mesh/            implements MeshBuilder: builds MeshModel from VectorModel through the Triangulator interface
  step-studio-svg/             adapter: Exporter<VectorModel>
  step-studio-3mf/             adapter: Exporter<MeshModel>, plus SlicerDialect adapters (prusa, bambu)
  step-studio-step-truck/      adapter: Exporter<VectorModel> (primary)
  step-studio-step-monstertruck/  adapter: Exporter<VectorModel> (fallback, created only when needed)
  step-studio-cli/             wiring for native use
  step-studio-wasm/            wiring for the browser (main engine)
  step-studio-wasm-step/       wiring for the browser (STEP only)
web/                       Svelte app
fixtures/                  test SVGs and golden outputs
```

### Interfaces (traits in `step-studio-ports`)
| Interface | Signature (simplified) |
|---|---|
| `ShapeReader` | `(&[u8], &ReadSettings) -> FilledShapes`: the SVG's filled shapes in paint order, in image space (Pipeline step 1) |
| `ShapeFlattener` | `(&FilledShapes, &FlattenSettings) -> VectorArt`: only the visible parts, as a shared-border map labelled by fill (Pipeline step 2) |
| `VectorStages` | `rasterize(&VectorArt) -> Detection`, `recolour(&VectorArt, &ColourMapping, &[Paint]) -> BorderMap` (Pipeline steps 3 and 5) |
| `ColourMapper` | `map(&Detection, &EditLog, &MappingSettings) -> Result<MappedColours>`: the output palette, the mapping, the output label map, the paints, the `SimilarityTree` and the dropped edits (Pipeline steps 4 and 5) |
| `RasterStages` | `paint(&LabelMap, &[Paint]) -> LabelMap`: the painted label map the editor shows (Pipeline step 5). Flat art doesn't use its other stages (see **Crates**). |
| `Triangulator` | `(&PolygonWithHoles) -> Vec<[u32; 3]>` |
| `MeshBuilder` *(provisional)* | `(&VectorModel, &MeshSettings, &dyn Triangulator) -> MeshModel` (Pipeline step 6) |
| `Exporter<M>` | `id()`, `file_extension()`, `mime_type()`, `export(&M, &ExportOptions) -> Result<Vec<u8>>` |
| `SlicerDialect` | `id()`, `parts(&MeshModel) -> Result<Vec<PackageFile>>` (`MeshModel` carries the `OutputPalette`): every slicer-specific file inside a 3MF, i.e. the model part `3D/3dmodel.model` (part layout, part names) and the slicer config under `Metadata/` (extruder per part). The 3MF exporter owns the rest of the package: `[Content_Types].xml`, `_rels`, the thumbnail and the zip. |

### Interface rules
These add to the master spec's **Interface rules**.
- **In-house stages sit behind interfaces too,** so the pipeline depends only on domain + ports. The one marked *provisional* has a stub contract and no conformance suite yet; it is settled, with its suite, by the task that implements it (10 mesh builder).
- **Choosing the slicer:** the 3MF exporter is built with a `Box<dyn SlicerDialect>`. The wiring crates pick `prusa` or `bambu` from the CLI's `--slicer` flag or the UI's slicer choice.
- **`SlicerDialect` contract:**
  - one part per output colour, named after the colour, plus the base as a part of its own named `Base` when B > 0 (on the base colour's extruder)
  - output colour slot *n* on extruder *n*, counting only colours that have a part, so there are no gaps
  - a `3D/3dmodel.model` entry is always present, and no paths repeat
  - deterministic output

## Core data model: the shared-border map
Every output is generated from **one** vector model of the art:
- **Junctions:** points where 3 or more areas meet, or where 2 areas meet the image edge.
- **Borders:** a curve (a sequence of cubic Béziers) between two junctions. It records the area on its left and the area on its right. One of those may be *outside*. A closed border with no junction gets an arbitrary start point.
- **Faces:** the closed loops of borders around each area: one outer loop plus any holes. Each face has an output-colour ID.

Because the two areas on either side of a border use the **same curve**, the 3MF has no gaps or slivers, the SVG is consistent, and the STEP solids meet exactly.

## SVG input
The input is a finished colour SVG, such as one exported from Affinity Designer or Illustrator. Its shapes become the shared-border map directly. Added 2026-11-18 alongside image input; the only input since 2026-11-28.

**Only what's visible counts.** The model is what the SVG shows when rendered, and this is expected behaviour, not an error or a warning. Ignored:
- shapes, or parts of shapes, covered by shapes painted later
- anything clipped away
- anything not displayed (`display="none"`, `visibility="hidden"`, opacity 0)
- shapes with zero area

Ignored shapes leave no trace: no faces, no colour, and no effect on the art's bounds.

**What an SVG may contain:**
- **Supported:**
  - solid fills on paths and basic shapes, including the default black fill
  - fill rules, also when inherited through `style`
  - transforms, groups, `<use>` and CSS styles
  - clip paths
  - strokes: each becomes a filled outline of the stroke
- **Refused, with a message naming what's wrong:** text (there are no fonts in the worker; convert it to paths first), gradients, patterns, embedded images, masks, filters and partial opacity.

**Size:** the SVG's own size is ignored. The X/Y size control sets the print size.

**Image space:** the SVG is scaled so its longest side is **1024 px**. Everything that works in source pixels uses this grid: the art bounds, the label map the editor shows and paints on, and the paint points in the edit log. The scale is fixed, so saved paint points always land in the same place.
- **Art bounds:** the bounding box of the visible shapes on this grid sets the art's **aspect ratio**. Empty space around the art is ignored, so it doesn't distort the size.

## Pipeline
Each stage caches its result, so a change only re-runs the stages after it.

1. **Read:** parse the file into filled shapes in paint order, with transforms and styles resolved, and strokes turned into fills.
2. **Flatten:** keep only the visible parts and build the shared-border map from them, keeping the SVG's curves. Each face carries its fill.
   - Neighbouring shapes in an export rarely share their edges exactly: in the reference file, they're up to 0.002 px apart. Any face thinner than **0.05 px** is a sliver and joins the neighbour it shares the most border with, so these leave no gaps or slivers.
3. **Detect colours:** fills that look the same are **one detected colour**. The shapes are rasterised to a *detected label map* in image space, which the colour editor shows and paints on.
   - **Near black:** a fill whose red, green and blue are all at most `0x20` counts as pure black. OKLab spreads the darkest tones far apart: `#020101` is 7 ΔE from `#000000`.
   - **The rule:** then two visible fills within **2.5 ΔE** of each other are the same colour, and so is any chain of such fills. Only the colour decides: the fills don't need to touch.
   - **The detected colour** is its fills' mean colour, weighted by visible area.
   - **Why:** auto-traced SVGs leave each real colour as many fills a few units apart, and the app must handle such files without a cleaned-up SVG. In the reference files (Charmander, Gyarados), the fills of one colour chain together within 1.5 ΔE, apart from the near blacks, while the closest two different colours (two greens) are 3.5 ΔE apart. A deliberate palette keeps its colours: in `fixtures/dragonite/dragonite-colored.svg` the closest two fills are 8.7 ΔE apart. Set by the user, 2026-11-28. Earlier, each distinct fill was a detected colour.
4. **Map colours (user-editable):** every detected colour is mapped to exactly one **output colour**, a numbered filament slot. Mapping is many-to-one, with **no limit** on the number of output colours. Set by the user, 2026-11-28.
   - **Automatic mapping (by count only):** the closest pair of groups in OKLab (each group at its pixel-weighted mean colour) is merged until no more than the user's **colour count** remain. There is no ΔE threshold: the count is the only stop. Each group becomes one output colour, slots ordered by pixel count.
   - **The colour count:** a new project has no count set, so the count is the number of detected colours and nothing merges: every SVG colour starts as its own output colour. The user can lower it to merge the most similar colours, such as near-identical specks a vectoriser left as separate fills, and raise it again, up to the number of detected colours. Set by the user, 2026-12-03.
   - **Similarity map:** the merges continue past the count down to a single group, and the full merge order (which two groups joined, and how far apart they were in ΔE) is returned as a `SimilarityTree`. From it the editor shows which colours are similar at any count, and which two groups merge next if the count drops by one. Edits never change it: it describes the detected colours only.
   - **User control:** in the colour-mapping editor (see **UI**), the user can point any detected colour at any output colour, and add colours. Colours the user adds don't count toward the colour count.
   - **Result:** an *output label map*.
5. **Recolour and paint (user-editable):** each face takes its fill's output colour, then the user's paints apply.
   - **How painting works:** pick an output colour with the brush tool, then click areas in the editor. Each paint, in order, recolours the connected area of faces under its point that share its current colour. Neighbouring faces of the same colour then merge.
   - **Why this level:** only the clicked areas change, not everything mapped to their colour. Faces are only recoloured, never reshaped, so the shared-border map stays valid by construction.
   - **The editor's picture:** the same paints are applied to the output label map, so the editor shows what the model holds.

   **All colour-mapping operations:**

   | Operation | Effect |
   |---|---|
   | **Map** | Sets which output colour a detected colour maps to. |
   | **Paint region** | Gives the area at a clicked point a different output colour. |
   | **Add output colour** | Adds a colour with a picker or hex input. There is no limit. |
   | **Change output colour** | Changes the colour shown and exported (the 3MF colour list, SVG fills and previews). The mapping and areas stay the same. |
   | **Delete output colour** | The detected colours and painted areas that used it move to an output colour the user picks. |
   | **Rename** | Output colours get an automatic name from the nearest common colour name (e.g. `Black`, `OrangeYellow`). Names must be unique and use only letters and digits. They name the 3MF parts, the STEP bodies and the SVG layer IDs. |
   | **Set base colour** | Disabled when the base height is 0. Until the user picks one, the base is the output colour most common along the art's outer edge. |
   | **Reorder** | The order is the filament slot order (1, 2, 3, …). |
   | **Reset mapping** | Brings back the automatic mapping. Painted areas are kept unless the user also clears them. |

   - **Empty output colours:** an output colour with nothing mapped or painted to it is kept in the editor, with a warning, but left out of the exports, and takes no filament slot. The same goes for a colour whose every area is painted over: what counts is whether the colour has a part in the model.
   - **What edits re-run:**
     - Map, delete and changing the colour count re-run from step 4.
     - Paint re-runs from step 5.
     - Changing a colour or renaming only re-runs the exports.

   **How edits are stored:** as an ordered **edit log**. It's saved with the project, replayed on load, and gives **undo/redo** for free (step back and forward through the log).
   - **Stable IDs:**
     - Detected colours are identified by their OKLab colour.
     - Output colours get a generated ID, so changing their colour never breaks a reference. Automatic colours and colours the user adds use separate ID ranges, so they never collide, however many automatic colours there are.
     - Projects saved before 2026-11-28 (automatic IDs 0–15, added colours from 16) still open with the same colours.
     - Painted areas are stored as the **clicked point in image-space pixels** (see **SVG input**) plus the output colour ID, never as an area number. Area numbers can change; a point always lands in a well-defined area.
6. **Build the mesh (3MF and 3D preview):** turn **each border** into straight segments **once**, at the curve tolerance, scaled to mm. Adjacent faces therefore share identical edge points.
   - **Base (only when the base height B > 0):** the outline is the borders that touch *outside*. Holes are filled as an option. The base runs from z=0 to z=B.
   - **Colour layer:** each colour's faces are filled with triangles (with holes) and raised from z=B to z=B+C, giving one mesh per colour.
   - **The base is always a body of its own** (when B > 0), named `Base`, whichever colour it's printed in. The base colour's faces are **not** merged into it: they're a colour layer like any other, a separate part named after the colour, from B to B+C, on the same extruder as the base.
     - **Why:** the base extrusion must be its own body, not tied to whichever colour is assigned to it, as in the hand-made templates: a `Base` slab with every colour as a separate layer on top.
     - Changed by the user, 2026-11-21. Earlier, the base colour's faces were merged into the base mesh at full height.
   - **No base (B = 0):** the colour layer starts at z=0 and no base body is made in any output. There is no base colour, so every colour becomes its own colour-layer bodies. Neighbouring colours still share exact borders, so the model prints as one flat piece.
   - Each mesh must be closed and have no self-intersections.
7. **Export:**
   - **3MF:** one object with one *part* per colour, a standard `m:colorgroup`, and a thumbnail PNG.
     - The part layout and the slicer-specific files come from the chosen `SlicerDialect`. Neither family reads the other's format correctly (milestone 0):
       - **`prusa`:** one mesh holding every part, plus `Metadata/Slic3r_PE_model.config` with each part's triangle range, name and extruder.
       - **`bambu`** (Bambu Studio and Orca-based slicers): one mesh object per part under a parent object, plus `Metadata/model_settings.config` with each part's name and extruder.
     - Both dialects put output colour slot *n* on extruder *n*. Empty colours take no slot, so the extruders have no gaps.
   - **STEP (AP214):** built from the shared-border map, with no straight-segment approximation.
     - **Bodies:** one solid per island, plus the base as a solid of its own when B > 0 (one per separate piece of art). Units are mm.
     - **Names matter; colour doesn't.** Bodies are grouped and named by output colour, so anyone editing the file can recolour a whole colour at once in their own CAD tool:
       - **Structure (grouped bodies):** one root part, holding one named component per output colour (`Black`, `White`, …), plus a `Base` component when B > 0.
         - Each colour component holds all of that colour's bodies as solids in a single shape. It has no sub-component per body, because that adds too much clutter when editing.
         - In STEP terms: a root `PRODUCT`, one child `PRODUCT` per colour, and one `SHAPE_REPRESENTATION` per colour holding its `MANIFOLD_SOLID_BREP`s.
       - **Body names:** the first body of a colour is `Black`, then `Black-1`, `Black-2`, … These names are written on the solids, but CAD tools may show generic names instead (Fusion ignored solid names in testing). The colour component's name is the one that matters.
       - **Numbering order:** by area, largest first, with ties broken top-to-bottom then left-to-right. The order is deterministic, so re-exporting gives the same names.
       - **The base** (when B > 0) is the `Base` component. It holds only the base slab (from 0 to B): one body per separate piece of art, `Base`, `Base-1`, … The base colour's islands (from B to B + C) are in that colour's own component, like every other colour.
     - **Colour styling** (`STYLED_ITEM` / `COLOUR_RGB`) is not required. It can be added later as a nice-to-have.
     - **Faces:** flat top and bottom faces bounded by the original curves, converted to B-splines. The side walls are straight extrusions of those curves.
     - **Geometry limits (permanent):**
       - Every body is a **solid** (`MANIFOLD_SOLID_BREP`). The file never contains loose surfaces or mesh bodies.
       - Every body is a **straight extrusion** of a flat outline: flat top and bottom, and vertical side walls.
       - No chamfers, fillets, drafts or sloped faces, in STEP or in the 3MF.
     - **Base-colour faces** (when B > 0) are never fused into the slab, as in the 3MF.
       - **Also why:** fused, the slab's top face would touch itself wherever two base-colour islands meet only at a corner. A face boundary can't do that, and `truck` rejects it (it failed on 21 of 52 test images). Separate bodies also keep every body a straight extrusion.
   - **SVG:** one `<path>` per face, built from the same Béziers.

## UI (single page)
- **Start screen:** the upload, and flat art's **Recent projects** list (see the master spec's **Saved projects**).
  - **Before upload,** it says the app takes a colour SVG of flat art, and that an image has to be vectorised first, for example in:
    - **Affinity** (free): **Vector → Image Trace**. Named first: the best tracer the user has used.
    - **Inkscape:** **Path → Trace Bitmap**.
  - **Only SVG files are accepted.** Any other file is refused with a message that says so and points to the same two apps.
- **Left panel:** the two **primary sliders** sit at the top, each paired with a number box for exact entry. The **X/Y size** control sits just below them. Everything else is in a collapsed **Advanced** section.
- **Centre:** tabs for **Original** (the uploaded SVG) and **3D**. A project opens on **3D**. Set by the user, 2026-11-24 for SVG projects; for every project since 2026-11-28.
- **Right:** a summary of the output colours: the numbered filament chips, with names and % coverage. An **"Edit colours"** button opens the colour-mapping editor.
- **Header:** "Download 3MF" (primary), "Download STEP" and "Download SVG". The STEP module loads on the first click and shows a spinner meanwhile.
  - Next to "Download 3MF" is a slicer choice: **PrusaSlicer**, or **Bambu Studio / Orca**. The last choice is remembered.
- **Persistence:** every piece of work is saved automatically as a project (see the master spec's **Saved projects**, and **Flat-art projects**). The "Recent projects" list on the start screen reopens them.

### Colour-mapping editor (modal, "Edit colours")
Its layout follows MakerWorld's lightbox-maker "Edit Color Details" dialog: a large canvas on the left and a colour panel on the right.

- **Header:** the title "Edit colours" and a close (×) button. Closing works like Cancel.
- **Canvas (left, most of the space):**
  - shows the **live result** (the painted output label map) on a checkerboard background, so transparent "outside" areas are visible
  - **Overlay controls, bottom-left:** an undo/redo group and a zoom in/out group. The mouse wheel also zooms, and dragging pans.
  - Hovering a row in the Mapping list highlights that detected colour's pixels on the canvas.
- **Colour panel (right):**
  - **"Colours in use":** a row of **numbered chips**, one per output colour. The number is the filament slot, and the chip's fill and number colour match the colour. An empty colour's chip shows its warning instead of a number, and the chips after it number on without a gap.
    - **Header actions:** **+** adds an output colour. The **brush** icon toggles paint mode.
    - **Clicking a chip** opens its details: a colour picker with hex input, the name, a "base" option, and delete. Delete asks where its colours should go.
    - **Dragging chips** reorders them, and so the filament slots.
    - The number of colours sits next to the chips.
  - **"Colour count":** the user's colour count (see **Pipeline**, step 4), from 1 to the number of detected colours, editable here and in **Advanced**. Changing it re-runs the automatic mapping.
    - Detected colours are grouped by the similarity map, so similar colours sit together.
    - The editor previews which two groups would merge next if the count dropped by one.
  - **"Mapping":** a two-column grid with one cell per detected colour, sorted by coverage. Each cell shows the detected colour as a **circle → the output chip** it maps to.
    - Clicking the target chip opens a picker of the output colours, plus "+ New colour".
    - **"Reset mapping"** sits in the section header.
  - **Paint mode (brush on):**
    - The active output colour is highlighted.
    - Hovering the canvas outlines the area under the pointer; clicking paints it, and shift-drag paints every area the pointer passes over.
    - Esc or the brush icon leaves paint mode.
- **Footer:** **Cancel** and **Confirm**.
  - Edits preview live in the modal.
  - Confirm saves them to the project's edit log; Cancel throws them away.
- **Keyboard:** Ctrl+Z / Ctrl+Shift+Z for undo/redo, B for the brush, Esc to leave paint mode or close.
- **Warning shown inline:** an output colour has nothing mapped or painted to it.

**Primary sliders:** both are **Z-axis** heights. The piece is printed lying flat on the bed, so in STEP each height is the **length of the extrusions**. These are the only two Z values the user controls: every colour shares the same layer height.

| Slider | Default | Range | Rule |
|---|---|---|---|
| **Colour layer height C** | 1.0 mm | 0.1–10 mm, step 0.05 | **Never 0.** The domain type `LayerHeight` can't hold 0 or a negative value, so an invalid value can't reach the engine. |
| **Base height B** | 3.4 mm | **0**–10 mm, step 0.05 | **0 means no base:** no base body, no base colour, and "Fill holes in base" is disabled. Stored as `Option<LayerHeight>`, where 0 becomes `None`. |

**X/Y size (aspect ratio always locked):**
- **The control:** one slider that scales the piece up or down in X and Y **together**, plus two linked number boxes, **X (mm)** and **Y (mm)**.
  - Dragging the slider updates both boxes.
  - Typing in either box sets the other from the aspect ratio.
- **The aspect ratio can't be changed.** It comes from the art bounds (see **SVG input**).
- **What's stored:** a single value, **mm per source pixel**. X and Y are always derived from it, so rounding can never change the aspect ratio. In the code this is the domain type `PrintScale`, and there is deliberately no way to set X and Y independently.
- **Accuracy:** the final model's bounding box, in the 3MF and the STEP, is exactly the X × Y shown. Values are displayed to 0.01 mm.
- **Range:** 20–300 mm on the longest side, with 100 mm as the default.

**Advanced:**

| Control | Default | Range |
|---|---|---|
| Output colours (the colour count; also set in the colour-mapping editor) | the number of detected colours | 1 to the number of detected colours |
| Curve tolerance (mesh only) | 0.02 mm | 0.005–0.2 mm |
| Fill holes in base | on | on / off (disabled when B = 0) |

**Removed 2026-11-28 with image input:** the Printability group (Fix thin features, thin-feature threshold), and in Advanced: Detected colours (max), Speckle area, Trace upscale, Smoothing tolerance and Corner threshold. The outside threshold, the background colour and the editor's eyedropper went with them.

## Flat-art projects
Flat-art projects follow the master spec's **Saved projects**: saving, storage, the **Recent projects** list and migration are the same for every applet. Each uploaded SVG becomes a project.

**What a flat-art project adds:**

| Field | Contents |
|---|---|
| **Original file** | the uploaded SVG, with its MIME type `image/svg+xml` |
| **Colour-mapping edit log** | the ordered list of mapping, painting and output-colour operations, including the undo position (Pipeline steps 4 and 5) |
| **Settings** | every slider and Advanced value: colour layer height C, base height B, `PrintScale` (X/Y size), the colour count and the rest |

Derived data is **not** stored: the label map, border map, meshes and exports. It's all recomputed from the file, edits and settings, and the results are deterministic.

**Projects saved before 2026-11-28:**
- **From an image:** they stay in **Recent projects**, marked as no longer supported. Opening one says so and offers to download the original image; delete works as usual. Nothing is deleted automatically. Set by the user, 2026-11-28.
- **From an SVG:** they open as before, with the same colours. Saved values of the removed settings (see **UI**, **Advanced**) are dropped on load. Their saved colour count was never applied to an SVG, so it loads as not set.

## Milestones
0. **Two tests, done first:**
   - **Slicers:** hand-write a two-colour square 3MF. Iterate until it opens as separate parts on filaments 1 and 2, with no splitting. The inputs needed are two-colour projects saved from PrusaSlicer and from Bambu Studio, to copy their metadata formats exactly.
     - **Outcome (2026-11-09):** each format works only in its own family, so there are two dialects.
       - The PrusaSlicer format opens in Orca as one body.
       - The Bambu format opens in PrusaSlicer as separate objects, all on extruder 1.
       - Details: `spikes/3mf/FINDINGS.md`.
   - **STEP:** build two islands of one colour, plus a base, from a square with a Bézier-curved hole. Write them as STEP with `truck` (git-pinned) and compile the same code to WASM. Confirm in **Fusion** that the file opens cleanly and shows the colour components with their bodies. Onshape is checked once as a sanity test.
     - If `truck` fails a check, retry it with `monstertruck`. If both fail, use the hand-written writer.
     - **Outcome (2026-11-09):** `truck` master passed, natively and in WASM, and the file opens cleanly in Fusion.
       - The grouped-bodies structure (one named component per colour) was chosen.
       - Fusion ignores names on solids, and one component per body was too cluttered.
       - Details: `spikes/step/FINDINGS.md`.
1. **Native engine and CLI:**
   - Set up the workspace: `step-studio-domain`, `step-studio-ports` with `testkit` conformance suites, and `step-studio-pipelines`.
   - Write the first adapters, and `stepstudio in.png out.3mf --slicer prusa|bambu --output-colors 8 ...` running stages 1–9 (3MF + SVG).
   - Conformance tests run in CI from day one. Golden test: Jolteon PNG → no gaps between colours, each dialect opens in its slicer as separate parts on the right extruders, about 100 mm, no repair warnings, and much smaller than the 10.8 MB reference. A second golden test with B = 0 checks that there is no base part, and that the colours start at z=0 and still meet with no gaps.
2. WASM build and worker, plus a minimal Svelte UI with the 2D tabs and download.
3. three.js preview, the colour-mapping editor (mapping, output colours, paint mode, eyedropper pins, undo/redo), the X/Y size control and saved projects.
4. **STEP export:** `step-studio-step-truck` (or the fallback adapter, if milestone 0 forced a switch), `step-studio-wasm-step` loaded on demand, plus a `--step` flag on the CLI. Golden test: Jolteon STEP opens with one named component per output colour (plus `Base`), one solid per island inside it, and no repair needed.
5. Polish: the SVG download, and deploying the static site.
6. **After v1:** outline mode became a separate applet, since redefined as [acrylic flat to paint](acrylic-flat-to-paint.md).
7. **Image input dropped (2026-11-28, set by the user):** flat art takes SVGs only. The in-app colour vectoriser traced poorly, and better vectorisers exist outside the app (Affinity, Inkscape). Its colour detection (k-means), edge tones, the eyedropper (pins included) and the vectorisation settings were removed; the tracing, fitting and pixel crates stay in the workspace as shared crates. The colour count, until then image-only, applies to SVGs (2026-12-03). The milestones above describe the app as it was built, images included.

## Later (v2 candidates)
- colour styling in STEP (`STYLED_ITEM`), on top of the names
- a keyhole or hanger slot for wall art
- a text or logo on the base underside
- multiple pieces per plate

## Open questions
- None at present.
