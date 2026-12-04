# 28: shadcn-svelte and the dark theme

**Completed:** 2026-12-03 · commit aa498d7

**Scope:** sitewide (every web module's styling) · **Depends on:** 27 · **Spec:** [`SPEC.md`](../../../SPEC.md) ("UI shell", "Front end")

## Goal
The UI is built on **shadcn-svelte** with one **dark** theme: **orange** primary, **blue/cyan** secondary and contrast. Every existing screen keeps working and looks like one system. Behaviour doesn't change. The sidebar and routing are task 29; the home page is task 30.

## Why after 27
Task 27 rewrites `web/package.json` (the `wasm:*` scripts) and the engine module's files. This task also edits `package.json` and every module's components. Doing this one first would mean reworking 27's renamed paths.

## Ask the user before starting
List these with the recommendation, and change nothing until the user answers:
1. **New dependencies** (approval rule, see `.claude/CLAUDE.md` and memory). shadcn-svelte needs:
   - `tailwindcss` and `@tailwindcss/vite` (Tailwind v4)
   - `bits-ui`, `tailwind-variants`, `tailwind-merge`, `clsx` and `tw-animate-css`
   - an icon set
   - Check each licence (MIT or Apache, as for crates) and record it.
2. **Icon set:** shadcn's default `@lucide/svelte`, or Phosphor (the `landing-page-design` skill's pick)? *Recommend Lucide: shadcn components ship with it, and mixing sets looks uneven.*
3. **Font:** the skill bans Inter and system defaults and allows Geist or Manrope (one typeface; Geist Mono only for numbers and code). *Recommend Geist, self-hosted through `@fontsource-variable/geist`, so nothing loads from a third party.*
4. **The skill's reach:** its description makes it apply to *all* web UI (spacing scale, type scale, background list). Should its Part B visual rules govern the applets or only the home page? *Recommend the home page only, with the skill's description narrowed to match.* Changing the skill file needs the user's yes.
5. **Light theme:** the app follows `prefers-color-scheme` today. *Recommend dark only, as the spec says, with no light theme and no toggle.*

## Decisions (the user, 2026-12-03)
1. **Dependencies approved:** `tailwindcss` and `@tailwindcss/vite` 4.3.5, `bits-ui` 2.22.0, `tailwind-variants` 4.1.0, `tailwind-merge` 3.7.3, `clsx` 2.1.1, `tw-animate-css` 1.4.0 (all MIT), plus the two below.
2. **Icons:** `@lucide/svelte` 1.87.0. Its licence is ISC, accepted as equivalent to MIT.
3. **Font:** Geist, self-hosted through `@fontsource-variable/geist` 5.3.0. The font is SIL OFL-1.1, accepted for fonts.
4. **The `landing-page-design` skill** governs the home page only; its description is narrowed to match.
5. **Dark only:** no light theme and no toggle.

## Work
### Setup
- Add Tailwind v4 through its Vite plugin, and run `npx shadcn-svelte@latest init` for **Vite without SvelteKit**:
  - `components.json` at `web/`
  - the `$lib` alias, or the aliases the CLI asks for, in both `vite.config.ts` and `tsconfig.json`
- **Where shadcn code lives:** the generated components are truly shared, so they go in `src/shared/ui/` (one folder per component, as the CLI makes them). The `cn` helper sits next to them, in `src/shared/ui/utils.ts`, not in a global utils folder.
- **Generated, then owned:** components are added with `npx shadcn-svelte@latest add <name>`, not hand-written. After that they're our code: they pass ESLint, Prettier, `svelte-check` and the Svelte autofixer like any other file. Change them only for the theme or a real bug, and note why in a comment.
- `src/app.css` becomes the Tailwind entry: imports, `@theme inline` and the theme tokens.

### Theme
- **Dark only:** set the shadcn tokens in `:root` (or put `class="dark"` on `<html>` in `index.html`, whichever the CLI's setup needs). Drop the `prefers-color-scheme` block.
- **Tokens:** set every shadcn token (`--background`, `--foreground`, `--card`, `--popover`, `--primary`, `--secondary`, `--accent`, `--muted`, `--destructive`, `--border`, `--input`, `--ring`, `--chart-*`, `--sidebar-*`) in `oklch`:
  - `--primary`: orange, with a dark `--primary-foreground` if white text doesn't reach 4.5:1 on it
  - `--secondary` and `--accent`: blue/cyan, so links, focus rings (`--ring`), selected tabs and info states carry the contrast colour
  - surfaces: near-black neutrals with no tint toward either brand colour
  - warning stays amber and distinct from the orange primary
- **Contrast:** every text and background pair the tokens produce reaches WCAG AA (4.5:1 for body text, 3:1 for large text and UI outlines). Record the measured ratios in [`NOTES.md`](../NOTES.md).
- **Remove the old tokens:** every `var(--color-*)` and `var(--radius)` (139 uses in `App.svelte`, `app.css` and the module components) moves to Tailwind classes or the shadcn tokens. When this task ends, no `--color-*` variable remains.
- **Colours that aren't theme:** the filament and output colours shown in chips, swatches, the editor canvas and the 3D model are data and never take theme colours. The checkerboard behind transparent art (`--color-check`) becomes a neutral pair of tokens.

### Replace hand-rolled primitives
Use the shadcn component where one fits. Keep a custom component where it doesn't, restyled with the tokens.

| Today | Becomes |
|---|---|
| Plain `<button>`s (back, downloads, editor actions, project-card actions) | `Button` (variants: default = primary orange, secondary, outline, ghost, destructive) |
| `colour-mapping/components/Popover.svelte` | `Popover` (delete the custom one if every use fits) |
| `ColourEditorDialog.svelte`'s dialog element | `Dialog` |
| Delete-project confirmation | `AlertDialog` |
| `preview-2d` tabs (Original, 3D) | `Tabs` |
| `NumberField` / `NumberBox` / sliders in `controls` | `Slider` + `Input` + `Label`; keep the modules' own clamping logic |
| `AdvancedSection` | `Collapsible` (or `Accordion`) |
| Project cards and the new-project card | `Card` |
| `EngineBadge`, colour counts | `Badge` |
| `StorageNotice`, `UploadNotice`, editor warnings | `Alert` |
| Download choices (slicer picker) | `DropdownMenu` or `Select` |
| Icon-only buttons | `Tooltip` with the button's name |

- **Module boundaries hold:** modules import `src/shared/ui/*`. They still import each other only through `index.ts`, and the UI still reaches the engine and three.js only through `EngineClient` and `MeshViewer`.
- **Layout stays the same:** three columns in the workspace, the projects grid on the start screen and the same breakpoints. Restyle, don't redesign. (Task 29 moves the header into the shell.)
- Keep every existing `aria-label`, role and keyboard path; bits-ui must not lose any of them.
- **The three.js view:** its background follows the theme's background token, passed in through `MeshViewer` options. `three` is never imported into a component.

## Not in this task
The sidebar, routing, a home page, a logo, the product name in the header (task 29), or new screens.

## Acceptance
- `./ci.ps1` passes (lint, check, tests, production build).
- Each new dependency's licence is MIT or Apache (or as **Decisions** accepts) and recorded in [`NOTES.md`](../NOTES.md), with the size of `dist/` (JS and CSS, gzipped) before and after.
- No `--color-` variable remains in `web/src`. Every shadcn token is defined, and the contrast table is in `NOTES.md`.
- Every changed `.svelte` file passes the Svelte autofixer with no issues.
- In the built-in browser, with the dev server:
  - The page is dark. Primary actions are orange; focus rings, selected tabs and links are blue/cyan.
  - Everything that worked before task 28 still works: open the Dragonite SVG, edit colours in the dialog, change the colour count, switch tabs, all three downloads, rename and delete a project (with confirmation), and reopen a saved project.
  - Keyboard alone can reach and work every control, with a visible focus ring.
  - The layout works at 390 px wide with no horizontal scroll.
  - No console errors.
- Lighthouse accessibility on the start screen doesn't drop below what task 20 measured (98).
