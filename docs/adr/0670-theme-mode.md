# 0670: A site may pin its colour mode: `theme.mode` is auto, light or dark · two-way

**Status.** Proposed 2026-12-22 with the UI primitives program (#670), after package 1 of the expressiveness plan. A kernel change (`crates/core/src`: one theme key), so it needs the founder's `core-change` label.

**Context.** Every site follows the visitor's device, and the header offers a switch. An owner whose logo and photos suit only a light page, or a design drawn dark, cannot say so.

**Decision.** The theme group gains `mode`: `auto` (the default, exactly as before), `light` or `dark`. Pinned, the page's root carries the `data-color-mode` the header's switch would have set, and neither the switch nor the script that reads a visitor's earlier choice is drawn. The derived CSS does not change, so the frozen derivations do not move. `auto` is stored absent. The settings preview shows a pinned site in its pinned mode.

**The check.** `theme_scale.rs: a_pinned_mode_changes_no_derived_byte_and_auto_is_stored_absent`; `palette_render.rs: a_pinned_site_carries_its_mode_and_draws_no_switch`, which also holds that setting `auto` again gives the same bytes; the preview's unit test.

**Back-out.** Set `mode` back to `auto` on each pinned site, then revert. An older binary cannot read a theme that holds the key. No migration.
