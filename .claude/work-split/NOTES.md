# Work notes

Measurements and findings that later tasks may need.

## WASM size (`step-studio-wasm`, release)

| Date | Task | `.wasm` | gzip -9 | Vite build (gzip) | Notes |
|---|---|---|---|---|---|
| 2026-11-11 | 14 | 707,917 B | 299,555 B | 707.92 kB (304.29 kB) | All adapters: k-means, mapping, raster, graph tracer, kurbo fitter, mesh, i_triangle, SVG, 3MF (zip + zlib-rs + png). `opt-level = "s"`, LTO, wasm-opt. |
| 2026-11-18 | 22 | 1,381,900 B | 583,448 B | – | Plus SVG import: usvg, linesweeper and the in-house vector stages. Kept in the main engine at the user's choice. |
| 2026-12-03 | 26 | 1,284,397 B | 544,879 B | – | SVG only: k-means, the graph tracer and kurbo fitting leave the engine. Was 1,399,402 B (591,327 B gzip) just before. |

## Removed in task 26 (2026-12-03)

Flat art takes SVG only. The removed code is in commit `65856bd`, the last commit before task 26.
- **`flatart-quant-kmeans`** (the whole crate), the `ColorQuantizer` port and its testkit, `QuantSettings`, `DetectedColourLimit`, and the `palette` workspace dependency.
- **The mode filter** in `step-studio-raster::clean_up` (speckle merging stays).
- **Edge tones:** the folding in `step-studio-mapping` (`auto.rs`, `layout.rs`) and `edge_tones` in `SimilarityTree`.
- **Eyedropper pins:** `EditOp::PinDetected`, `EditLog::pins`, the editor's pin and eyedropper actions, `image-sampler.ts`.
- **The vectorisation settings:** detected colours, speckle area, trace upscale, smoothing, corner threshold, the thin-feature fix, and the load settings. `Settings` is version 2; v1 settings still load.
- **The image flow:** the pipeline's image stages (`set_image`, `loaded`, `cleaned`, `printable`), `Engine.loadImage`, the CLI's PNG input and its `--no-thin-fix`, `--min-width` and `--fitter` flags, the Jolteon goldens and fixture.
- **Kept, unwired,** for the acrylic applet's brightness tracing: `step-studio-raster`, `step-studio-trace-graph`, `step-studio-fit-*`, the CLI's PNG reader and the web's `decode-image.ts`, with their tests.

## Browser vs CLI output (task 14)

- The Jolteon 3MF from `npm run dev` (debug button) is byte-identical to the CLI's, for both slicers. 2026-11-11 SHA-256:
  - prusa: 2,021,910 B, `549f3408e4ae7cbe982e6ba8f43ab3ec8ecbfaa85667fb9219b29cdf870ebc1a`
  - bambu: 1,980,681 B, `5ef3fdeed2399dc855bfce38e17df0f773ad628f513b333bde90e897d38d4756`
- This needed the zip host system pinned to Unix in `step-studio-3mf`. The `zip` crate records DOS on Windows and Unix elsewhere (WASM included), which changed 5 bytes of the central directory.
- Browser decoding (`createImageBitmap` with `premultiplyAlpha: 'none'`, then a 2D canvas) gave the same pixels as the CLI's PNG decoder for Jolteon.
- In the dev build (debug WASM), the export takes about 17 s with the browser pane hidden. The release build is much faster: about 1.4 s in Node.
