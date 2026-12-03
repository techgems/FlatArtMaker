# FlatArtMaker

Turns a finished colour SVG (from a drawing app, or an image vectorised with Affinity's Image Trace or Inkscape's Trace Bitmap) into a colour-separated 3MF for multi-material printing, plus a STEP file for CAD and an SVG of the result. Everything runs in the browser; the app is a static site. This is the first applet; more are planned. [SPEC.md](SPEC.md) is the master specification, and each applet has its own spec in [`specs/`](specs/), starting with [flat art](specs/flat-art.md).

The engine is a Rust workspace (`crates/`) compiled to WebAssembly. The UI is Svelte 5 + TypeScript in `web/`.

## Prerequisites
- **Rust**, through [rustup](https://rustup.rs). `rust-toolchain.toml` installs the right toolchain and the `wasm32-unknown-unknown` target on first use.
- **On Windows:** the MSVC C++ build tools, which Rust needs to link build scripts and proc macros, even for WebAssembly.
- **Node 24 or later.**
- **PowerShell 7 or later** (`pwsh`), to run the build pipeline. Windows only ships Windows PowerShell 5.1, so install it with `winget install Microsoft.PowerShell`. It also runs on macOS and Linux.

## Development
From `web/`:

```sh
npm install
npm run dev
```

`npm run dev` builds the WebAssembly in dev mode, then starts Vite.

## Building and testing
One script, run from the repository root, does every check, every test and the production build:

```powershell
./ci.ps1
```

It's the project's CI pipeline, run on your own machine. In order, it runs:
1. the Rust format check
2. the Rust lint (clippy, warnings as errors)
3. the Rust tests
4. a clean install of the web dependencies (`npm ci`), only with `-Install`
5. the production build: the release WebAssembly, the type check, then the static site in `web/dist/`
6. the web lint
7. the web tests

It stops at the first step that fails and exits with that step's exit code, then prints a summary with each step's time. When it exits with 0, `web/dist/` holds a build that passed everything.

By default it uses the web dependencies already installed in `web/node_modules`. Pass `-Install` on the first run, and after the dependencies change (a pull, or an edit to `package.json`):

```powershell
./ci.ps1 -Install
```

It deletes `web/node_modules` and installs exactly what `package-lock.json` lists.

## Deploying
The site is hosted on Cloudflare Pages. It's built on your machine and uploaded with [Wrangler](https://developers.cloudflare.com/workers/wrangler/), Cloudflare's CLI, pinned as a dev dependency in `web/`. Cloudflare doesn't build it, because its build image has no Rust.

Two scripts at the repository root do everything. You need a Cloudflare account; the free plan is enough.

### 1. Set up (once)
```powershell
./setup-cloudflare.ps1
```

It installs the web dependencies, signs Wrangler in to Cloudflare (it opens the browser, unless you're already signed in), and creates the Pages project `flatartmaker` with production branch `master`. It's safe to run again: each step is skipped when it's already done.

The project is a **Direct Upload** project: Cloudflare serves the files you upload and never builds anything itself.
- The site is served at `flatartmaker.pages.dev`. If that name is taken, Cloudflare adds a few random characters; the script prints the real address.
- **The production branch is `master`.** A Direct Upload project has no setting for it in the dashboard, and changing it later takes Cloudflare's API.
- A Direct Upload project can't be switched to Git integration later. Moving to Git integration would mean creating a new project.
- To use your own domain, add it in the Cloudflare dashboard: **Workers & Pages** → **flatartmaker** → **Custom domains**.

### 2. Release
```powershell
./release.ps1
```

1. It refuses to run with uncommitted changes or a detached HEAD, so every deployment matches a commit.
2. It runs `./ci.ps1`. Any failure stops the release, with nothing deployed. `./release.ps1 -Install` passes `-Install` on to it.
3. It uploads `web/dist/`, tagged with the branch and commit.

- **Where it goes:** from `master`, the upload goes live on the production site. From any other branch, it becomes a preview at `<branch>.flatartmaker.pages.dev`, and production is left alone. The script says which before it starts.
- **Only changed files are sent.** Wrangler uploads only the files Cloudflare doesn't already have, so the upload takes seconds.
- **Every deployment keeps its own address**, `<id>.flatartmaker.pages.dev`. Deployments are kept for at least 30 days, and the latest 100 are always kept.

### Checking and rolling back
List the deployments, from `web/`:

```sh
npx wrangler pages deployment list --project-name flatartmaker
```

To roll back, open the Cloudflare dashboard: **Workers & Pages** → **flatartmaker** → **Deployments**, then choose **Rollback** on an earlier production deployment.
