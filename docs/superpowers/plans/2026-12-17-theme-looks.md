# Theme looks Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans.

**Goal:** An owner picks a look (a named set of shape, depth, border and pattern choices) in the theme settings; the public site changes with live preview; colours stay the owner's, so contrast stays guaranteed.
**Architecture:** `look` is one more choice in `ThemeSettings`, stored with a default that keeps every existing site as it is. The renderer puts it on `<html data-look>`; one CSS partial reads it. Looks change no colour, so the derivation and its contrast gate do not change.
**Tech Stack:** Rust (core settings, minijinja), CSS, Svelte (settings preview).
**Spec:** `docs/superpowers/specs/2026-12-17-theme-engine-design.md`

## Global Constraints
- Existing sites render byte-identically with the default look (`classic`).
- Looks change shape, depth, border, pattern and heading weight only; never a colour the derivation owns.
- CSS added per page ≤ 6 KB uncompressed; no script; no foreign asset.
- Persian: no italics, no letter spacing, logical properties only.
- Release needs the founder's `core-change` label (settings live in core).

## Review Focus
- A stored theme without `look` loads as `classic`.
- An unknown look id is refused by settings validation with a field error.
- Every look × the five brand presets × light/dark keeps text contrast (the existing site e2e brands and the contrast gate).
- Print and forced-colors: borders and shapes stay visible; patterns drop.

### Task 1: The choice
**Files:** Modify `crates/core/src/site/theme.rs`; Test `crates/core/tests/theme_look.rs`
**Interfaces:** Produces `ThemeSettings.look: LookChoice` (`#[serde(default)]`), ids `classic soft minimal civic editorial bento neo nature haft-rang girih orosi`.
- [ ] Tests: default settings have `classic`; a stored value without `look` deserializes to `classic`; `look: "orosi"` round-trips; `look: "nope"` fails validation with a field error on `/look`; the JSON schema offers all ids with Persian labels.
- [ ] Implement with the existing `choice!` macro; commit.

### Task 2: Render
**Files:** Modify `themes/default/base.html`, `crates/server/src/public.rs` (theme context); Create `themes/default/looks.html`; Test `crates/server/tests/looks.rs`
- [ ] Tests: `<html data-look="classic">` for a default site and the chosen id otherwise; the page with `classic` is identical to before (snapshot of the head); a draft theme preview carries its own look.
- [ ] Implement; commit.

### Task 3: The looks
**Files:** Modify `themes/default/looks.html`; Test `web/dashboard/e2e-site/looks.spec.ts`
- [ ] For each look: radius, border, shadow, heading weight, band pattern tokens as CSS variables on `[data-look=...]`; the Iranian motifs as inline SVG data URIs on bands only.
- [ ] Site e2e: each look on the five brands, light and dark, 360 and 1280, plus axe; update baselines in Docker.
- [ ] Commit.

### Task 4: Pick it in the dashboard
**Files:** Modify `web/dashboard/src/routes/settings`, `ThemePreview.svelte`; Test its `.test.ts`
- [ ] Tests: the look select appears in the theme group with Persian names; changing it updates the live preview; saving sends `look`.
- [ ] Implement; commit.

### Task 5: Gates and PR
- [ ] `cargo test --workspace`, clippy, `pnpm test`, `pnpm check`, e2e (site and dashboard) in Docker; PR to `dev` for the founder's `core-change` label.
