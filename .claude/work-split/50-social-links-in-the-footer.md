# 50: Social media links in the home page footer

**Scope:** sitewide (the home page at `/`) · **Depends on:** 48 · **Spec:** [`SPEC.md`](../../SPEC.md) ("UI shell"); skill [`landing-page-design`](../skills/landing-page-design/SKILL.md)

## Goal
Task 48 gives the home page a footer with a brand column, a **Make** column, a **Support** column (the support email) and a copyright bar. StepStudio has no social media accounts yet, but will soon. Once they exist, link them from that footer. Asked by the user, 2026-12-16.

## Blocked until
The user names the accounts. Record each one under **Accounts** (platform, handle, URL) before building. Don't guess handles or link a placeholder: the skill allows no dead links (B9).

## Accounts
– (none yet)

## Build
- Only the `home` module: the links live in `content.ts` next to `FOOTER`, and `HomeFooter.svelte` renders them, either as icons under the brand column or as a row in the copyright bar (the reference, tileforgestudio.com, lists its Discord under Support). Pick the spot with the user.
- One icon link per account, each with an accessible name ("StepStudio on <platform>"), `rel="noopener noreferrer"` and the full state set from the skill (hover, active, visible focus ring).
- Icons: Lucide dropped its brand icons, so this needs either inline SVGs from each platform's brand kit, or an icon package the user approves (memory: third-party deps need approval). Ask which.
- Decide with the user whether the links also go in `web/index.html` as the site's `sameAs` (structured data), which task 23 (SEO) may own instead.

## Acceptance
- Every listed account is linked from the footer and opens the right profile.
- Keyboard: each link is reachable by Tab, with a visible focus ring.
- At 390px the footer has no horizontal overflow.
- `npm run check`, `npm run lint` and `npm test` pass; the autofixer reports no issues on every changed `.svelte` file.

## Not in this task
- Privacy and terms pages, which the skill also wants in the footer (B10). They'd be a task of their own once the user wants them.
- Share buttons on applet pages.
