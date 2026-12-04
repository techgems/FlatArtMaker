# 29: App shell, applet sidebar and routing

**Completed:** 2026-12-04 · commit ace60e6

**Scope:** sitewide (the shell around every applet) · **Depends on:** 28 · **Spec:** [`SPEC.md`](../../../SPEC.md) ("UI shell", "Saved projects", "Front end")

## Goal
StepStudio gets a shell that every applet sits in:
- a **compact sidebar** to switch between the home page and the applets
- a URL for each place
- a per-applet **Recent projects** list, as the spec's **Saved projects** says

Flat art moves into the shell unchanged. The home page here is a **placeholder**; task 30 builds the real one.

## Why after 28
The sidebar is shadcn-svelte's `Sidebar`, so 28's setup, theme and `--sidebar-*` tokens come first.

## Ask the user before starting
List these with the recommendation, and change nothing until the user answers:
1. **URLs:**
   - *Recommended:* history routing, with `/` for home, `/flat-art` for its project list and `/flat-art/<projectId>` for an open project. Clean URLs suit task 23 (SEO), and reloading keeps the open project. Pages already serves `index.html` for unknown paths.
   - *Alternative:* hash routing (`/#/flat-art`), which needs no server fallback. Note for the future Tauri build (see memory, product direction): confirm its asset server falls back to `index.html`, or use hash routing there.
2. **Router:** a small in-house router in its own module (paths are few and fixed; no new dependency), or a library? *Recommend in-house.*
3. **Acrylic flat to paint** is exploratory. In the sidebar, show it disabled with a "Coming soon" badge, or hide it? *Recommend hidden until the applet has a page.* Its spec isn't touched either way (memory: acrylic direction).
4. **The `flatart:` storage prefix:** if task 27 decided to migrate it, this task uses the new prefix. If not, the history marker `flatart:workspace` keeps it.

## Decisions (user, 2026-12-04)
1. **URLs:** history routing: `/`, `/flat-art`, `/flat-art/<projectId>`.
2. **Router:** a library: **`sv-router`** 0.20.0 (MIT; one dependency, `esm-env`, MIT), with routes defined in code. Its optional Vite peer needs 8.3.8 or later, so Vite moves from 8.3.6 to 8.3.8 (range `^8.3.8`). It has a hash mode for the Tauri build. The pure path parsing and its tests stay ours; `sv-router` matches routes and drives history.
3. **Acrylic flat to paint:** shown in the sidebar **disabled, with a "Coming soon" badge**. Its registry status is `soon`, which no route, home card or link uses. Its spec is untouched.
4. **Storage prefix:** task 27 kept `flatart:`, so it stays.

## Work
### Applet registry
One list that names every applet. The sidebar, the router and the home page all read it; nothing else hard-codes an applet.
- Each entry has: `id` (`flat-art`), display name ("Flat art"), a short one-line description, an icon (from 28's set), a path and a status (`ready` or `hidden`).
- It also holds a **lazy import** of the applet's page, so each applet's code (and the engine WASM) loads only when the applet is opened.
- The registry lives in its own module. Applets don't import the shell; the shell imports applets only through the registry.

### Shell module (`src/modules/shell/`)
- **Layout:** `SidebarProvider` + `Sidebar` (`collapsible="icon"`) + `SidebarInset` holding a top bar and the routed page.
- **Sidebar:**
  - **Header:** the StepStudio wordmark (text until a logo exists). It links to `/`.
  - **Items:** Home, then each `ready` applet from the registry, each with its icon and a `Tooltip` showing its name when the sidebar is collapsed.
  - **Current place:** the matching item is active and has `aria-current="page"`.
  - **Collapsed by default** to the icon rail on desktop. `Ctrl/Cmd+B` and the trigger expand it, and the choice is remembered (shadcn's cookie or `localStorage`; with no SvelteKit, check which one the component uses).
  - **Mobile:** it opens as a sheet from the top bar's trigger.
- **Top bar:** the sidebar trigger, the page's title, and a slot the open applet fills (flat art puts its file name, "My projects" back button and `DownloadBar` there).
  - `EngineBadge` goes to the flat-art page's area, not the shell: the home page doesn't load the engine.
- **Document title:** `StepStudio` on home and `<Applet> · StepStudio` elsewhere.
- **Not found:** an unknown path shows a not-found view inside the shell, with links to home and each applet.
- **Landmarks:** exactly one `<main>` in every state (it also covers task 23's `landmark-one-main`). The sidebar is a `<nav aria-label="Applets">`.

### Router (`src/modules/router/`, or inside `shell` if it stays tiny)
- **State:** a `.svelte.ts` class holding the current route, parsed from `location`. It handles `popstate` and exposes `go(path)` (push) and `replace(path)`.
- **Pure parsing:** it maps a path to a route (`home`, `applet` + optional `projectId`, `notFound`), with unit tests.
- **Absorbs the workspace history entry:** today `App.svelte` pushes a `flatart:workspace` entry so Back returns to the project list. With routes, opening a project pushes `/flat-art/<id>` and Back pops it, so `WORKSPACE` and its `onpopstate` handler go.
- **Reload and deep links:** loading `/flat-art/<id>` opens that project. An unknown or deleted id falls back to `/flat-art` with a short notice.

### Flat art as an applet page
- Move the flat-art UI out of `App.svelte` into a flat-art page component, in a `flat-art` module. Its state set-up, its context set-ups and its handlers (`openFile`, `reopen`, `closeProject`) move with it. The page content is otherwise unchanged.
- **Wiring stays in one place:** `App.svelte` still constructs the concrete adapters (`createWorkerEngineClient`, `createBrowserProjectStore`) and hands them down. Per the product direction, a desktop build will swap them there.
- **The engine starts lazily:** the worker client is created the first time an applet that needs it opens, and is kept for the session after that. The home page loads no WASM (check the network panel).

### Projects per applet (SPEC "Saved projects")
- Add the **Applet** field to the saved project record, bump `schemaVersion`, and migrate: records without the field belong to `flat-art`.
- `Projects` lists, creates and reopens projects for one applet. Flat art's **Recent projects** shows only its own.
- A project opened by URL under the wrong applet redirects to its own applet's URL.
- This is a `ProjectStore` change in the web layer only; no Rust port or domain type changes. If it turns out to need one, stop and flag it.

### Home placeholder
`/` shows the StepStudio name, one line saying what it does, and a card per `ready` applet linking to it. Task 30 replaces it.

## Not in this task
The real home page content (30), SEO files and meta tags (23), a logo, and the acrylic applet's page.

## Acceptance
- `./ci.ps1` passes. There are unit tests for path parsing, the registry and the project-record migration.
- Every changed `.svelte` file passes the Svelte autofixer with no issues. Modules import each other only through `index.ts`.
- In the built-in browser, with the dev server:
  - **Home:** `/` shows the placeholder. The network panel shows no `.wasm` request until flat art is opened.
  - **Sidebar:** it starts collapsed, with tooltips on each icon. Expanding it with `Ctrl+B` or the trigger works, and the state survives a reload. The active item is marked, and on a 390 px wide viewport it opens as a sheet.
  - **Projects and history:**
    - Open Dragonite: the URL becomes `/flat-art/<id>`.
    - Back returns to `/flat-art`; Forward reopens the project.
    - A reload on `/flat-art/<id>` reopens it.
  - **Missing pages:** `/nope` shows the not-found view; a deleted project's URL falls back to `/flat-art` with a notice.
  - **Old projects:** a project saved before this task appears in flat art's list and opens.
  - **Flat art works as it did after 28:** editor, colour count, tabs, all three downloads, rename and delete.
  - **Landmarks:** exactly one `<main>` on home, on the list, while loading, on an open project and on not-found.
  - No console errors.
- **A production build served by `vite preview`:** a hard reload on `/flat-art` and on `/flat-art/<id>` works (it's a static SPA fallback; check how Pages behaves in the deploy notes).
