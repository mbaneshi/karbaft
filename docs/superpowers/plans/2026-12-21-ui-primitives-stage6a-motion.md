# UI Primitives Stage 6a: Motion as Data, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A block on a public page can carry an entrance (`enter`: `fade`, `rise`, `zoom`) and a hover effect (`hover`: `lift`, `glow`) as named steps, sized by the site's motion scale that already exists (`motion.fast`, `motion.base`, `motion.distance`). An owner picks them in a new «حرکت» fold of the page editor, the assistant can set them through `page.change`, and a piece or pack may carry them. Nothing moves for a visitor whose system asks for reduced motion, nothing moves on a site whose motion choice is «بدون حرکت», no script is added, and no stored page, screen or screenshot changes. Reduced motion becomes a checked rule over every page's whole emitted CSS.

**Architecture:** Two step enums (`Enter`, `Hover`) join the other steps in `crates/core/src/theme/scale.rs`; `Style` gains two optional keys; a third style kind `motion` (`MOTION_STYLE`) is allowed on every page block at any depth and served as its own entry of `x-style`, so the section and block forms of today stay byte for byte and the editor shows motion in its own fold. The server's `style.rs` turns each used step into rules keyed by block id: an entrance is a CSS scroll-driven animation (`animation-timeline: view()`) inside `@media (prefers-reduced-motion:no-preference)` and `@supports (animation-timeline:view())`; a hover is inside `@media (hover:hover)`; the keyframes are emitted once per step; nothing is emitted when the site's `motion.base` step is zero. Movement uses the derived variables `--motion-fast` and `--motion-distance`, which the derivation already zeroes under reduced motion. A test helper reads every `<style>` of a rendered page and refuses any animation or transition that is neither on the motion variables nor gated; it runs over every page of every pack, the proof fixtures and a page using every step. No new dependency, no script.

**Tech Stack:** Rust 2024, schemars 1, serde_json, minijinja; SvelteKit 2 with Svelte 5 runes, vitest, Playwright. No new dependency.

**Spec:** the stage 6 index `2026-12-21-ui-primitives-stage6.md` (part 6a, X1, X4); the map `docs/superpowers/plans/2026-12-20-ui-primitives.md` (row 6: "motion as data (presets in Scale, reduced motion as a check)"; primitive 4, Scale: `"motion": { "fast", "base", "distance" }`); the page-model RFC §5.5 (RTL and page budget as guarantees) and its stage 3 row ("motion presets as composition style ... motion respects reduced motion"); FD-27 (≤ 2 KiB gzipped decorative script per public page; the conformance suite's motion axis); the generative-UI lessons in `.claude-drafts/ui-program/STATE.md` (agent Q). That research gave no lesson on motion; the one that applies is "variant as meaning, never colour": each step is named by what it does, and its size is the site's.
**Status:** part of stage 6, approved by the founder on 2026-12-21 ("a yes, 5 go (we have no limit on kernel anymore)"); the decisions M1 to M14 below are this plan's defaults and wait for his eye. **Issue:** #670 (UI primitives program).
**Code read:** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5d-packs` at `724f8dce` (branch `feat/ui-pieces-packs`, everything up to part 5d-2; `CORE_LINE_BUDGET` 32,128) and the 5e worktree `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5e-proof` (branch `feat/ui-proof`, head `5b00413a`, no kernel line, adds `crates/server/tests/fixtures/proof/{storefront,houshkar}/pack.json`). Reading and `grep` only; nothing compiled.

## The pull request

| Part | Branch | Base | What it does | Behaviour | Kernel |
|---|---|---|---|---|---|
| 6a Motion | `feat/ui-motion` | the last branch of stage 5: `feat/ui-proof` once 5e's draft pull request is open (its head is pushed); until then `feat/ui-pieces-packs`, and say which in the pull request | Two motion keys as Scale steps; the `motion` style kind; their CSS; the reduced-motion check over every page; the editor's fold; the assistant's sentence; `karb pages unmotion`; the motion e2e | New only for a block that carries `enter` or `hover`; nothing changes for any stored page | Yes, about +35 lines: needs the founder's `core-change` label |

One pull request (M1). It is opened as a draft and marked ready in the order of kernel pull requests, or when the founder says so.

## Global Constraints

- Kernel changes need the founder's `core-change` label; never add it. **Never merge, never update a branch from `dev`, never run `gh pr update-branch`;** only the session `release-agent` merges. Issue and pull request comments and edits only through `~/.local/share/karbaft-ops/gh-karbaft` (`pr-comment`, `pr-edit`, `pr-ready`; body files under the scratch directory or `.claude-drafts/`). If the base branch moves, report it; do not rebase a pushed branch.
- **The kernel has no line limit any more** (the founder, 2026-12-21): do not shape the design to save kernel lines. The test `crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget` stays: each commit that changes `crates/core/src` counts before and after (`find crates/core/src -name '*.rs' | xargs cat | wc -l`) and moves `CORE_LINE_BUDGET` by exactly what it added, both counts in the commit message and the pull request.
- **Behaviour does not change for any page stored today.** At every commit, without `UPDATE_GOLDEN` or `UPDATE_FIXTURES`, these pass with their files untouched: `crates/server/tests/fixtures/golden/home.html`, `page.html`, `not_found.html` (`language_public.rs: persian_site_renders_unchanged`); `every_block.html`, `packs.txt`, `pack_fields.txt`, `packs_v2.txt` (`page_snapshots.rs`); `looks.txt`, `type_pairs.txt`, `choices.txt` (`scale_snapshots.rs`); `bound_blocks.txt`, `form_outcomes.txt` (`binding_snapshots.rs`); `catalogue.json`, `block_errors.txt`, `layout_catalogue.json`, `layout_block_errors.txt` (`catalogue_snapshots.rs`); `proof.txt` (5e's `proof_site.rs`, if on the base); `crates/core/tests/fixtures/derived_css.txt`, `page_ops.json`; `web/dashboard/src/lib/messages/field-codes.json`; `web/dashboard/e2e/fixtures/preview.json`, `settings.json`; every screenshot under `web/dashboard/e2e-site/__screenshots__/` and `web/dashboard/e2e/__screenshots__/`. A diff in any of them is a bug to fix.
- **One named refresh, with its diff read and pasted into the pull request:** `crates/core/tests/fixtures/schemas.json` (Task 1: the page half's `x-style` gains the entry `motion` with `enter` and `hover`; the `page.change` input's `style` union gains the same two keys; the theme half must not change). Nothing else.
- **Stored data stays valid.** No row is rewritten. `enter` and `hover` appear only when an owner, a pack, the API or the assistant writes them through `page.change`, a whole-page save or a pack page added to a site that lacks it.
- **Rung 1 only.** A motion key names a step; its size is the site's (`motion.*`); no raw duration, distance, easing or CSS in data. The assistant writes steps only (M11).
- **No script.** FD-27's budget is untouched: 6a adds no `<script>` to any page (`public.rs: public_chrome_icon_switch_and_script_budget` unchanged; `motion.rs: motion_adds_no_script`).
- **Logical properties only** in every emitted rule (`node_style.rs: node_css_uses_logical_properties_only`, extended).
- **The Dockerfile rule** (`deploy/Dockerfile`; CI does not build the image): any file read outside `crates/`, `themes/` or `packs/` by `include_str!`, `include_bytes!` or `build.rs` needs its `COPY`. 6a reads no new file at build time; Task 9 greps and says so.
- Local runs: named test binaries; `export CARGO_BUILD_JOBS=3`; `export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target` (the builder's alone while it builds); `df -h /` before a cold build (not under 60 GB free: then take the dashboard-only steps and say so); `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` before any `karb-server` test in a new worktree. Docker e2e only under the standing lock, as one shell command: `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; <command>; rmdir ~/.local/share/karbaft-ops/e2e.lock`.
- zsh is the shell: quote globs (`'packs/*/pack.json'`), use absolute paths. Plain English in comments and documents, no em dashes. Dashboard wording in `web/dashboard/src/lib/messages/ui.ts` with its English counterpart in `messages/en/ui.ts`. `pnpm`, never `npm`. Test passwords are made at run time (CodeQL).
- Every e2e test of the page editor presses «فرم» first (the editor opens on the conversation since #654, conversation-first page editing).

## Review Focus

1. **Reduced motion and the site's choice win, always** (Tasks 2 and 3): an entrance and a lift sit inside `prefers-reduced-motion:no-preference`; every duration is a derived motion variable; `motion.base` zero emits nothing; the checker runs over every page we ship.
2. **Nothing is ever hidden waiting for motion** (Task 2): the entrance's start state (opacity 0) exists only inside the `@supports (animation-timeline:view())` block, so a browser without scroll-driven animations, or with motion off, shows the block still; there is no script whose failure could leave content invisible.
3. **Today's forms and pages stay byte for byte** (Task 1): the `section` and `block` style forms are unchanged (`layout.rs: the_section_and_block_style_forms_are_unchanged`, `node.rs: style_keys_by_node_kind`); motion has its own `x-style.motion` entry.
4. **The selectors are safe**: every motion rule's selector is a block id that passed `id_ok` (`[a-z0-9-]`) and a step from the enum; nothing from data reaches the CSS but those.

## Decisions this part takes (defaults, for the founder's eye)

The first option is the default. Each was taken on the code as it stands on `feat/ui-pieces-packs`.

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| M1 | One pull request or two | **(a)** One | (b) Kernel keys in one, CSS and editor in a second | The kernel part is about 35 lines and means nothing without the CSS; one review, one label |
| M2 | The vocabulary | **(a)** Two keys: `enter` with `fade` «پیدا شدن», `rise` «بالا آمدن», `zoom` «بزرگ شدن»; `hover` with `lift` «برخاستن», `glow` «درخشش» | (b) Add `slide` (from the inline start), `stagger` (children one after another), `exit`. (c) A single `motion` key with combined presets | Each step is one meaning a person can name; the sizes come from the site's scale, so two sites still move differently. `slide` needs a keyframe pair per writing direction, `stagger` needs `nth-child` delays that a scroll-driven animation reads differently; both are additive later (M13) |
| M3 | What starts an entrance | **(a)** CSS scroll-driven animation (`animation-timeline: view()`, `animation-range: entry 0% entry 100%`), only inside `@supports (animation-timeline:view())`: no script; a browser without support shows the block still | (b) A small IntersectionObserver script that adds a class (about 300 bytes, inside the 2 KiB budget). (c) A time-based animation at page load | (b) must hide content until the script runs (or flash it), and a script failure leaves content hidden; (c) plays for blocks below the fold that nobody sees. (a) keeps the page script-free and safe; the cost is that Firefox (at the time of writing) shows no entrance, and that the entrance's length follows scrolling, not `motion.base` |
| M4 | Which nodes take motion | **(a)** Every page block at any depth (template blocks, layout primitives, module blocks, pieces' body nodes); not sections (index X4), not the root, not header and footer blocks | (b) Containers only | A heading or an image is what one usually wants to bring in; `style_allowed` already decides by "is a page block" |
| M5 | Where motion sits in the schema | **(a)** A third style kind `motion` (`MOTION_STYLE: ["enter", "hover"]`), served as `x-style.motion`; `style_allowed` admits it on every page block; the editor shows it as its own fold «حرکت» under «ظاهر بلوک» | (b) Append `enter` and `hover` to `BLOCK_STYLE` | (b) changes today's block form (`layout.rs: the_section_and_block_style_forms_are_unchanged` pins it) and every container's form; (a) leaves both byte for byte and keeps motion apart from layout in the editor |
| M6 | The site's motion choice | **(a)** When the site's resolved `motion.base` is zero (the choice «بدون حرکت», or the site's own value 0), no motion rule is emitted at all | (b) Emit the rules and rely on the zeroed variables | An entrance's opacity change does not read the variables, so (b) would still fade blocks on a site that chose no motion |
| M7 | How the steps move | **(a)** Entrances use the individual properties `translate` and `scale` (rise: `translate: 0 calc(4 * var(--motion-distance))`; zoom: `scale: .94`), so a hover's `transform` and the base `.card:hover` lift compose with them; lift moves by `var(--motion-distance)` over `var(--motion-fast)` | (b) Both on `transform` | With one property the end state of an entrance (fill `both`) would fight the hover's transform |
| M8 | Hover and devices | **(a)** Inside `@media (hover:hover)`; `lift` also inside `prefers-reduced-motion:no-preference`; `glow` (a 2px ring in `--color-accent-edge`) has no transition, so it is not motion and stays under reduced motion | (b) No media query | Touch screens fire `:hover` on tap and keep it; a ring that appears is feedback, not movement |
| M9 | How reduced motion is checked | **(a)** Twice: a Rust checker over the whole emitted CSS of every page (`crates/server/tests/common/motion.rs: motion_breaches`): every `animation` and `transition` either uses only the derived motion variables (or zero) for its durations, or sits inside `prefers-reduced-motion:no-preference`; run on every frozen and live pack page, the proof fixtures and a page using every step. And a browser check: under reduced motion `document.getAnimations()` is empty on every brand's home and the motion page | (b) The browser check only. (c) The Rust check only | The Rust check is the guarantee over all pages and runs in `cargo test`; the browser check proves the rule means what it says in a real engine |
| M10 | Screenshots for motion | **(a)** No new baseline: behaviour assertions in `motion.spec.ts` (computed animation names, final opacity, hover transform, no horizontal scroll, axe, no foreign request); for the founder, a short video per brand at 360 px recorded locally with Playwright's `recordVideo`, saved under `.claude-drafts/ui-program/motion/` (not committed) | (b) Screenshots at reduced motion | A still of a motion page under reduced motion equals the same page without motion: it proves nothing and adds baselines |
| M11 | The assistant | **(a)** It may set `enter` and `hover` through `page.change` `style` (steps only, rung 1), and one sentence tells it so and says to add motion only when the owner asks | (b) The assistant never sets motion | Human and AI get the same powers (the map's rule); motion is a step like spacing |
| M12 | The back-out | **(a)** `karb pages unmotion [--dry-run]`: one `page.change` per page that clears `enter` and `hover` on every block (`style` op with `null`s), as `untwin` does for twins | (b) No tool; the ADR explains | `Style` has `deny_unknown_fields` and `node::lenient_style` drops a style it cannot read, so an older binary would lose a block's whole style (spacing, hiding) when it holds a motion key |
| M13 | What waits | **(a)** `slide`, `stagger`, `exit`, section entrances, a per-site entrance length, motion in packs and twins | (b) Some now | Additive later, each its own small change; no stored data needs a migration for them |
| M14 | Packs, pieces and twins | **(a)** Unchanged in 6a: no pack, twin or shipped piece gets motion | (b) Give each pack a motion | The founder's "no existing page changes until its owner opts in"; a pack with motion would change every new site's pages. A later pack version can carry it |

## The steps and the CSS each emits

`SEL` is `section>.block[id="<id>"]` for a block directly in a section (`StyleUse::Block`) and `.l>.block[id="<id>"]` for a nested one (`StyleUse::Nested`), the selectors 3b and 5b already use. Each keyframe is emitted once per page; each rule once per block. Nothing is emitted when `motion_on(scales)` is false (M6).

| Key: step | Rules |
|---|---|
| `enter: fade` | `@keyframes karb-enter-fade{from{opacity:0}}` and `@media (prefers-reduced-motion:no-preference){@supports (animation-timeline:view()){SEL{animation:karb-enter-fade linear both;animation-timeline:view();animation-range:entry 0% entry 100%}}}` |
| `enter: rise` | `@keyframes karb-enter-rise{from{opacity:0;translate:0 calc(4 * var(--motion-distance))}}` and the same gated rule with `karb-enter-rise` |
| `enter: zoom` | `@keyframes karb-enter-zoom{from{opacity:0;scale:.94}}` and the same gated rule with `karb-enter-zoom` |
| `hover: lift` | `@media (hover:hover) and (prefers-reduced-motion:no-preference){SEL{transition:transform var(--motion-fast) ease-out}SEL:hover{transform:translateY(calc(-1 * var(--motion-distance)))}}` |
| `hover: glow` | `@media (hover:hover){SEL:hover{box-shadow:0 0 0 2px var(--color-accent-edge)}}` |

The order in `node_css`'s output: today's rules unchanged and first, then the keyframes (by name), then the entrance rules, then the hover rules (each set sorted, as the other sets are). A page that uses no motion key gets exactly today's string, so every golden holds.

Right-to-left: `translate: 0 <y>`, `scale`, `translateY` and `box-shadow` with no offset are direction-free; no physical side is named. Distances: rise travels `4 × motion.distance` (8px at «ملایم», 24px at «پرجنب‌وجوش»); lift `1 × motion.distance` (2px, 6px), the same as today's `.card:hover`.

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| Golden files and snapshots unchanged | `language_public.rs: persian_site_renders_unchanged`; `page_snapshots.rs` (all); `scale_snapshots.rs`, `binding_snapshots.rs`, `catalogue_snapshots.rs`, `layout_render.rs`, `node_style.rs`, `compositions.rs`, `twins.rs` (all); 5e's `proof_site.rs` (if on the base) | every task |
| Today's style forms unchanged | `crates/core/tests/layout.rs: the_section_and_block_style_forms_are_unchanged`; `crates/core/tests/node.rs: style_keys_by_node_kind` (both unchanged) | 1 |
| The vocabulary and where it is allowed | `crates/core/tests/node.rs: motion_keys_are_allowed_on_every_page_block_only`, `the_motion_form_lists_its_steps`; `crates/core/tests/page_change.rs: a_motion_step_is_set_and_cleared_by_a_style_op`, `a_raw_motion_value_is_refused`; `crates/core/tests/layout.rs: a_container_may_not_declare_a_motion_key_as_its_own` | 1 |
| The CSS of each step | `crates/server/tests/node_style.rs: a_motion_step_emits_its_rules_once`, `motion_rules_select_the_block_at_any_depth`, `node_css_uses_logical_properties_only` (extended) | 2 |
| The site's motion choice wins | `node_style.rs: a_site_without_motion_emits_no_motion_rules` | 2 |
| Nothing hidden without support | `node_style.rs: an_entrance_hides_nothing_outside_its_supports_block` | 2 |
| Reduced motion over every page | `crates/server/tests/motion.rs: every_motion_step_passes_the_reduced_motion_check`, `the_checker_catches_an_ungated_animation`, `the_default_theme_passes_the_reduced_motion_check`; `page_snapshots.rs: every_pack_page_s_motion_stops_under_reduced_motion` (frozen, live and proof packs); `web/dashboard/e2e-site/motion.spec.ts: under reduced motion no animation runs` | 3, 7 |
| No script | `crates/server/tests/public.rs: public_chrome_icon_switch_and_script_budget` (unchanged); `motion.rs: motion_adds_no_script` | 4 |
| The assistant | `crates/core/tests/agent_turn.rs: the_style_schema_the_assistant_sees_lists_every_step` (extended with `enter`, `hover`), `the_assistant_and_the_editor_offer_the_same_ops` (twelve kinds, unchanged) | 5 |
| The editor | `web/dashboard/src/lib/widgets/Blocks.test.ts`: `a block's motion fold writes enter and hover`, `the motion fold is closed when the block has no motion`; `web/dashboard/e2e/content.spec.ts: page editor: choosing an entrance sends one style operation` | 6 |
| In a browser | `web/dashboard/e2e-site/motion.spec.ts`: `under reduced motion no animation runs`, `with motion an entrance plays on scroll and ends visible`, `hover lifts by the site's distance`, `the motion page in RTL at 360 and 1280` | 7 |
| The back-out | `crates/server/tests/cli.rs`: `unmotion_clears_every_motion_key`, `unmotion_dry_run_writes_nothing` | 8 |
| Kernel size and SDK | `crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget`; `crates/core/tests/sdk_boundary.rs: modules_use_only_the_sdk` | every task |

## File Structure

| File | Responsibility | Task |
|---|---|---|
| `crates/core/src/theme/scale.rs` (modify) | `Enter { Fade, Rise, Zoom }`, `Hover { Lift, Glow }` through `steps!`, with `x-labels` | 1 |
| `crates/core/src/site/node.rs` (modify) | `Style.enter`, `Style.hover`; `MOTION_STYLE`; `STYLE_KEYS` 16 to 18; `STYLE_LABELS` 16 to 18; `style_allowed`; `style_schema` gains `motion` with an `x-hint` per key | 1 |
| `crates/core/src/site/blocks.rs` (modify) | A container may not declare a motion key as its own; a block type may not be named `section`, `block` or `motion` (the style kinds' keys), if not refused already | 1 |
| `crates/core/src/agent/turn.rs` (modify) | One sentence in `INSTRUCTIONS` | 5 |
| `crates/server/src/style.rs` (modify) | `block_steps`; `motion_on`; the motion arms of `node_css`; the exact strings of the table above | 2 |
| `crates/server/src/public.rs` (modify) | `render_page_in` and `render_node` take a block's keys from `style::block_steps` | 2 |
| `crates/server/src/pages_cli.rs`, `main.rs` (modify) | `karb pages unmotion [--dry-run]` | 8 |
| `crates/server/tests/common/motion.rs` (create) | `all_styles(html)`, `motion_breaches(css)` | 3 |
| `crates/server/tests/motion.rs` (create) | The fixture page with every step; the checker's own tests; `motion_adds_no_script` | 3, 4 |
| `crates/server/tests/node_style.rs`, `page_snapshots.rs`, `cli.rs` (modify) | Tests | 2, 3, 8 |
| `crates/core/tests/node.rs`, `page_change.rs`, `layout.rs`, `agent_turn.rs`, `theme_scale.rs` (`the_page_and_theme_schemas_are_unchanged` refresh), `fixtures/schemas.json` (modify) | Tests and the one named refresh | 1, 5 |
| `web/dashboard/src/lib/widgets/BlockCard.svelte` (modify) | The motion fold (a second `StyleFields` over `x-style.motion`) | 6 |
| `web/dashboard/src/lib/messages/ui.ts`, `messages/en/ui.ts` (modify) | `blockMotion`: «حرکت» / "Motion" | 6 |
| `web/dashboard/src/lib/widgets/Blocks.test.ts`, `web/dashboard/e2e/content.spec.ts` (modify) | Tests | 6 |
| `web/dashboard/e2e-site/motion.spec.ts` (create) | The browser checks | 7 |
| `crates/core/tests/architecture.rs`, `KERNEL.md`, `docs/adr/<next>-motion.md` (create), `docs/adr/README.md` | Records | 9 |

## Interfaces (fixed against `feat/ui-pieces-packs`)

```rust
// crates/core/src/theme/scale.rs, beside the other steps (no `///` on the variants)
steps!(
    #[schemars(extend("x-labels" = ["پیدا شدن", "بالا آمدن", "بزرگ شدن"]))]
    Enter { Fade = "fade", Rise = "rise", Zoom = "zoom" }
);
steps!(
    #[schemars(extend("x-labels" = ["برخاستن", "درخشش"]))]
    Hover { Lift = "lift", Glow = "glow" }
);

// crates/core/src/site/node.rs
pub struct Style {
    // ... the sixteen keys of today, unchanged and in the same order ...
    /// A page block: how it comes into view (UI primitives stage 6a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enter: Option<Enter>,
    /// A page block: what it does under a pointer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hover: Option<Hover>,
}
/// The motion keys a page block takes, in form order (stage 6a).
pub const MOTION_STYLE: [&str; 2] = ["enter", "hover"];
pub const STYLE_KEYS: [&str; 18] = [/* today's sixteen, then */ "enter", "hover"];
// STYLE_LABELS gains ("enter", "ورود به دید"), ("hover", "زیر نشانگر").
// style_allowed: page_accepts(SECTION, t) && (BLOCK_STYLE.contains(&key)
//     || MOTION_STYLE.contains(&key) || own())
// style_schema(): {"section": .., "block": .., "motion": kind(&MOTION_STYLE) with an x-hint
//     on each key, then one entry per container type as today}. The motion hint:
//     «فقط وقتی دیده می‌شود که پویانمایی سایت روشن باشد و بازدیدکننده حرکت کمتر نخواسته باشد.»
```

```rust
// crates/server/src/style.rs
/// A page block's own keys with the step each names, in form order:
/// `space_after`, `hide_below`, `hide_from` (3b), then `enter`, `hover` (6a).
pub fn block_steps(st: &Style) -> Vec<(&'static str, &'static str)>;
/// Whether the site moves at all: its resolved `motion.base` is not zero
/// ("0ms", "0s" or "0").
pub fn motion_on(scales: &Scales) -> bool;
// node_css: the Block and Nested arms send `enter` and `hover` to the motion sets
// (keyframes, entrances, hovers) instead of `rule`; those sets are appended last and
// only when motion_on(scales). Every other output byte is unchanged.
```

```rust
// crates/server/tests/common/motion.rs
/// The text of every `<style>` element of a page, in order.
pub fn all_styles(html: &str) -> String;
/// One line per breach, "<at-rules> <selector> { <declaration> }": a declaration of
/// `animation`, `animation-name`, `animation-duration`, `transition` or
/// `transition-duration` (not `none`) that is outside `@media` with
/// `prefers-reduced-motion:no-preference` (with or without the space) and whose
/// durations are not all zero or `var(--motion-…)` (alone or inside `calc`). An
/// `animation` with no duration at all outside the gate is a breach (it would
/// apply its first keyframe and stay there).
pub fn motion_breaches(css: &str) -> Vec<String>;
```

```ts
// web/dashboard/src/lib/types.ts needs no change: 'x-style' already has an index
// signature ({ section; block; [type: string]: ObjectSchema }), so `motion` fits.
```

---

## Part 6a (branch `feat/ui-motion`)

### Task 0: Build the base, confirm it is green, record the numbers

No code changes.

- [x] **Step 1: The worktree.** `git fetch origin`; pick the base: `origin/feat/ui-proof` if 5e's draft pull request is open (`gh pr list --head feat/ui-proof`), else `origin/feat/ui-pieces-packs`. Create `/Users/bm/svelte-rust-stack/.worktrees/ui-stage6a-motion` on a new branch `feat/ui-motion` from it (no tracking); copy `.sid-identity` and `.envrc`, `direnv allow .`, append `ui-stage6a-motion<TAB>feat/ui-motion` to `~/.local/share/karbaft-ops/lanes.tsv`. Commit this plan as `docs/superpowers/plans/<the day it is committed>-ui-primitives-stage6a-motion.md` and the index as `docs/superpowers/plans/<same day>-ui-primitives-stage6.md`, as the first commit.
- [x] **Step 2: Confirm the base.** `df -h /` first. `cargo test -p karb-core --test architecture --test node --test layout --test page_change --test agent_turn --test theme_scale --test definition --test composition && cargo test -p karb-server --test node_style --test layout_render --test page_snapshots --test scale_snapshots --test binding_snapshots --test catalogue_snapshots --test language_public --test public --test cli --test twins`, plus `--test proof_site` if the base is 5e. Expected: all pass without `UPDATE_GOLDEN`. A failure is the base's: stop and report.
- [x] **Step 3: Read and note differences** from this plan's names, for the pull request: `node.rs` (`Style`, `STYLE_KEYS`, `STYLE_LABELS`, `BLOCK_STYLE`, `style_allowed`, `style_schema`), `scale.rs` (`steps!`, `MotionValues`, `Scales::of`), `blocks.rs` (the own-key check near "style key {k} is unknown"; whether a block type named `section` or `block` is refused already), `change.rs` (`known_keys`, `ops_schema`), `style.rs` (`node_css`, `StyleUse`), `public.rs` (the two places that list `space_after`, `hide_below`, `hide_from`), `pages_cli.rs: untwin` (the shape `unmotion` copies), `turn.rs: INSTRUCTIONS` (the sentence "a block takes space_after, hide_below and hide_from").
- [x] **Step 4: Record B (kernel lines) and L (the limit).** This plan read L = 32,128 on `feat/ui-pieces-packs` and on 5e's head.

### Task 1: The vocabulary: two motion keys as Scale steps

**Files:** Modify `crates/core/src/theme/scale.rs`, `crates/core/src/site/node.rs`, `crates/core/src/site/blocks.rs`; tests in `crates/core/tests/node.rs`, `page_change.rs`, `layout.rs`; the named refresh of `crates/core/tests/fixtures/schemas.json`.

- [x] **Step 1: Write the failing tests:**

```rust
// crates/core/tests/node.rs
#[test] fn motion_keys_are_allowed_on_every_page_block_only() {
    // karb_module_blocks::install(); for every type in builtin_blocks() with slot Page,
    // every module page block and every container: style_allowed(t, "enter") and
    // style_allowed(t, "hover"). Not: SECTION, PAGE, "header", "footer", "slot".
    // A section's style {"enter": "fade"} -> Page::check gives ("/doc/sections/0/style", ...)
    // with code style.not_allowed (find the exact pointer the 3b tests use for a section key).
}
#[test] fn the_motion_form_lists_its_steps() {
    // style_schema()["motion"]: x-order ["enter", "hover"]; additionalProperties false;
    // enter enum ["fade", "rise", "zoom", null] with x-labels ending «پیش‌فرض»; hover enum
    // ["lift", "glow", null]; each key has an x-label and an x-hint; the whole schema passes
    // definition::check_schema with no error.
}
// crates/core/tests/page_change.rs
#[test] fn a_motion_step_is_set_and_cleared_by_a_style_op() {
    // as the existing space_after case near line 585: style("t1", {"enter": "rise"}) stores
    // {"enter": "rise"}; {"hover": "lift"} adds beside it; {"enter": null, "hover": null}
    // stores the page byte for byte as before (compare serde_json::to_vec of the page).
}
#[test] fn a_raw_motion_value_is_refused() {
    // {"enter": "300ms"}, {"enter": "slide"}, {"hover": {"base": "lift"}} -> style.value at
    // /ops/0/style (the code the existing tests give a bad step; check which); a style op
    // {"enter": "fade"} on a section -> style.not_allowed.
}
// crates/core/tests/layout.rs
#[test] fn a_container_may_not_declare_a_motion_key_as_its_own() {
    // blocks::install of a test catalogue whose container declares style ["enter"] fails
    // with "style key enter is unknown, a section's own or named twice" (the existing
    // message in blocks.rs; no test asserts it today: `grep -rn "named twice" crates/core/tests`
    // found none, so build the bad catalogue the way crates/core/tests/catalogue.rs builds
    // its refused ones).
}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-core --test node --test page_change --test layout`.
- [x] **Step 3: Implement** as in Interfaces: the two `steps!` enums; `Style.enter`, `Style.hover` at the end of the struct; `MOTION_STYLE`; `STYLE_KEYS` and `STYLE_LABELS` (the array lengths in their types); `style_allowed`; `style_schema` (`"motion": kind(&MOTION_STYLE)`, then set `x-hint` on both keys); in `blocks.rs` the own-key check adds `|| super::node::MOTION_STYLE.contains(k)` to `again`, and if no check yet refuses a block type equal to `section`, `block` or `motion`, add one in `check_base_block` (`base block {t}: the name is a style kind`).
- [x] **Step 4: The named refresh, and nothing else.** `UPDATE_GOLDEN=1 cargo test -p karb-core --test theme_scale the_page_and_theme_schemas_are_unchanged`, then `git diff crates/core/tests/fixtures/schemas.json`: expected only (1) the page schema's `x-style` gains `"motion"`, (2) the `page.change` input's style union gains `enter` and `hover` at the end of its `x-order`; the theme half untouched. Paste the diff into the pull request. Then without `UPDATE_GOLDEN`: `cargo test -p karb-core --test theme_scale --test node --test layout --test page_change --test definition --test composition --test architecture` (after Step 5's limit). Expected: pass; `the_section_and_block_style_forms_are_unchanged` and `style_keys_by_node_kind` pass untouched.
- [x] **Step 5: Limit and commit.** Count, move `CORE_LINE_BUDGET` by exactly the lines added. `feat(site): entrance and hover as named motion steps on every page block (#670)` with B and the new count in the message.

Kernel lines (estimate): about +30 (scale.rs +8, node.rs +18, blocks.rs +4).

### Task 2: The CSS: each step's rules, gated, keyed by block id

**Files:** Modify `crates/server/src/style.rs` (`block_steps`, `motion_on`, the motion arms), `crates/server/src/public.rs` (`render_page_in` and `render_node` use `block_steps`); tests in `crates/server/tests/node_style.rs`.

- [x] **Step 1: Write the failing tests** in `node_style.rs` (its `setup`, `doc`, `theme` and `page_style` helpers):

```rust
#[tokio::test] async fn a_motion_step_emits_its_rules_once() {
    // doc with b1 {"enter": "rise", "hover": "lift"} and b3 {"enter": "rise"}: page_style
    // holds "@keyframes karb-enter-rise{" exactly once, the gated entrance rule for
    // section>.block[id="b1"] and for [id="b3"], the lift rule for b1 only, each string
    // exactly as in the plan's table; no "karb-enter-fade"; the page's other rules are the
    // same bytes as the same doc without the motion keys (strip the motion tail and compare).
}
#[tokio::test] async fn motion_rules_select_the_block_at_any_depth() {
    // a stack holding a text with {"enter": "fade", "hover": "glow"}: the rules use
    // .l>.block[id="<text id>"]; the html holds that id on the text's element.
}
#[tokio::test] async fn a_site_without_motion_emits_no_motion_rules() {
    // theme motion "none": the same doc's page_style holds no "karb-enter", no ":hover",
    // no "transition"; then motion "subtle" with the site's own scales {"motion": {"base": 0}}
    // (the shape theme_scale.rs's own-value tests use): no motion rule either.
}
#[tokio::test] async fn an_entrance_hides_nothing_outside_its_supports_block() {
    // every "opacity:0" in page_style sits inside an @keyframes block, and every use of a
    // karb-enter-* name sits inside "@supports (animation-timeline:view())" inside
    // "@media (prefers-reduced-motion:no-preference)".
}
```

Extend `node_css_uses_logical_properties_only`: push `StyleUse::Block` and `StyleUse::Nested` for every `enter` and `hover` step (ids `b1`, `n1`); the same banned list must hold.

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-server --test node_style`.
- [x] **Step 3: Implement.** `block_steps` returns the five keys in form order; replace the two hard-coded triples in `public.rs` (`render_page_in`'s block loop and `render_node`'s `nested` branch) with it, so a top-level block pushes `StyleUse::Block` and a nested one `StyleUse::Nested` for all five. In `node_css`, before calling `rule`, send `enter` and `hover` to `motion_rules(sel, key, step) -> Option<(Option<&'static str>, String)>` (the keyframe, if any, and the rule; `None` for an unknown step), collected into three `BTreeSet`s; after today's `out` is built, `if motion_on(scales)` append keyframes, entrances, hovers. `id_ok` still guards the id.
- [x] **Step 4: Run them and the guards.** `cargo test -p karb-server --test node_style --test layout_render --test page_snapshots --test scale_snapshots --test binding_snapshots --test language_public --test compositions --test twins` (and `--test proof_site` on 5e). Expected: pass, no golden touched.
- [x] **Step 5: Commit.** `feat(site): motion steps become CSS keyed by block id, gated by reduced motion and the site's choice (#670)`. Kernel lines: 0.

### Task 3: Reduced motion as a check over every page's CSS

**Files:** Create `crates/server/tests/common/motion.rs`, `crates/server/tests/motion.rs`; modify `crates/server/tests/page_snapshots.rs` (one test, `#[path = "common/motion.rs"] mod motion_check;` as it includes `common/content.rs`).

The fixture page (in `motion.rs`, one `doc` value, also used by Tasks 4 and 7's data): five sections; a `hero` with `enter: rise`; a `cards` block with `hover: lift`; a `box` holding a `heading` (`enter: fade`) and an `image` (`enter: zoom`) with the box `hover: glow`; a `stack` holding three `text` blocks, each `enter: rise`; a `text` with no motion between them so the page is long enough to scroll at 360 px.

- [x] **Step 1: Write the failing tests:**

```rust
// crates/server/tests/motion.rs
#[test] fn the_checker_catches_an_ungated_animation() {
    // motion_breaches of each of these is non-empty: ".a{animation:x 1s}", ".a{transition:opacity
    // .3s}", ".a{animation:x linear both}", "@media (min-width:1px){.a{transition:all 200ms}}";
    // and empty for: ".a{transition:transform var(--motion-fast) ease-out}",
    // ".a{animation:x calc(var(--motion-base) * 40) linear infinite}", ".a{animation:none}",
    // ".a{transition:none}", "@media (prefers-reduced-motion:no-preference){.a{animation:x 1s}}",
    // "@media (prefers-reduced-motion: no-preference){.a{animation:x 1s}}", "@keyframes x{from{opacity:0}}".
}
#[tokio::test] async fn the_default_theme_passes_the_reduced_motion_check() {
    // a site with today's default theme and one text block: motion_breaches(all_styles(html))
    // is empty (base.html's site-edge animation and the .btn, .card, .faq and menu transitions
    // all run on var(--motion-*), which the derived CSS zeroes under reduced motion).
}
#[tokio::test] async fn every_motion_step_passes_the_reduced_motion_check() {
    // the fixture page under the three motion choices and the ten looks: no breach; and under
    // "subtle" the page holds each of the five steps' rules (so the check saw them).
}
// crates/server/tests/page_snapshots.rs
#[tokio::test] async fn every_pack_page_s_motion_stops_under_reduced_motion() {
    // for every dir of pack_dirs(), live_pack_dirs() and, when it exists,
    // tests/fixtures/proof (dirs_under): render_pack, then for every page with status 200:
    // motion_breaches(all_styles(&body)) is empty; the failure names pack, slug and breach.
}
```

- [x] **Step 2: Run and see them fail** (the helper does not exist yet). `cargo test -p karb-server --test motion --test page_snapshots every_pack_page_s_motion`.
- [x] **Step 3: Implement `common/motion.rs`.** A small scanner, no CSS dependency: walk the text keeping a stack of block preludes (`@media ...`, `@supports ...`, `@keyframes ...`, selectors), skip `@keyframes` bodies, split declarations on `;` inside a rule body, match the five property names, read time tokens (`[0-9.]+m?s`), and judge as the doc comment says. Strings and comments do not occur in our CSS; the scanner says so in a comment and fails loudly (a breach line `unreadable`) on an unbalanced brace.
- [x] **Step 4: Run.** `cargo test -p karb-server --test motion --test page_snapshots`. Expected: pass. If a breach is found in today's CSS (`base.html`, a look, a pack's theme), stop: it is a finding about the live site, write it in the pull request and ask before changing `base.html` (a template change moves goldens).
- [x] **Step 5: Commit.** `test(site): reduced motion is checked over every page's whole CSS (#670)`. Kernel lines: 0.

### Task 4: No script, and no page changes

**Files:** Modify `crates/server/tests/motion.rs`.

- [x] **Step 1: Write the test:**

```rust
#[tokio::test] async fn motion_adds_no_script() {
    // the fixture page and the same page with every enter and hover removed: the count of
    // "<script" and the summed bytes of decorative script (the measure of
    // public.rs: public_chrome_icon_switch_and_script_budget) are equal, and under 2048.
}
```

- [x] **Step 2: Run** `cargo test -p karb-server --test motion --test public`. Expected: pass.
- [x] **Step 3: The guards once more.** The whole list of the "Behaviour does not change" constraint: `cargo test -p karb-server --test language_public --test page_snapshots --test scale_snapshots --test binding_snapshots --test catalogue_snapshots --test layout_render --test node_style --test compositions --test twins` (`--test proof_site` on 5e); `cargo test -p karb-core --test theme_scale --test layout --test node`. `git status`: only the files of Tasks 1 to 4 changed, and among fixtures only `schemas.json`.
- [x] **Step 4: Commit.** `test(site): motion adds no script (#670)`.

### Task 5: The assistant

**Files:** Modify `crates/core/src/agent/turn.rs` (`INSTRUCTIONS`), `crates/core/tests/agent_turn.rs`.

- [x] **Step 1: Extend the test** `the_style_schema_the_assistant_sees_lists_every_step`: `enter` and `hover` are keys of the style op's `style` with the enums `["fade", "rise", "zoom"]` and `["lift", "glow"]` (nulls filtered, as `gap` is); and the first message contains "enter (fade, rise, zoom) and hover (lift, glow)".
- [x] **Step 2: Run and see it fail.** `cargo test -p karb-core --test agent_turn the_style_schema`.
- [x] **Step 3: Implement.** After "a block takes space_after, hide_below and hide_from; the site decides how large each step is." add: "Any block may also take enter (fade, rise, zoom) and hover (lift, glow), named motion steps the site sizes; add motion only when the owner asks for it, and say that visitors who turned motion off will not see it."
- [x] **Step 4: Run** `cargo test -p karb-core --test agent_turn --test architecture`. Expected: pass; `the_assistant_and_the_editor_offer_the_same_ops` unchanged (twelve kinds).
- [x] **Step 5: Limit and commit.** `feat(agent): the assistant may name motion steps (#670)`. Kernel lines: about +2.

### Task 6: The editor's motion fold

**Files:** Modify `web/dashboard/src/lib/widgets/BlockCard.svelte` (below the block's `StyleFields`, a second `StyleFields` with `idPrefix="{prefix}-motion-"`, `label={UI.blockMotion}`, `schema={cx.field['x-style']?.motion}`, the same `read` and `write`; shown only when that schema exists, so an older server shows nothing), `web/dashboard/src/lib/messages/ui.ts` (`blockMotion: 'حرکت'`), `messages/en/ui.ts` (`blockMotion: 'Motion'`), `web/dashboard/src/lib/widgets/Blocks.test.ts`, `web/dashboard/e2e/content.spec.ts`.

- [x] **Step 1: Write the failing tests.** In `Blocks.test.ts` (its schema fixture near line 214 gains `motion: { type: 'object', 'x-order': ['enter', 'hover'], properties: { enter: choice('ورود به دید', ['fade', 'rise', 'zoom']), hover: choice('زیر نشانگر', ['lift', 'glow']) } }`): `a block's motion fold writes enter and hover` (choose «بالا آمدن», the block's style is `{ enter: 'rise' }`; clear it, `style` is gone), `the motion fold is closed when the block has no motion` (the `details` has no `open`; with `{ hover: 'lift' }` stored it is open). In `content.spec.ts`: `page editor: choosing an entrance sends one style operation` (press «فرم», open the first block's «حرکت», choose «پیدا شدن», save; the request body to `page.change` holds exactly one op `{ op: 'style', id, style: { enter: 'fade' } }`).
- [x] **Step 2: Run and see them fail.** `pnpm -C web/dashboard test -- Blocks`.
- [x] **Step 3: Implement.**
- [x] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles`; then the dashboard e2e under the lock **without** `--update-snapshots`: every baseline passes (the fold is closed by default, so no screenshot moves). `git status` shows no PNG changed.
- [x] **Step 5: Commit.** `feat(dashboard): a motion fold for each block (#670)`.

### Task 7: In a browser

**Files:** Create `web/dashboard/e2e-site/motion.spec.ts`, modelled on `layout.spec.ts` (pages created through the API with the admin user `serve.mjs` makes; brands `karbaft` (motion «ملایم») and `light-accent` («پرجنب‌وجوش») from `brands.json`); the page is Task 3's fixture page, published under the slug `motion`.

- [ ] **Step 1: Write the tests:**
  - `under reduced motion no animation runs`: for each of the two brands, at 360 and 1280, `reducedMotion: 'reduce'`: open `/motion` and `/`, scroll to the end in steps, `document.getAnimations().length` is 0 on both; every block with `enter` has computed `animationName` `none` and `opacity` `1`; hovering the lift block leaves its computed `transform` `none`.
  - `with motion an entrance plays on scroll and ends visible`: `reducedMotion: 'no-preference'`: the hero's computed `animationName` is `karb-enter-rise` and its `animationTimeline` names `view`; scroll each entering block fully into view: computed `opacity` is `1`.
  - `hover lifts by the site's distance`: hover the cards block, wait longer than `--motion-fast`: its `transform` matrix moves it up by 2px on `karbaft` and 6px on `light-accent`; hover the glow box: `boxShadow` contains `2px`.
  - `the motion page in RTL at 360 and 1280`: light and dark: no horizontal scroll, axe clean, no request to another host. No screenshot (M10).
- [ ] **Step 2: Run under the lock** (`... bash web/dashboard/scripts/e2e-site-docker.sh motion.spec.ts ...`). Expected: pass. Then every site spec without `--update-snapshots`: `git status` shows no PNG changed.
- [ ] **Step 3: The founder's video** (local, not committed, not a CI gate): a throwaway Playwright script under the scratch directory that opens `/motion` for each brand at 360 px with `recordVideo`, scrolls slowly and hovers the lift and glow blocks; save the two `.webm` files under `/Users/bm/svelte-rust-stack/.claude-drafts/ui-program/motion/`, open one and confirm it shows the entrances; name both paths in the pull request and the report.
- [ ] **Step 4: Commit.** `test(site): motion in a browser: reduced motion, entrance on scroll, hover by the site's distance (#670)`.

### Task 8: The back-out tool

**Files:** Modify `crates/server/src/pages_cli.rs` (`unmotion`, shaped like `untwin`: for each page, the ids of blocks at any depth whose style holds `enter` or `hover`; one `page.change` with `{"op": "style", "id", "style": {"enter": null, "hover": null}}` per block, one revision per page; prints `page <slug>: unmotion <n>`), `crates/server/src/main.rs` (`PagesCommand::Unmotion { config, dry_run }`), `crates/server/tests/cli.rs`.

- [ ] **Step 1: Write the failing tests:** `unmotion_clears_every_motion_key` (a page with a top-level and a nested block in motion, and a block with `space_after` only: after the run no style holds `enter` or `hover`, `space_after` is kept, other pages untouched); `unmotion_dry_run_writes_nothing` (the same page's version and data unchanged; the printed line still counts 2).
- [ ] **Step 2: Run and see them fail.** `cargo test -p karb-server --test cli unmotion`.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p karb-server --test cli`. Expected: pass.
- [ ] **Step 5: Commit.** `feat(cli): karb pages unmotion, the back-out of motion steps (#670)`.

### Task 9: Records and the draft pull request

- [ ] **Step 1: ADR.** `docs/adr/<next>-motion.md` (the next number free on `origin/dev` and on every open stack branch: check `git ls-tree --name-only` of each; 0041 is taken by 5a's renumbered ADR on `feat/ui-catalogue-out` and named by the 5e plan too), and its line in `docs/adr/README.md`: context (map row 6, FD-27), the decision (M2 to M8), the check (M9), the back-out (M12), what waits (M13). `KERNEL.md`: the Scale row's consumers gain "motion steps on page blocks (stage 6a)".
- [ ] **Step 2: The limit.** A = `find crates/core/src -name '*.rs' | xargs cat | wc -l`; `CORE_LINE_BUDGET` equals L + (A − B) exactly; `cargo test -p karb-core --test architecture`.
- [ ] **Step 3: The Dockerfile rule.** `git diff origin/<base> -- crates themes packs | grep -E 'include_str!|include_bytes!'` and `git diff --name-only origin/<base> -- '*build.rs'`: expected nothing new; say so in the pull request.
- [ ] **Step 4: The whole set once.** `cargo fmt --all --check`; `cargo clippy --all-targets --locked -- -D warnings`; `cargo clippy -p karb-server --all-targets --locked --no-default-features -- -D warnings`; `cargo test -p karb-core --locked && cargo test -p karb-module-blocks --locked && cargo test -p karb-server --locked --no-fail-fast`; `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles`; both Docker e2e suites under the lock, no `--update-snapshots`. If the disk is under 60 GB, run the named binaries of Tasks 1 to 8 only and say which were left to CI.
- [ ] **Step 5: Push and open the draft.** `git push -u origin feat/ui-motion`; `gh pr create --draft --base <the base of Task 0> --head feat/ui-motion --title "feat(site): motion as data, entrance and hover steps that respect reduced motion (UI primitives stage 6a) (#670)" --body-file <file under .claude-drafts/>`. The body follows `.github/pull_request_template.md`: what and why (map row 6; the founder's "later the UI is dynamic, animated"; M1 to M14), `Part of #670`, the box (engine: the step vocabulary; customer space: what a page may carry; dashboard: the fold), how it was checked (each run and its result; B, A, L; the `schemas.json` diff; that no golden or screenshot moved; the video paths and what was seen; Task 0's differences; the Dockerfile grep), that it stacks on 5e's pull request (the proof site) or 5d-2's #717 (the eight industry packs on pieces) and below, and that it needs the `core-change` label. Report the number with a description in parentheses.

---

## Back-out

On each site whose pages hold motion steps: `karb pages unmotion --config <cfg> --dry-run`, then without `--dry-run` (one revision per page; every other style key stays); then revert the pull request. Without the tool, an older binary reads a block style that holds `enter` or `hover` as no style at all (`Style` has `deny_unknown_fields`; `node::lenient_style` drops a style that does not read), so those blocks render without their spacing and hiding, and a save from the older editor would drop them for good.

## The kernel line estimate

| Task | Kernel lines (estimate) | Where |
|---|---|---|
| 1 Vocabulary | about +30 | `scale.rs` +8, `node.rs` +18, `blocks.rs` +4 |
| 2, 3, 4, 6, 7, 8 CSS, checks, editor, browser, back-out | 0 | server about +90 (`style.rs` +70, `public.rs` +5 net, `pages_cli.rs` and `main.rs` +45), dashboard about +15 |
| 5 Assistant | about +2 | `turn.rs` |
| **6a** | **about +35** (expect +25 to +60) | The map said about +30 for motion |

**Why the kernel part is in the kernel.** The style keys and their steps are part of `Style` and `style_allowed`, which `Page::check`, `check_new` and the schema the editor and the assistant read all use; a module cannot add a style key. The CSS, the checks, the editor and the back-out live outside it.

## What is not hidden

- Entrances need CSS scroll-driven animations: Chromium-based browsers and recent Safari play them; Firefox (at the time of writing) shows the blocks still. Nothing is hidden there, and nothing needs a script.
- An entrance's length follows the visitor's scrolling, not `motion.base`; the site's scale sets how far a block rises (`motion.distance`) and whether anything moves at all (`motion.base` zero).
- `glow` stays under reduced motion (a ring that appears is not movement); `lift` does not.
- Hover effects need a pointer that hovers; on phones only entrances show.
- No pack, twin or shipped piece gets motion in this part (M14); the founder sees motion on the fixture page and in the videos, and on a site only after an owner or the assistant sets it.
- An older binary loses a block's whole style when that style holds a motion key (the back-out section).
- The checker is a small scanner written for the CSS we emit, not a CSS parser; it refuses what it cannot read.

## Where the index, the map and the code disagreed (the code wins)

1. **The map's primitive 4 sketches motion as values in Scale** (`"motion": { "fast", "base", "distance" }`). Those values exist since 3a (`design/tokens/site-scales.json` rows `none`, `subtle`, `expressive`, and the `motion` range of rung 2); what 6a adds is the vocabulary that uses them (`Enter`, `Hover`), not new values.
2. **The RFC's stage 3 row puts "motion presets as composition style".** A preset here is a step on any page block, including template blocks, not only on compositions; a composition's body nodes may carry them like any style.
3. **The brief: "`themes/default/base.html` and `looks.html` (motion today)".** `looks.html` has no motion rule (`grep -n 'transition\|animation\|keyframes'`: none); `base.html` has the brand edge's animation, five transitions and one reduced-motion block (lines 68 to 107, 225, 267 to 272 on the base), all on `var(--motion-*)`.
4. **The brief: the 2 KiB budget "kept".** It is a test today (`crates/server/tests/public.rs: public_chrome_icon_switch_and_script_budget`, under 2,048 bytes uncompressed); 6a adds no script, so it is kept by construction and by `motion_adds_no_script`.
5. **The brief's list of kernel files** (`definition.rs` `slots: Vec<String>`, `KINDS` ten, `ROOTS` refusing `item`) is out of date: see the index's list. None of those three is touched by 6a.

## How this plan was checked

Read on `feat/ui-pieces-packs` (`724f8dce`), reading and `grep` only, nothing compiled: `crates/core/src/theme/scale.rs` (`Css`, `SPACE_STEPS`, `steps!` and its eleven enums, `MotionValues`, `Data.motion`, `Scales`, `Scales::of`, `set`, the motion range), `theme/mod.rs` (`Motion { None, Subtle, Expressive }`, `Input.motion`), `theme/derive.rs` (the line that zeroes `--motion-fast`, `--motion-base`, `--motion-distance` under `prefers-reduced-motion: reduce`, and the test `css_has_both_modes_bands_and_reduced_motion`), `site/node.rs` (`Node`, `Style` and its sixteen keys, `SECTION_STYLE`, `BLOCK_STYLE`, `STYLE_KEYS`, `Style::keys`, `lenient_style`, `page_accepts`, `style_allowed`, `style_fits`, `style_schema`, `STYLE_LABELS`), `site/blocks.rs` (`Layout`, the own-key check), `site/change.rs` (`known_keys`, `apply_tree`, `ops_schema`'s union of every style kind), `site/theme.rs` (`ThemeSettings.motion`, `scales`), `agent/turn.rs` (`INSTRUCTIONS`); `crates/server/src/style.rs` (all), `public.rs` (`render_node`, `render_container`, `render_page_in`, `page_css` into `<style data-page-style>`), `pages_cli.rs` (`untwin`, `detach_all`), `main.rs` (`PagesCommand`); `design/tokens/site-scales.json` (motion rows and range), `looks.json` and `semantic.json` (motion mentions); `themes/default/base.html` (motion rules, the reduced-motion block, `<html dir>`), `looks.html`, `blocks/box.html`; tests: `node_style.rs` (`setup`, `doc`, `page_style`, `node_css_uses_logical_properties_only` and its banned list, `every_block_template_has_its_id_and_the_block_class`), `layout_render.rs` (`layout_css_uses_logical_properties_only`, the 5d tests), `public.rs: public_chrome_icon_switch_and_script_budget`, `page_snapshots.rs` (`demo_site`, `pack_dirs`, `live_pack_dirs`, `dirs_under`, `render_pack`, the `#[path = "common/content.rs"]` include), `crates/core/tests/layout.rs: the_section_and_block_style_forms_are_unchanged`, `node.rs: style_keys_by_node_kind`, `page_change.rs` (the `space_after` style case), `agent_turn.rs: the_style_schema_the_assistant_sees_lists_every_step`, `theme_scale.rs: the_page_and_theme_schemas_are_unchanged`, `reduced_motion_zeroes_own_motion`, `architecture.rs` (`CORE_LINE_BUDGET` 32,128, `f20_core_stays_within_its_line_budget`), `sdk_boundary.rs: modules_use_only_the_sdk`; the fixtures that mention `space_after` (only `schemas.json` among them is a golden this part moves); the dashboard: `widgets/StyleFields.svelte` (closed unless the node holds a style), `widgets/BlockCard.svelte` (`styleSchema`, the `StyleFields` call), `widgets/Blocks.test.ts` (the style schema fixture and the style tests), `messages/ui.ts` (`blockStyle`), `types.ts` (`'x-style'` index signature), `pageOps.ts` (`KINDS`, the generic style op); `web/dashboard/e2e-site/` (`brands.json` motion choices, `layout.spec.ts` shape, `two-brands.spec.ts` motion axis, the `reducedMotion` settings of every spec), `playwright.site.config.ts` (`snapshotPathTemplate`). On the 5e worktree: the proof fixture directories and the unchanged limit.
