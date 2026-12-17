# Language layer, slice 1 (save rule) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Saved text is normalised by its language, so Arabic is stored exactly as typed, with no visible change on Persian sites.

**Architecture:** A closed `Lang` enum and a `languages` settings group (`base`, `enabled`). The language used to save a record is: the record's stored language, else the command context's language, else the site's base language. A visitor's non-base language is kept in a side table.

**Tech Stack:** Rust, sqlx/SQLite, schemars/jsonschema.

**Spec:** `docs/superpowers/specs/2026-12-17-language-layer-design.md` (§7.1, §8 slice 1, §10)

## Global Constraints

- Languages are exactly `fa`, `ar`, `en`. `base` defaults to `fa`; `enabled` defaults to empty.
- `fa` maps `ي ى` → `ی` and `ك` → `ک` as today. `ar` and `en` change nothing.
- `search_key` is unchanged for every language.
- A Persian-only site behaves and looks exactly as before.
- Migrations are additive; each new one gets a line in `crates/core/migrations/FROZEN.sha256`.
- The PR needs the founder's `core-change` label. An agent never applies it.

## Before Task 1

File the issue (`claude-issue new language-layer-save-rule`, then `claude-issue file …`), create a worktree off `dev` with `.sid-identity` and `.envrc`, and commit the spec and this plan there.

## Review Focus

- A pack that sets `base = "ar"` and also seeds text: the text must be saved as Arabic (Task 2).
- A missing or unreadable `languages` row: saving behaves as `fa`, never errors (Task 2).
- `enabled` holding the base language or a duplicate: rejected (Task 2).
- An owner editing a record an Arabic visitor sent to a Persian site: the Arabic stays intact (Task 4).
- Search on Arabic-stored text typed with either yeh or kaf: found (Task 3).

---

### Task 1: `Lang` and language-aware normalisation

**Files:**
- Modify: `crates/core/src/text.rs`
- Test: `crates/core/tests/text.rs`

**Interfaces:**
- Produces: `karb_core::text::Lang { Fa, Ar, En }` (`Copy`, `Eq`, `Default = Fa`, serde and schema as lowercase `"fa" | "ar" | "en"`, `as_str()`); `normalize_on_save_in(lang: Lang, s: &str) -> String`. `normalize_on_save(s)` stays and equals `normalize_on_save_in(Lang::Fa, s)`.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn arabic_and_english_are_stored_as_typed() {
    let s = "علي و كتاب على";
    assert_eq!(normalize_on_save_in(Lang::Ar, s), s);
    assert_eq!(normalize_on_save_in(Lang::En, s), s);
    assert_eq!(normalize_on_save_in(Lang::Fa, s), "علی و کتاب علی");
}
```

- [ ] **Step 2:** `cargo test -p karb-core --test text` fails to compile (`Lang` not found).
- [ ] **Step 3:** Implement the interface above.
- [ ] **Step 4:** Run again: all pass, existing three tests included.
- [ ] **Step 5:** Commit `feat(core): language-aware save normalisation`.

### Task 2: The `languages` settings group and settings saves

**Files:**
- Create: `crates/core/src/settings/languages.rs`
- Modify: `crates/core/src/settings/mod.rs`, `crates/core/src/validate.rs`, `crates/core/src/changeset.rs`, `crates/server/src/app.rs:534`, `crates/server/src/pack.rs`, `crates/server/src/api/settings.rs`
- Test: `crates/core/tests/settings.rs`, `crates/server/tests/pack_targets.rs`

**Interfaces:**
- Consumes: `Lang`, `normalize_on_save_in`.
- Produces: `settings::languages::Languages { base: Lang, enabled: Vec<Lang> }` with `GROUP = "languages"`, both fields `x-hidden`, both in `AUDIT_VALUES`; `settings::base_lang_in(tx: &mut SqliteConnection) -> anyhow::Result<Lang>` (missing row or unparsable value → `Fa`); `validate::normalize_strings(v: Value, lang: Lang)`; `SettingsStore::check(group, value, lang: Lang)`.

- [ ] **Step 1: Write the failing tests** in `settings.rs`, using its `ctx()` harness with `Languages` registered too:
  - `arabic_base_stores_settings_as_typed`: after saving `{"base":"ar","enabled":[]}`, save site `name = "علي"`; the stored name equals `"علي"`.
  - `default_base_normalises_as_before`: without a `languages` row, saving `"علي"` stores `"علی"`.
  - `unreadable_languages_row_means_persian`: insert a `languages` row with value `not json` directly; saving site settings succeeds and stores `"علی"`.
  - `enabled_refuses_base_and_duplicates`: `{"base":"fa","enabled":["fa"]}` and `{"base":"fa","enabled":["ar","ar"]}` both give `SettingsError::Invalid` at `/enabled`.
- [ ] **Step 2:** `cargo test -p karb-core --test settings`: fails.
- [ ] **Step 3:** Implement. `validated` receives the language; `put_in_tx` reads it on its own transaction.
- [ ] **Step 4:** Tests pass.
- [ ] **Step 5: Pack order.** Add `pack_applies_languages_before_other_text` to `pack_targets.rs`: a temporary pack setting `languages.base = "ar"` and a site name `"علي"` stores `"علي"`. Run, watch it fail or pass; make `pack::apply` write the `languages` group first.
- [ ] **Step 6: No visible change.** Run the dashboard's settings list against the new group. If it shows an empty "languages" screen, leave groups whose every field is hidden out of the list in `api/settings.rs`, with a server test `hidden_group_is_not_listed`.
- [ ] **Step 7:** Commit `feat(core): languages setting; settings saved in the base language`.

### Task 3: Records saved in the context or base language

**Files:**
- Modify: `crates/core/src/ctx.rs`, `crates/core/src/entity/mod.rs`, `crates/core/src/changeset.rs:542`, every `Ctx { … }` literal (the compiler lists them)
- Test: `crates/core/tests/entity_intake.rs`

**Interfaces:**
- Consumes: `base_lang_in`, `normalize_strings`.
- Produces: `Ctx.lang: Option<Lang>` (`None` in `Ctx::system`); `EntityDef::validate(data: Value, lang: Lang)`. Effective language on create: `ctx.lang`, else base.

- [ ] **Step 1: Write the failing tests** with the `Ticket` harness:
  - `intake_in_arabic_is_stored_as_typed`: `ticket.intake` with `ctx.lang = Some(Lang::Ar)` and `name = "علي كريم"` stores it unchanged.
  - `intake_without_language_normalises_as_before`: the same input with `lang: None` stores `"علی کریم"`.
  - `search_finds_arabic_with_either_letter_form`: after the Arabic intake, listing with `q = "علی کریم"` and with `q = "علي كريم"` each returns that row.
- [ ] **Step 2:** `cargo test -p karb-core --test entity_intake`: fails.
- [ ] **Step 3:** Implement. `create_in` and `update_in` resolve the language on their transaction; changeset simulation uses the same rule so a preview equals what applying stores.
- [ ] **Step 4:** `cargo test -p karb-core` passes.
- [ ] **Step 5:** Commit `feat(core): records saved by their language`.

### Task 4: A record keeps its language

**Files:**
- Create: `crates/core/migrations/0025_record_language.sql`
- Modify: `crates/core/migrations/FROZEN.sha256`, `crates/core/src/entity/mod.rs`
- Test: `crates/core/tests/entity_intake.rs`

**Interfaces:**
- Produces: table `record_language (target_id TEXT PRIMARY KEY, lang TEXT NOT NULL)`. A row is written only when the create's language differs from base. Effective language on update: that row, else `ctx.lang`, else base.

- [ ] **Step 1: Write the failing tests:**
  - `owner_edit_keeps_a_visitors_arabic`: after an `ar` intake on a `fa` site, `ticket.update` by the admin (`lang: None`) changing `status` leaves `name` as `"علي كريم"`.
  - `persian_records_write_no_language_row`: after a plain intake, `record_language` is empty.
  - `removing_a_record_removes_its_language`: after `remove` and after `ticket.delete`, no row is left for that id.
- [ ] **Step 2:** Run: fails.
- [ ] **Step 3:** Write the migration, add its `shasum -a 256` line, implement.
- [ ] **Step 4:** `cargo test -p karb-core` passes, `frozen_migrations` and `reserved_tables` included.
- [ ] **Step 5:** Commit `feat(core): keep a record's language`.

### Task 5: Decision record, budget, downgrade check

**Files:**
- Create: `docs/adr/0027-language-layer.md`
- Modify: `docs/adr/0004-persian-text.md`, `docs/adr/README.md`, `KERNEL.md`, `crates/core/tests/architecture.rs`, `docs/superpowers/specs/2026-12-17-language-layer-design.md` §10

- [ ] **Step 1:** ADR 0027 records the decision (spec §6, §7.1, §10) and the reversal plan; mark ADR 0004's save rule as amended by it; add `Lang` to `KERNEL.md` Candidates, needed by this slice.
- [ ] **Step 2:** Raise `CORE_LINE_BUDGET` to the new line count rounded up to the next 50, with a comment in the existing style naming what was added. `cargo test -p karb-core --test architecture` passes.
- [ ] **Step 3: Downgrade check.** Start the `dev` build's `karb` on a scratch data directory, then this branch's, then the `dev` build again. Record in spec §10 what the third start does.
- [ ] **Step 4:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`: all pass.
- [ ] **Step 5:** Commit `docs(adr): 0027 language layer`, open the PR, and ask the founder for the `core-change` label.
