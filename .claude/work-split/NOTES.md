# Work notes

Measurements and findings that later tasks may need.

## WASM size (`step-studio-wasm`, release)

| Date | Task | `.wasm` | gzip -9 | Vite build (gzip) | Notes |
|---|---|---|---|---|---|
| 2026-11-11 | 14 | 707,917 B | 299,555 B | 707.92 kB (304.29 kB) | All adapters: k-means, mapping, raster, graph tracer, kurbo fitter, mesh, i_triangle, SVG, 3MF (zip + zlib-rs + png). `opt-level = "s"`, LTO, wasm-opt. |
| 2026-11-18 | 22 | 1,381,900 B | 583,448 B | – | Plus SVG import: usvg, linesweeper and the in-house vector stages. Kept in the main engine at the user's choice. |
| 2026-12-03 | 26 | 1,284,397 B | 544,879 B | – | SVG only: k-means, the graph tracer and kurbo fitting leave the engine. Was 1,399,402 B (591,327 B gzip) just before. |
| 2026-12-11 | 36 | 1,348,219 B | 567,493 B | – | Plus the acrylic engine: `AcrylicEngine`, `AcrylicPipeline` and the closing gap finder. Was 1,285,008 B (544,828 B gzip) just before. |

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

## UI stack and theme (task 28, 2026-12-03)

**New web dependencies** (all self-hosted; nothing loads from third parties):

| Package | Version | Licence | Notes |
|---|---|---|---|
| `tailwindcss`, `@tailwindcss/vite` | 4.3.5 | MIT | dev |
| `tw-animate-css` | 1.4.0 | MIT | dev |
| `bits-ui` | 2.22.0 | MIT | shadcn-svelte's primitives |
| `tailwind-variants` | 3.3.1 | MIT | shadcn-svelte 1.8.2 pins v3, not the 4.1.0 named when approved |
| `tailwind-merge` | 3.7.3 | MIT | |
| `clsx` | 2.1.1 | MIT | |
| `@lucide/svelte` | 1.87.0 | ISC | accepted by the user |
| `@fontsource-variable/geist` | 5.3.0 | OFL-1.1 | accepted by the user |
| `@internationalized/date` | 3.12.4 | Apache-2.0 | required peer of `bits-ui`; not listed when approved |

**Build size** (`web/dist`, gzip -9):

| | Before | After |
|---|---|---|
| JS | 184,755 B | 269,174 B |
| CSS | 4,374 B | 11,908 B |
| Geist woff2 | – | 76,749 B for 5 subsets; the browser fetches only the subsets a page uses (latin: 29,400 B) |

**Tokens:** every colour is an oklch token in `web/src/app.css`. The only `--color-*` names left in `web/src` are the `@theme inline` mappings Tailwind needs.

**bits-ui state variants:** the generated components use `data-open:`, `data-active:` and similar shorthands, but bits-ui marks state with `data-state` and `data-orientation`. `app.css` defines `@custom-variant`s that map them.

**Contrast** (WCAG 2; alpha composited in gamma sRGB, as browsers do). Every pair passes:

| Text / mark | On | Ratio | Needs | Use |
|---|---|---|---|---|
| `--foreground` | `--background` | 17.40:1 | 4.5:1 | body text |
| `--card-foreground` | `--card` | 16.28:1 | 4.5:1 | text on cards and panels |
| `--popover-foreground` | `--popover` | 15.59:1 | 4.5:1 | text in popovers, menus, dialogs |
| `--muted-foreground` | `--background` | 8.47:1 | 4.5:1 | secondary text on the page |
| `--muted-foreground` | `--card` | 7.93:1 | 4.5:1 | secondary text on cards |
| `--muted-foreground` | `--muted` | 6.94:1 | 4.5:1 | secondary text on muted fills |
| `--primary-foreground` | `--primary` | 7.89:1 | 4.5:1 | primary (orange) buttons |
| `--secondary-foreground` | `--secondary` | 10.62:1 | 4.5:1 | secondary (cyan) buttons |
| `--accent-foreground` | `--accent` | 11.03:1 | 4.5:1 | hover / selected items |
| `--secondary` | `--background` | 10.85:1 | 4.5:1 | links and selected tabs on the page |
| `--secondary` | `--card` | 10.15:1 | 4.5:1 | links and selected tabs on cards |
| `--primary` | `--background` | 8.06:1 | 4.5:1 | orange text on the page |
| `--destructive` | `--background` | 7.00:1 | 4.5:1 | error text on the page |
| `--destructive` | `--card` | 6.55:1 | 4.5:1 | error text on cards |
| `--destructive-foreground` | `--destructive` | 6.85:1 | 4.5:1 | solid destructive fill |
| `--warning` | `--background` | 12.76:1 | 4.5:1 | warning text on the page |
| `--warning` | `--card` | 11.94:1 | 4.5:1 | warning text on cards |
| `--warning-foreground` | `--warning` | 12.48:1 | 4.5:1 | solid warning fill |
| `--ring` | `--background` | 10.85:1 | 3:1 | focus ring (UI outline) |
| `--ring` | `--card` | 10.15:1 | 3:1 | focus ring on cards |
| `--input` | `--background` | 3.55:1 | 3:1 | form-control outline |
| `--input` | `--card` | 3.32:1 | 3:1 | form-control outline on cards |
| `--primary` | `--background` | 8.06:1 | 3:1 | primary button edge against the page |
| `--destructive` | `--destructive` at 15% over `--background` | 5.81:1 | 4.5:1 | destructive button |
| `--destructive` | `--destructive` at 20% over `--background` | 5.33:1 | 4.5:1 | destructive button, hover |
| `--destructive` | `--destructive` at 15% over `--card` | 5.31:1 | 4.5:1 | destructive button on a card |
| `--destructive` | `--destructive` at 20% over `--card` | 4.86:1 | 4.5:1 | destructive button on a card, hover |

**Checks:**
- Lighthouse 13.6.0 (headless Edge, mobile, start page): accessibility 98, the same as task 20.
- Its one miss, no `<main>` landmark on the start screen, predates this task: `<main>` is only in the editor view.
- No horizontal scroll at 390 px on the start screen or the editor.
- With the browser pane hidden, `requestAnimationFrame` doesn't run, so bits-ui dialogs stay mounted (`data-state="closed"`) after closing. Check closing in a visible pane.

## App shell and routing (task 29, 2026-12-04)

**Dependencies:**

| Package | Version | Licence | Why |
|---|---|---|---|
| `sv-router` | 0.20.0 | MIT | history routing, lazy routes, layout; one dependency (`esm-env`, MIT) |
| `vite` | 8.3.6 → 8.3.8 | MIT | `sv-router`'s peer range |

**Bundle split** (`vite build`):
- `index` 326 kB (101 kB gzip): the shell, router, registry and project store.
- `flat-art` 158 kB (41 kB gzip): loaded on the first visit to `/flat-art`.
- `three-mesh-viewer` 554 kB (137 kB gzip) and the worker with the WASM: loaded only once a project opens.
- Home fetches only `index`: no worker, no `.wasm`, no three.js (checked in `vite preview`).

**Deep links on Pages:** `public/` has no `404.html`, so Cloudflare Pages serves `index.html` for any unknown path and `/flat-art/<id>` loads without a `_redirects` file. Adding a `404.html` would switch that off.

**Contexts across the top bar:** a page's `TopBarActions` snippet renders in the shell's top bar, outside the page, where the page's contexts don't reach. `TopBarActions` captures `getAllContexts()` and `TopBarOutlet` sets them again before rendering the snippet.

**Sidebar links:** handlers go on `Sidebar.MenuButton`, which chains them with the tooltip's. Set on the `<a>` in the `child` snippet, the spread `props` replace them.

**Old projects:** records without `applet` (schema 2) migrate to flat-art in memory and are written as schema 3 on their next save.

## Home page (task 30, 2026-12-04)

**`"sideEffects": ["*.css"]` in `web/package.json`:** it tells the bundler that importing one of our modules does nothing but define things, so a barrel's (`index.ts`) unused re-exports are dropped. Before it, the home page pulled flat art's project grid and its dialogs into the shared chunk through `modules/projects`. If a module ever has to run something on import, list it there too.

**Hero preload:** `index.html` preloads the hero image on `/` only, with the same `srcset` and `sizes` as `HeroSection.svelte`. Swapping the art means changing both.

**Lighthouse on this machine:** run it with a fixed port. Without one, chrome-launcher waits for Edge to print its debugging port on stderr, which this Edge doesn't do.
```powershell
$env:CHROME_PATH = "C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
npx --no-install lighthouse@13.6.0 http://localhost:4173/ --port=9333 --form-factor=mobile --chrome-flags="--headless=new" --output=json --output-path=lh.json
```
Performance runs at 95 on all three runs, at the edge of the target. The rest of the critical JavaScript is the Svelte runtime, bits-ui and the class-name helpers (`tailwind-variants`, `tailwind-merge`) that the shell needs.

**Text styles:** `src/shared/styles/text-styles.css` defines the skill's named styles (`heading-1`, `title-2`, `body-6`, `caption-2` …) as Tailwind utilities, plus the `ease-weighted` curve. They're for the home page; the applets keep their own sizes.
