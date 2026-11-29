# 20: Deploy
**Completed:** 2026-11-24 · commit ac39c60

**Depends on:** 15 · **Spec:** Stack (Hosting), Milestones 5

## Goal
Publish `web/dist/` as a static site on Cloudflare Pages. It's built on the developer's machine and uploaded with Wrangler, Cloudflare's CLI. There is no CI service.

## Decisions
Set by the user (2026-11-23).
- **Deploy from the developer's machine with Wrangler** (`wrangler pages deploy`), not from GitHub Actions or Cloudflare's Git integration.
  - Cloudflare's build image has no Rust. Building there would mean installing rustup and compiling every crate from scratch on each build, within a 20-minute limit.
  - The repository may become private, and then GitHub Actions minutes cost money.
  - One developer for the foreseeable future, so a manual deploy is enough.
- **The Pages project is a Direct Upload project.**
  - A Direct Upload project can never be switched to Git integration. Moving to Git integration later means creating a new project.
  - It has no production-branch setting in the dashboard, so the branch is set to `master` when the project is created. Changing it later takes Cloudflare's API.
- **Deploys only happen by hand, through scripts** at the repository root, so each one is repeatable:
  - `ci.ps1`, the local CI pipeline: every check, every test and the production build. It stops at the first failure.
  - `setup-cloudflare.ps1`, run once: signs Wrangler in and creates the project.
  - `release.ps1`: refuses uncommitted changes, runs `ci.ps1`, then uploads `web/dist/`.

## Already in place (2026-11-24)
- **The three scripts** above, and the README's "Building and testing" and "Deploying" sections, which point to them.
- **Wrangler** 4.168.0, an exact-pinned dev dependency of `web/`.
- **`.gitignore`** ignores `.wrangler/`, the folder Wrangler writes its local state into. If it weren't ignored, it would make the tree dirty and block the next release.

## Verified (2026-11-24, commit ac39c60)
- `./setup-cloudflare.ps1` found the `flatartmaker` project (Direct Upload, `flatartmaker.pages.dev`) and created nothing.
- `./release.ps1` from `master` passed CI and deployed to **Production**. From a throwaway branch `preview-check`, it deployed to **Preview** at `preview-check.flatartmaker.pages.dev`; production stayed on its deployment. The second upload sent 0 of 8 files. The preview was then deleted (`wrangler pages deployment delete <id> --force`); both its addresses return 404.
- `curl -I`: the engine's `.wasm` has `Content-Type: application/wasm` and `Cache-Control: public, max-age=31536000, immutable`; `/` has `public, max-age=0, must-revalidate`.
- In Chromium (the built-in browser), with no console errors: the engine loaded, a generated flat-colour PNG detected 4 colours, the mapped, vector and 3D views rendered, and the 3MF, STEP and SVG exports were produced.
- Lighthouse 13.6.0 (headless Edge 157, mobile, start page): no runtime or console errors. Performance 100, accessibility 98, best practices 100, SEO 82. LCP 1.2 s, TBT 10 ms, CLS 0.
  - Non-blocking findings: no `<main>` landmark, no meta description, and `/robots.txt` returns `index.html` (Pages' fallback) instead of a robots file.
- **Not checked:** Firefox and Safari (neither is installed on the development machine). Closed without them, at the user's direction.

## Deliverables
- **`web/public/_headers`** (done): Vite copies it into `dist/`. Pages applies it and doesn't serve it as a file.
  - `/*.wasm`: `Content-Type: application/wasm`, so `WebAssembly.instantiateStreaming` works.
  - `/assets/*`: `Cache-Control: public, max-age=31536000, immutable`. Vite gives these files hashed names.
  - `index.html` keeps Pages' default caching, so each deployment shows up at once.
  - No cross-origin isolation headers until WASM threads are added.
- **Keep the README and the scripts in step** with any change here.
- **Pages limits to stay within:**
  - 25 MiB per file. The engine's `.wasm` is about 1.4 MB today.
  - 20,000 files. `dist/` has 8 today.
  - 100 `_headers` rules.

## Acceptance
- On a clean checkout, `./setup-cloudflare.ps1` creates the project, and `./release.ps1` passes CI and deploys.
- Deploying from `master` updates production at `flatartmaker.pages.dev`. Deploying from another branch makes a preview at `<branch>.flatartmaker.pages.dev` and leaves production alone.
- `curl -I` on the engine's `.wasm` shows `Content-Type: application/wasm` and the immutable `Cache-Control`.
- The site works in current Chrome, Firefox and Safari: it loads an image, previews, the 3D view and every export.
- A Lighthouse run shows no blocking errors.
