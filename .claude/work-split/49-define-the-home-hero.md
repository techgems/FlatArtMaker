# 49: Define the home page hero for every applet

**Scope:** sitewide (the home page at `/`) · **Depends on:** 48 · **Spec:** [`SPEC.md`](../../SPEC.md) ("UI shell", "Applets"); skill [`landing-page-design`](../skills/landing-page-design/SKILL.md)

## Goal
Task 48 turns `/` into StepStudio's page, but its hero still shows Dragonite's flat art model from task 32, so the first screen reads as flat art's. Decide with the user what the umbrella hero should show, then build it. Asked by the user, 2026-12-15.

## Decide with the user first
Nothing is built until the user approves a direction. Write the decision into this file under **Approved direction**. Options to bring, each with its cost:
- **One model per applet:** Dragonite's flat art model beside the Zelda acrylic model, both live or both still.
- **A rotating or switching hero:** one applet's model at a time, changing on a timer or by tab. Check it against the skill's motion rules and reduced motion.
- **One combined scene:** a single render that holds both outputs.
- **Original art:** task 30's "Later step" (replacing Dragonite) may land here, if the user supplies the art.
- **Keep Dragonite:** a valid outcome, recorded with the reason.

Also decide whether the hero's headline and subheadline from task 48 change with the visual.

## Build (after approval)
- Only the `home` module, `web/index.html` (the hero preload) and `web/public/home/`.
- Keep task 32's guarantees: the page loads no engine and no WASM, a still image is the instant first paint and the fallback, and nothing shifts when a live model takes over.
- Pictures are real output from the real pipelines, labelled as renders.

## Not in this task
- The "What can you make?" section and the rest of the page (task 48).
- Applet pages, the sidebar, routing and the registry.
- Any edit to `SPEC.md` or `specs/`.

## Acceptance
- **Approved direction** is filled in and the user has approved it.
- `./ci.ps1` passes. Every new or changed `.svelte` file passes the Svelte autofixer with no issues.
- In the built-in browser: the hero matches the approved direction, with no `.wasm` request on `/`, no layout shift, a still image under reduced motion, and the primary action on the first screen at 390 px.
- Lighthouse, mobile, on a `vite preview` build of `/`, three runs: performance 95 or above, accessibility 100, best practices 100, and JavaScript on the critical path no larger than task 32's 93 kB gzipped.
