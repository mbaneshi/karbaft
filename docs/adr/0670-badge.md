# 0670: A badge: a small label, number circle or sticker as a leaf block · two-way

**Status.** Proposed 2026-12-23 with the UI primitives program (#670), package 2 of the expressiveness plan `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md`, Part B, decisions E23 to E27 and E32. A kernel change (`crates/core/src`), so it needs the founder's `core-change` label.

**Context.** Rebuilding real pages from data showed that a numbered step, a state label and a "free" mark could not be written: each needs a small thing with its own ground.

**Decision.**

1. **A leaf block of the blocks module (E23).** `badge`, with the variants `default` (a pill), `number` (a circle) and `sticker`. Props: `text` (1 to 40 characters, translatable), `href`, and `fill`: `full`, `half` or `outline` (E24).
2. **`half` (E25).** The label sits on a filled half of two equal halves, so it always reads on one opaque fill.
3. **Colour (E26).** The badge takes `surface`, the key sections and boxes take; with none it uses the inverse surface and its text.
4. **The kernel rule.** A style key belongs to leaves, to containers or to both. `LEAF_STYLE` lists what a leaf may declare (`size`, `surface`), `SHARED_STYLE` what a container may declare too (`surface`). A new key joins a list; the rule does not change.
5. **Its own size.** The badge is a block as wide and as high as its content, wherever it stands, so a container's alignment places it and nothing stretches it. A number badge is at least 2.5em each way.
6. **A blend.** The badge's rules set `background-color` only, so the background image a blend surface paints stays.
7. **In the card (E27).** It sits inside what holds it; it does not overlap an edge.

**The check.** `crates/core/tests/layout.rs`, `node.rs`: the three kinds of key. `crates/server/tests/badge.rs`: the markup, the fills, the link, the scheme, the rules. `cli.rs`: the back-out. `web/dashboard/e2e-site/badge.spec.ts`: three brands, light and dark, 360 and 1280 px, circles, halves, centring, axe.

**Back-out (E32).** `karb pages unbadge [--dry-run]` turns every badge into a `paragraph` of variant `marker` with the same id, words and link, through one `page.change` per page. A `surface` a paragraph does not take is dropped. Run it before going back to an older binary. No migration.

**What is not hidden.** On a blend surface the blend shows across the whole badge, so `half` and `outline` differ from `full` less than on a flat colour. A library piece whose body holds a badge is not walked by the back-out.
