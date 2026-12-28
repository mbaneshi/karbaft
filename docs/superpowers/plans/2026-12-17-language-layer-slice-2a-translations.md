# Language layer, slice 2a (translations for pages and site chrome, first consumer sample customer 1) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A site can show its pages, name, tagline and menu in a second language at `/en/<slug>` (or `/ar/<slug>`), loaded in bulk from a file, and sample customer 1's preview shows English.

**Architecture:** Translations live in one new table beside the records (spec §7.2). A pure merge function lays a translation over a page, the chrome or the site settings at render time; the public router serves `/{ar|en}/…` only for languages that are enabled and complete. Fixed wording comes from per-language catalogs in the server. A CLI command loads translations through the audited `translation.set` command; the pack format does not change.

**Tech Stack:** Rust (axum, minijinja, sqlx/SQLite), the existing theme templates.

**Spec:** `docs/superpowers/specs/2026-12-17-language-layer-design.md` (§7.2, §7.3, §7.5 is slice 2c). Slice 1 (`languages` setting, `Lang`, `record_language`) is PR #412 and must be merged first.

## Why this slice is smaller than spec §8 "slice 2"

sample customer 1's preview pack (`~/.local/share/karbaft-ops/sites/sample-customer-1/pack.json`) has 16 pages made only of `hero` and `text` blocks, a two-item menu and a site name. Its English already exists as paired `_en` fields in the sample customer 1 repo (`site/assets/map.js`). So this plan covers what that site needs: page title, `hero` and `text` blocks, site name and tagline, menu and footer labels, bulk loading, URLs, direction, wording and hreflang. Deferred to later plans: list items with ids (`cards`, `services`…) and the dashboard translation view (2b), foreign numbers on the contact form and the redactor (2c), blog posts (3), booking and shop wording (4).

## Global Constraints

- Languages: `fa`, `ar`, `en`; base language comes from the `languages` setting (default `fa`); a language is served only when it is in `enabled`.
- A Persian-only site renders byte-for-byte as before (golden test, Task 1).
- Migrations are additive and get a line in `crates/core/migrations/FROZEN.sha256`.
- Base-language URLs are unchanged; other languages are prefixed (`/en/about`); slugs are shared.
- A translation can be switched on only when every non-empty translatable field is filled; afterwards a missing field shows the base text, a changed source marks the field stale and it keeps showing.
- Arabic and English text is stored as typed; Gregorian dates in `ar` and `en`; text the owner typed is never rewritten.
- Kernel changes need the founder's `core-change` label (raise `CORE_LINE_BUDGET` again in the PR). Preview deploys to the host need the founder's go; this plan stops before any deploy.

## Review Focus

- A language enabled but with no published home page, site name or labelled menu: `/en/` is 404 and no switcher entry points to it (never a half-empty site) (Task 4).
- Internal Markdown links inside an English text (`[x](/sample-page)`) lead to `/en/sample-page`, not back to Persian (Task 4).
- A translation's Markdown goes through the same sanitiser: `<script>` in it is not emitted (Task 4).
- A language switched off after being live: its URLs redirect to the base page, and `hreflang` drops it (Task 5).
- The Persian source text changes after translating: the field is reported stale, still shown, and a translation with a never-filled field cannot be switched on (Tasks 2, 3).

---

### Task 1: Golden copy of the Persian output

**Files:** Create `crates/server/tests/language_public.rs`, `crates/server/tests/fixtures/golden/{home,page,not_found}.html`.

**Interfaces:** Produces the test harness `fn persian_site() -> (AppState, TempDir)` (a site with a pack of one `home` and one `about` page) used by later tasks.

- [ ] **Step 1:** At the current `dev` commit, write `persian_site_renders_unchanged`: fetch `/`, `/about` and a missing path through the router and compare each body to its golden file (create them on first run with `UPDATE_GOLDEN=1`, then commit them).
- [ ] **Step 2:** Run it: PASS. It stays unchanged and green for the whole plan.
- [ ] **Step 3:** Commit `test(server): golden Persian output before the language layer`.

### Task 2: Translation store and commands

**Files:** Create `crates/core/migrations/0026_translation.sql`, `crates/core/src/translation.rs`; Modify `crates/core/src/lib.rs`, `crates/core/migrations/FROZEN.sha256`, `crates/core/src/entity/mod.rs` (delete hooks), `crates/server/src/app.rs` (register commands); Test `crates/core/tests/translation.rs`.

**Interfaces:**
- Produces: table `translation (target_type, target_id, lang, data TEXT, published INTEGER, updated_at, updated_by, PRIMARY KEY (target_type, target_id, lang))`; `translation::{FieldValue { text: String, source_hash: String }, Translation { fields: BTreeMap<String, FieldValue>, published: bool }}`; `translation::source_hash(text: &str) -> String` (first 16 hex digits of SHA-256); `async fn get(conn: &mut SqliteConnection, target_type: &str, target_id: &str, lang: Lang) -> anyhow::Result<Option<Translation>>`; commands `translation.set` (input `{target_type, target_id, lang, fields: {path: text}, published: bool}`) and `translation.delete`, permission `translation:write`, autonomy `Ask`; target types `page`, `settings`.
- Consumes: `Lang`, `Languages`, `normalize_strings`.

- [ ] **Step 1: Write the failing tests** in `translation.rs` (harness like `entity_intake.rs`):
  - `set_stores_text_by_the_languages_rule`: `en` text `"علي"`-style Arabic test uses `ar`: after `translation.set` for lang `ar`, the stored text equals the input exactly.
  - `set_refuses_a_language_that_is_not_enabled`: lang `en` with `enabled = []` gives `Invalid` at `/lang`.
  - `set_refuses_an_unknown_field_path`: path `block:nope/title` gives `Invalid` at `/fields`.
  - `publishing_needs_every_field_filled`: a page with a hero title and subtitle, only the title translated, `published: true` gives `Invalid` with code `translation.incomplete`; with both filled it succeeds.
  - `deleting_the_page_deletes_its_translations`.
  - `a_change_is_in_the_event_log`.
- [ ] **Step 2:** Run `cargo test -p karb-core --test translation`: fails.
- [ ] **Step 3:** Implement. Field-path validity and "every field filled" use Task 3's `page_fields` and `chrome_fields`, so write Task 3's signatures first as stubs returning the fields of `hero` and `text` only.
- [ ] **Step 4:** Tests pass; `cargo test -p karb-core` passes; add the migration's `shasum -a 256` line.
- [ ] **Step 5:** Commit `feat(core): translation store and commands`.

### Task 3: Translatable fields and merge

**Files:** Create `crates/core/src/site/translatable.rs`; Modify `crates/core/src/site/blocks.rs` (mark props), `crates/core/src/site/mod.rs`; Test `crates/core/tests/translatable.rs`.

**Interfaces:**
- Produces: `fn page_fields(page: &Value) -> Vec<(String, String)>` (path, base text; paths `title`, `block:<id>/<prop>`); `fn chrome_fields(chrome: &Value) -> Vec<(String, String)>` (paths `header_cta_label`, `footer_note`, `menu:<href>/label`, `footer_link:<href>/label`); `fn site_fields(site: &Value) -> Vec<(String, String)>` (`name`, `tagline`); `struct Merged { pub values: BTreeMap<String, String>, pub missing: Vec<String>, pub stale: Vec<String> }`; `fn merge(base: &[(String, String)], tr: &Translation) -> Merged`; `fn apply_page(page: &mut Value, m: &Merged)`, `apply_chrome`, `apply_site` (same shape).
- Marked translatable (`x-translate`): `hero` `title`, `subtitle`, `cta_label`, `image_alt`; `text` `markdown`. No list items (they have no ids yet).

- [ ] **Step 1: Write failing tests:**
  - `page_fields_lists_only_marked_props`: a page with a `hero` and a `cards` block returns `title`, `block:<hero id>/title`, `…/subtitle`, and nothing for `cards`.
  - `merge_flags_missing_and_stale`: a translation made from `"a"` and merged against base `"b"` has the path in `stale`; a base path with no entry is in `missing` and its value is the base text.
  - `apply_page_replaces_only_translated_strings`: ids, hrefs and images stay.
  - `menu_labels_are_keyed_by_href`: reordering the menu keeps each label with its link.
- [ ] **Step 2:** Run: fails.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Tests pass.
- [ ] **Step 5:** Commit `feat(core): translatable fields and merge`.

### Task 4: Public routes, direction, wording, switcher

**Files:** Create `crates/server/src/wording.rs`; Modify `crates/server/src/public.rs`, `crates/server/src/render.rs`, `crates/core/src/site/page.rs` (`RESERVED` gains `ar`, `en`), `themes/default/base.html`, `themes/default/error.html`, `themes/default/not_found.html`, `themes/default/blocks/{header,footer}.html`, plus the six physical CSS rules in the theme to logical ones; Test `crates/server/tests/language_public.rs`.

**Interfaces:**
- Produces: `wording::t(lang: Lang, key: &str) -> &'static str` with catalogs for `fa`, `ar`, `en` (keys: `blog`, `privacy`, `admin_login`, `main_nav`, `footer_nav`, `dark_mode`, `not_found_title`, `not_found_text`, `error_title`; the `fa` strings are exactly today's hardcoded ones); minijinja function `t("key")` reading `lang` from the template context; `struct PageLang { lang: Lang, dir: &'static str, alternates: Vec<(Lang, String)> }`; routes `/{lang}` and `/{lang}/{slug}` for `lang` in `ar`, `en`; `async fn language_available(state, lang) -> bool` (enabled, home page translation published, site translation published, chrome translation published when the chrome has labels).
- Consumes: Task 2 `get`, Task 3 `merge`/`apply_*`.

- [ ] **Step 1: Write failing tests** (harness from Task 1, plus a helper `enable_english(&state)` that sets `languages`, translates `home`, the site name and the menu, and publishes them):
  - `english_home_is_served_ltr_with_a_switcher`: `/en/` is 200, contains `<html lang="en" dir="ltr">`, the translated hero title, and a link to `/` and none to `/ar/`.
  - `a_language_that_is_not_complete_is_404_and_unlisted`: enabled but the site name not translated: `/en/` is 404 and the Persian `/` has no switcher.
  - `internal_links_keep_the_language`: an English text `[x](/about)` renders `href="/en/about"`.
  - `markdown_in_a_translation_is_sanitised`: `<script>alert(1)</script>` in an English text is not in the body.
  - `a_slug_named_like_a_language_is_refused`: a page with slug `en` fails `Page::check`.
  - `persian_site_renders_unchanged` still passes.
- [ ] **Step 2:** Run: new tests fail.
- [ ] **Step 3:** Implement: the routes pick the language from the path, load the page and the three translations, merge, and render through the existing `render_page_drafts` with `PageLang`; `base.html` reads `lang`/`dir` (defaults `fa`/`rtl`); the switcher renders only when `alternates` is non-empty. Replace the hardcoded Persian strings in the listed templates with `t(...)`.
- [ ] **Step 4:** Tests pass, golden test included.
- [ ] **Step 5:** Commit `feat(server): pages in a second language at /en and /ar`.

### Task 5: hreflang, canonical, sitemap, switching a language off

**Files:** Modify `crates/server/src/seo.rs`, `crates/server/src/public.rs`, `themes/default/base.html`; Test `crates/server/tests/language_public.rs`.

**Interfaces:** Consumes `PageLang`, `language_available`. Produces `hreflang` links and a canonical per language in `<head>`, language URLs in `/sitemap.xml`.

- [ ] **Step 1: Write failing tests:**
  - `head_has_hreflang_for_available_languages`: on `/about` and `/en/about`: `hreflang="fa"`, `hreflang="en"`, `hreflang="x-default"` pointing at the Persian URL, and a canonical equal to the page's own URL.
  - `sitemap_lists_each_available_language_once`.
  - `a_language_switched_off_redirects_to_the_base_page`: after `enabled = []`, `/en/about` is a 301 to `/about`, and `hreflang="en"` is gone.
  - `persian_only_site_has_no_hreflang`.
- [ ] **Step 2:** Run: fails.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Tests pass.
- [ ] **Step 5:** Commit `feat(server): hreflang, canonical and sitemap per language`.

### Task 6: Bulk loading

**Files:** Modify `crates/server/src/main.rs` (subcommand), create `crates/server/src/translations_import.rs`; Test `crates/server/tests/translations_import.rs`; Doc `docs/guides/translations-file.md`.

**Interfaces:** `karb translations import --config <CONFIG> --file <JSON> [--dry-run]`. File shape: `[{"target": "page:<slug>" | "settings:site" | "settings:chrome", "lang": "en", "published": true, "fields": {"title": "…", "block:b1/title": "…"}}]`. It resolves page slugs to ids and calls `translation.set` as an operator actor; running it twice changes nothing.

- [ ] **Step 1: Write failing tests:** `import_applies_and_is_idempotent` (second run reports `0 changed`); `dry_run_writes_nothing`; `import_reports_every_bad_row_before_writing` (one unknown slug stops the whole file, nothing applied).
- [ ] **Step 2:** Run: fails.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Tests pass.
- [ ] **Step 5:** Commit `feat(server): karb translations import`.

### Task 7: sample customer 1's English, checked locally

**Files:** Outside the repo (operator tools): a script that makes the English file, `…/translations-en.json`. In the repo: a line in `docs/runbooks/` only if a procedure is new.

- [ ] **Step 1:** The script reads each place's `_en` fields from `/Users/bm/sample-customer-1.example/site/assets/map.js` and the pack's page slugs, and writes the import file for the 16 pages, the site name and tagline, and the menu. It fails loudly on a page with no English source.
- [ ] **Step 2:** On a scratch site (not the host): apply `pack.json` with `languages = {base: fa, enabled: [en]}`, run `karb translations import`, then check: `/en/` and all 15 other `/en/…` pages return 200; `/` is byte-identical to before the import; the sitemap lists 32 URLs; one screenshot each of `/sample-page` and `/en/sample-page` shows RTL and LTR correctly.
- [ ] **Step 3:** Record the commands and results in the PR. Do not deploy: the preview on the host needs the founder's go.

### Task 8: Records

**Files:** `docs/adr/0028-language-layer.md` (slice 2a status), `KERNEL.md` (second consumer), `crates/core/tests/architecture.rs` (budget), `docs/guides/pack-format.md` (`languages`), spec §8.

- [ ] **Step 1:** Update the ADR and `KERNEL.md`: the translation store is the second consumer of `Lang`.
- [ ] **Step 2:** Raise `CORE_LINE_BUDGET` to the new count rounded up to the next 50, with a comment in the existing style.
- [ ] **Step 3:** Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace`: all pass.
- [ ] **Step 4:** Commit `docs: language layer slice 2a`, open the PR, ask the founder for the `core-change` label.
