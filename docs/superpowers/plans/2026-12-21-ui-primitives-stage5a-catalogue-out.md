# UI Primitives Stage 5a: The Block Catalogue Leaves the Kernel, Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The seventeen page block types every site has (their Persian labels, hints, descriptions, props schemas, variants and fixtures) move out of the kernel into a crate of their own, `crates/modules/blocks`, which installs them at boot through the SDK. The kernel keeps the mechanism: the types (`BlockDef`, `Variant`, `Slot`, `ModuleBlock`), one table that holds every block (the base catalogue, the kernel's two chrome blocks and module blocks), the checks, the page validation and the catalogue it writes into the page schema. Every page, schema, translation and catalogue entry stays byte for byte what it is today. The kernel shrinks by about 600 lines (estimate), measured in Task 5.

**Architecture:** Today `crates/core/src/site/blocks.rs` holds both the contract (lines 1 to 282 and 1004 to 1088 on the stage 3a base) and the catalogue (the props structs, `all_blocks()` with every label and variant, the page groups, the fixtures and the catalogue's own tests). Module blocks already live in a second, process-wide table (`MODULE_BLOCKS`) because `Page::check` is a static function and cannot reach a registry. This part makes that one table hold every block, each entry marked with its owner (`Base`, `Kernel`, `Module(id)`), and adds an install path for the base catalogue (`site::blocks::install`, exported as `sdk::catalogue::install`) beside the module path (`ModuleBuilder::block`). It is not a module (decision C2 below): the base catalogue must never be switched off for a site, and a module can be. Task 2 builds the table while the kernel still declares its page blocks (so the switch is proved with nothing moved); Task 3 moves the declarations into the new crate and the server installs them; Task 4 moves the kernel's own tests onto the installed catalogue; Task 5 measures and records.

**Tech Stack:** Rust 2024, schemars 1, serde_json (no `preserve_order`), jsonschema, minijinja. No new dependency of the workspace (the new crate uses `schemars`, `serde`, `serde_json`, already in the lock file).

**Spec:** the stage 5 index, `/Users/bm/svelte-rust-stack/.claude-drafts/ui-program/plans/2026-12-21-ui-primitives-stage5.md` (decisions L1 to L4 and C1 to C5, "Contracts and their tests"); the map `docs/superpowers/plans/2026-12-20-ui-primitives.md` (stage 1b and 5, decision U15); the page-model RFC `docs/superpowers/specs/2026-12-20-page-model-layout-as-data-rfc.md` §5.1 (contract and catalogue; the four reasons the module seam is not enough); the stage 4 plan `/Users/bm/svelte-rust-stack/.claude-drafts/ui-program/plans/2026-12-21-ui-primitives-stage4-binding-action.md` (what it adds to `BlockDef` and removes from `ModuleBlock`); `KERNEL.md`.
**Status:** part of the program the founder approved on 2026-12-20 ("go till the end"). Decision U15 (when the catalogue leaves) waits for his eye; its default (a) puts this part in stage 5. If he chooses (b) and a stage 1b has already moved the catalogue, skip this part (Task 0 Step 2 checks). **Issue:** #670 (UI primitives program).

## The pull request

| Part | Branch | Base | What it does | Behaviour |
|---|---|---|---|---|
| 5a Catalogue out | `feat/ui-catalogue-out` | the last branch of stage 4 (`feat/ui-binding-action`) | One table for every block; `sdk::catalogue::install`; the 17 page block definitions, props and fixtures in `crates/modules/blocks`; the kernel's tests use the installed catalogue | None changes. Proved by snapshots committed before any code moves, plus every earlier snapshot |

## Global Constraints

- A kernel change with the founder's `core-change` label. Never add the label yourself. Under decision U12's default the pull request is opened as a draft and marked ready only when the order of kernel pull requests reaches UI stage 5 (after AI stage 4 and 5 under U12 (a)), or when the founder says so.
- **Never merge into `dev`, never update a branch from `dev`, never run `gh pr update-branch`.** Only the session `release-agent` merges pull requests. If `feat/ui-binding-action` moves, rebase `feat/ui-catalogue-out` onto it.
- Issue and pull request comments and edits go only through `~/.local/share/karbaft-ops/gh-karbaft` (`pr-comment`, `pr-edit`, `pr-ready`; body files under the scratch directory or `.claude-drafts/`). The raw `gh pr edit|comment` and `gh issue comment|edit|close` commands are denied on purpose.
- The kernel line limit (`CORE_LINE_BUDGET` in `crates/core/tests/architecture.rs`) moves by exactly what this part adds and removes, measured against the base (Task 5). This part removes more than it adds, so the limit goes down. Task 0 raises it by 300 as working room for Task 2, where the table exists beside the old code for one commit.
- **Behaviour does not change.** At every commit after Task 1, without `UPDATE_GOLDEN` or `UPDATE_FIXTURES`, these pass unchanged: the golden files (`crates/server/tests/fixtures/golden/home.html`, `page.html`, `not_found.html`); stage 2's `every_block.html`, `packs.txt`, `pack_fields.txt`; stage 3's `looks.txt`, `type_pairs.txt`, `choices.txt`, `crates/core/tests/fixtures/derived_css.txt` and `schemas.json` (the page half carries the whole catalogue as `x-blocks` and `x-block-groups`, so it is the strongest guard of this part); stage 4's `bound_blocks.txt`, `form_outcomes.txt` and `web/dashboard/src/lib/messages/field-codes.json`; the dashboard fixtures `web/dashboard/e2e/fixtures/settings.json` and `preview.json`; and this part's own `catalogue.json` and `block_errors.txt` (Task 1). Nothing is refreshed in this part. A diff is a bug to fix.
- **No stored data changes.** No row is read differently, no type is renamed, no template moves. The templates stay in `themes/default/blocks/`; only the Rust that describes them moves.
- The header and footer stay in the kernel (decision C3): `ChromeSettings` reads them, and they become composable with the chrome as nodes, later.
- The new crate uses `karb_core::sdk` only (`crates/core/tests/sdk_boundary.rs` scans `crates/modules/*`).
- Local runs: only the named test binaries, with `export CARGO_BUILD_JOBS=3` and `export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target` (shared by the stage builds, one after another; leave it in place); check `df -h /` first and do not cold-build Rust under 60 GB free. Building any `karb-server` test in a new worktree needs `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` first (`crates/server/build.rs` embeds the dashboard). CI is the gate for the workspace and for Playwright; this part changes nothing the browser sees, so no Docker e2e run is needed locally.
- zsh is the shell: quote every glob (`'docs/adr/003*'`), use absolute paths.
- Plain English in code comments and documents, no em dashes.

## Review Focus

1. **Nothing is described, validated, translated or rendered differently.** `catalogue.json` (every entry as the dashboard and the assistant read it, the groups, the template of every variant, the translatable fields), `block_errors.txt` (what each block's validation says about its fixture, an empty object, an unknown prop and an image without alt text), and every earlier snapshot, taken before any code moves. Tests in Tasks 1 to 4.
2. **One table, three owners, one set of checks.** A base entry, a kernel entry and a module entry are found, validated and described by the same code; the checks that differ by owner (a module's `<module>_` prefix and its own templates; the base's `blocks/` templates and its groups; the kernel's chrome region) are each tested. Tests in Task 2.
3. **The base catalogue is installed on every path that reads a page.** The server installs it in `karb_modules::all()` and at the start of `build_parts`; a page read before it is installed reports `block.unknown` for every built-in type instead of passing silently, and a test proves the server never starts without it. Tests in Task 3.
4. **The kernel really shrinks.** The measured count before and after, the limit lowered by the difference, `KNOWN_INDUSTRY_TERMS` emptied (the words "clinic" and "patient" left the kernel with the catalogue's descriptions). Task 5.

## Decisions this part takes (from the index; defaults, for the founder's eye)

| # | Question | Default taken | Other option | Why the default |
|---|---|---|---|---|
| C1 | One table or two | **(a)** One process-wide table for every block, each entry with an owner (`Base`, `Kernel`, `Module(id)`); `MODULE_BLOCKS`, `all_blocks()`'s `OnceLock`, `fixtures()` and `validators()` become views of it | (b) Keep `MODULE_BLOCKS` and add a second table for the base | One lookup for `Page::check`, the renderer, validation and translation instead of two branches in each (`block_errors` already branches today); `remove` at run time (the map's rule) is one function |
| C2 | How the base catalogue enters | **(a)** `sdk::catalogue::install(Catalogue)`, a function the crate calls; the server calls the crate in `karb_modules::all()` and `build_parts` | (b) `ModuleBuilder::catalogue`, from a module marked as the base, as the RFC proposed | A module can be switched off per site (`modules.set_enabled`) and is listed on the dashboard's module screen; the base catalogue must never be off. (b) would need an exception in `set_enabled`, in the module list and in the module page renderer. Module blocks keep `ModuleBuilder::block`; a loadable module (a later program) would call the same `install` |
| C3 | The header and footer | **(a)** Stay in the kernel, as `Kernel` entries | (b) Move with the rest | `ChromeSettings` builds them from flat settings with the kernel's `HeaderProps` and `FooterProps` and refuses an unknown variant with `block_def("header").expect(..)` (`crates/core/src/site/chrome.rs:131-160, 209`); moving them makes the settings check depend on a crate being installed. They move when the chrome becomes nodes (index, "What waits") |
| C4 | The crate's licence | **(a)** AGPL-3.0-only, the workspace licence the moved code has in the kernel today (`license.workspace = true`, as `crates/modules/all/Cargo.toml` writes it) | (b) Apache-2.0, as every other module crate (`crates/modules/faq/Cargo.toml`) and the plugin SDK (`.claude/CLAUDE.md`, "License") | Moving code does not change its licence. The repository is public, so code pushed under Apache-2.0 cannot be taken back, while (a) can become (b) later by one line. The descriptions and schemas are what a third party copies to write a block, so (b) may well be what the founder wants: the code is his and relicensing it is his call alone. This row is for his eye; nobody else changes it |
| C5 | Where the kernel's tests get the catalogue | **(a)** `karb-core` dev-depends on `karb-module-blocks` and each test file that reads a page calls `karb_module_blocks::install()` | (b) Move those tests into the new crate | The tests test the kernel (page checks, operations, translation, changesets); they belong beside it. Cargo accepts a dev-dependency cycle for integration tests; Task 0 Step 4 proves it on this workspace, and (b) is the fallback if it does not build |

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| Golden files | `crates/server/tests/language_public.rs: persian_site_renders_unchanged` | every task |
| Every block, variant, band and spacing renders the same | `crates/server/tests/page_snapshots.rs: every_block_layout_renders_unchanged` | every task |
| Every pack page renders and translates the same | `page_snapshots.rs: every_pack_page_renders_unchanged`, `every_pack_page_translates_to_the_same_paths` | every task |
| The page schema and its catalogue | `crates/core/tests/theme_scale.rs: the_page_and_theme_schemas_are_unchanged` (stage 3's `schemas.json`) | every task |
| The catalogue as the dashboard and the assistant read it | `crates/server/tests/catalogue_snapshots.rs: the_catalogue_is_unchanged` (`catalogue.json`) | 1 to 4 |
| Validation | `catalogue_snapshots.rs: block_validation_is_unchanged` (`block_errors.txt`) | 1 to 4 |
| Templates exist | `catalogue_snapshots.rs: every_catalogue_template_is_in_the_default_theme` | 1, 3 |
| Bound blocks and forms (stage 4) | `crates/server/tests/binding_snapshots.rs: bound_blocks_render_unchanged`, `form_outcomes_are_unchanged` | every task |
| Looks and type pairs (stage 3) | `crates/server/tests/scale_snapshots.rs` (all) | every task |
| Translation | `crates/core/tests/translatable.rs` (all), `crates/server/tests/language_public.rs` (all) | 4 |
| Module blocks | `crates/core/tests/module_blocks.rs` (all), `crates/server/tests/module_blocks.rs` (all), `crates/modules/shop/tests/block.rs` (all) | 2, 3 |
| The table | `crates/core/tests/catalogue.rs` (new, Task 2) | 2 |
| The installed catalogue | `crates/core/tests/catalogue.rs: the_crate_installs_what_the_kernel_had`, `install_twice_is_a_no_op`, `the_kernel_fills_only_the_chrome`; `crates/server/tests/catalogue_install.rs: the_server_installs_the_catalogue_before_any_page_is_read` | 3 |
| The SDK surface | `crates/core/tests/sdk_boundary.rs: modules_use_only_the_sdk` | 3 |
| The kernel shrinks | `crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget`, `f21_no_industry_terms_in_core`, `f22_module_dependencies_are_allow_listed` | 5 |

## File Structure

| File | Responsibility |
|---|---|
| `crates/server/tests/catalogue_snapshots.rs` (create) | The snapshots taken before the move |
| `crates/server/tests/catalogue_install.rs` (create) | The install test, alone in its binary |
| `crates/server/tests/fixtures/golden/catalogue.json`, `block_errors.txt` (create) | Their goldens |
| `crates/core/src/site/blocks.rs` (modify) | One table with owners; `Catalogue`, `install`, `uninstall`, `remove_module_blocks`; the views (`all_blocks`, `builtin_blocks`, `block_def`, `module_block`, `block_errors`, `props_valid`, `block_translatable`, `module_block_catalogue`, `module_block_groups`, `catalogue_groups`); the chrome entries; loses the page props, the page entries of `all_blocks`, the page groups, `IMG` and the catalogue's tests |
| `crates/core/src/site/fixtures.json` (modify) | Keeps only `header` and `footer` |
| `crates/core/src/site/page.rs`, `node.rs`, `chrome.rs`, `mod.rs` (modify) | Read the table's views; `catalogue()` takes the groups from `catalogue_groups()` |
| `crates/core/src/sdk.rs` (modify) | `pub mod catalogue`; the doc line |
| `crates/core/tests/catalogue.rs` (create) | The table's rules; from Task 3 also the catalogue's own tests that left `blocks.rs` |
| `crates/core/Cargo.toml` (modify) | `[dev-dependencies] karb-module-blocks` |
| `crates/core/tests/*.rs` (modify, the ten files Task 4 names) | `karb_module_blocks::install()` before a page is read |
| `crates/modules/blocks/Cargo.toml`, `src/lib.rs`, `src/props.rs`, `src/fixtures.json` (create) | The 17 page block definitions, their props, groups and fixtures; `catalogue()`, `install()` |
| `crates/modules/all/Cargo.toml`, `src/lib.rs` (modify) | The dependency; `install_catalogue()`; `all()` installs first |
| `crates/server/src/app.rs` (modify) | `build_parts` installs first |
| `crates/core/tests/architecture.rs` (modify) | Working room, then the measured limit; `KNOWN_INDUSTRY_TERMS` emptied |
| `KERNEL.md`, `docs/adr/00NN-catalogue-out.md`, `docs/adr/README.md` (modify, create) | The records |

---

### Task 0: Build the base and confirm it is green

No code changes except the working room.

- [x] **Step 1: The worktree.** `git fetch origin`; create `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5a-catalogue` on a new branch `feat/ui-catalogue-out` from `origin/feat/ui-binding-action`; copy `.sid-identity` and `.envrc` from the repo root, run `direnv allow .`, append `ui-stage5a-catalogue<TAB>feat/ui-catalogue-out` to `~/.local/share/karbaft-ops/lanes.tsv`.
- [x] **Step 2: Is this part still needed?** If `crates/modules/blocks` exists on the base, a stage 1b moved the catalogue already (decision U15 (b)): stop, delete nothing, and report to the founder's session that 5a is done; the index's 5b starts from this base. Otherwise go on.
- [x] **Step 3: Confirm the base.** Run: `cargo test -p karb-core --test architecture --test node --test page_change --test definition --test translatable --test theme_scale --test module_blocks && cargo test -p karb-server --test page_snapshots --test scale_snapshots --test binding_snapshots --test language_public --test blocks_catalogue --test module_blocks --test h0_safety`. Expected: all pass without `UPDATE_GOLDEN`. If any does not, stop and report it to the founder's session: it is a fault of the base.
- [x] **Step 4: Prove the dev-dependency cycle builds (decision C5).** Without committing anything: create `crates/modules/blocks/Cargo.toml` (as in Task 3) with a `src/lib.rs` holding only `pub fn install() {}`, add `karb-module-blocks = { path = "../modules/blocks" }` under `[dev-dependencies]` in `crates/core/Cargo.toml`, add `karb_module_blocks::install();` as the first line of one test in `crates/core/tests/site.rs`, and run `cargo test -p karb-core --test site --no-run`. Expected: it compiles. Then undo the two edits by hand, delete the scratch crate (`rm -r /Users/bm/svelte-rust-stack/.worktrees/ui-stage5a-catalogue/crates/modules/blocks`) and confirm `git status` shows nothing (a `Cargo.lock` change, if any, is undone by hand too; never use a blanket `git checkout -- .` or `git restore .`). If it does not compile, write down the error: Tasks 3 and 4 then take decision C5 (b) (see Task 4).
- [x] **Step 5: Read what stage 4 merged** and write down, for the pull request, every difference from what this plan names: the fields of `BlockDef` (stage 4 adds `data: BlockData` with `reads` and `acts`), the fields of `ModuleBlock` (stage 4 removes `load`), the shape `module_block()` returns, `check_module_block`'s checks on `reads` (a module block reads its own module's source), whether a base block's `reads` (posts: `site.posts`) is checked when the block is registered or when a page is saved, and where the server registers `site.posts` relative to `ModuleRegistry::build` (`crates/server/src/posts_source.rs`, which stage 4 creates, and `app.rs`). Where this plan says "the stage 4 fields", it means exactly what you wrote down.
- [x] **Step 6: Record the numbers and make room.** (Done without the working room: the build brief moves the limit in each commit by exactly what that commit changes. B = 30,021, L = 30,026.) Write down `find crates/core/src -name '*.rs' | xargs cat | wc -l` (call it B) and the limit (call it L). Raise `CORE_LINE_BUDGET` by 300 with the comment "Working room for UI primitives stage 5a (the table beside the old catalogue for one commit); Task 5 sets the measured number." Commit: `git commit -am "test(kernel): working room for UI primitives stage 5a (#670)"`.

### Task 1: Freeze the catalogue as it is today

No code changes. Snapshots on the unchanged base, so every later task is judged against them.

**Files:**
- Create: `crates/server/tests/catalogue_snapshots.rs`, `crates/server/tests/fixtures/golden/catalogue.json`, `crates/server/tests/fixtures/golden/block_errors.txt`

**Interfaces:**
- Consumes: `karb_server::app::build_app`, `karb_core::config::Config`, `karb_core::entity::EntityDef`, `karb_core::site::{all_blocks, builtin_blocks, block_def, block_errors, module_block_catalogue, module_block_groups, Page}`, `karb_core::site::blocks::block_translatable`, `karb_core::site::change::PageChangeInput`, the `golden` and `sha256_hex` helpers of `crates/server/tests/page_snapshots.rs:86-104` (copy them; do not share them). The file starts with `#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]` as `page_snapshots.rs` does, so the shop's module block is in the table.

- [x] **Step 1: Write the tests**

```rust
/// Boots a site with every module, so the table is as the server has it.
async fn booted() -> (axum::Router, tempfile::TempDir, karb_server::app::AppState);

#[tokio::test]
async fn the_catalogue_is_unchanged() {
    // After booted():
    // json!({
    //   "page_schema_catalogue": {"x-blocks": .., "x-block-groups": ..}   // from the page schema's
    //        properties.doc, as the dashboard reads it (state.modules.entity("page")),
    //   "change_ops_catalogue": the same two keys from
    //        schemars::schema_for!(PageChangeInput)'s "ops" property (what page__change carries),
    //   "blocks": for each b in all_blocks() then each module block type, in that order:
    //        {"type", "slot": b.slot.name(), "version", "variants": [{"id", "template", "deprecated"}],
    //         "translatable": block_translatable(type) as JSON (null when None),
    //         "fixture": b.fixture()},
    //   "module_groups": module_block_groups()
    // }) pretty-printed; golden("catalogue.json", ..).
}

#[tokio::test]
async fn block_validation_is_unchanged() {
    // After booted(), for each type in all_blocks() then the module types, one line each for:
    //   "<type> fixture <errors>", "<type> empty <errors>", "<type> unknown <errors>"
    // where errors is block_errors(type, value) as "ptr:code,ptr:code" ("-" when empty) and
    // value is the fixture, {} and the fixture plus {"zz_unknown": 1}. For every type whose
    // fixture has a top-level "*_src" key or an "items" list whose first item has one, a fourth
    // line "<type> no_alt <errors>" with that "*_alt" set to " ".
    // golden("block_errors.txt", ..).
}

#[test]
fn every_catalogue_template_is_in_the_default_theme() {
    // For each b in all_blocks() and each v in b.variants: the file
    // CARGO_MANIFEST_DIR/../../themes/default/<v.template> exists.
    // (Module templates are checked at boot by check_module_block; not here.)
}
```

- [x] **Step 2: Generate on the unchanged base, twice.** `UPDATE_GOLDEN=1 cargo test -p karb-server --test catalogue_snapshots`, then the same without `UPDATE_GOLDEN`. Expected: the second run passes. Open `catalogue.json`: `blocks` has 19 built-in entries (17 page, then `header`, `footer`) and then `shop_products`; `x-block-groups` lists `intro, content, media, trust, contact, chrome, shop`. If the counts differ, the base is not what this plan read (it read 19 built-in types with 39 variants and one module block): write down the real numbers for the pull request and carry on; the snapshot is the truth from here.
- [x] **Step 3: Commit (the snapshots alone)**

```bash
git add crates/server/tests && git commit -m "test(site): snapshots of the block catalogue and its validation, taken before it leaves the kernel (#670)"
```

### Task 2: One table for every block, still filled by the kernel

The kernel keeps declaring its page blocks in this task; only where they are kept changes.

**Files:**
- Modify: `crates/core/src/site/blocks.rs`, `crates/core/src/site/page.rs` (`catalogue()` reads `catalogue_groups()`), `crates/core/src/site/mod.rs` (exports)
- Create: `crates/core/tests/catalogue.rs`

**Interfaces:**
- Produces:

```rust
// crates/core/src/site/blocks.rs

/// Who declared a block. `Base`: the base catalogue (`install`); `Kernel`: the
/// chrome blocks the kernel's `ChromeSettings` reads; `Module(id)`: `ModuleBuilder::block`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner { Base, Kernel, Module(String) }

/// The page blocks every site has, as one declaration.
pub struct Catalogue {
    /// The picker's groups for these blocks, in catalogue order: (id, Persian label).
    pub groups: Vec<(&'static str, &'static str)>,
    /// In catalogue order. `group_label` is not used for these: the group's label comes from `groups`.
    pub blocks: Vec<ModuleBlock>,
}

/// Adds the base catalogue, checked (`check_base_block` on each, then the groups:
/// every block's group is in `groups`, no group id twice, none is "chrome").
/// The same declaration again is a no-op (a process may boot several sites);
/// a different one while one is installed is refused; a type that is a kernel
/// type (`header`, `footer`, `page`, `section`) or a module's is refused.
pub fn install(c: Catalogue) -> anyhow::Result<()>;
/// Removes the base catalogue; returns how many types left. Module and kernel entries stay.
pub fn uninstall() -> usize;
/// Removes one module's blocks; returns how many left (the map's rule: every
/// registry offers install and remove at run time).
pub fn remove_module_blocks(module: &str) -> usize;

/// The base groups, then ("chrome", "سربرگ و پانویس"); module groups are
/// `module_block_groups()`, as today.
pub fn catalogue_groups() -> Vec<(&'static str, &'static str)>;

// Unchanged names, now views of the table:
pub fn all_blocks() -> Vec<&'static BlockDef>;       // Base entries, then Kernel entries (today's order)
pub fn builtin_blocks() -> Vec<&'static BlockDef>;   // Base entries (all Slot::Page)
pub fn block_def(type_: &str) -> Option<&'static BlockDef>;   // Base or Kernel
pub fn module_block(type_: &str) -> /* exactly the stage 4 return type */;
pub fn block_errors(type_: &str, props: &Value) -> Option<Vec<(String, String)>>;
pub fn props_valid(type_: &str, props: &Value) -> Option<bool>;
pub fn block_translatable(type_: &str) -> Option<Translatable>;
pub fn module_block_catalogue() -> Vec<Value>;
pub fn module_block_groups() -> Vec<Value>;
impl BlockDef { pub fn fixture(&self) -> &'static Value; }   // from the table; Value::Null if the type is not in it
```

The table: one `static TABLE: RwLock<Table>` with `struct Table { base_groups: Vec<(&'static str, &'static str)>, entries: Vec<Entry> }` and `struct Entry { owner: Owner, def: &'static BlockDef, group_label: &'static str, fixture: &'static Value, validator: jsonschema::Validator, translatable: Translatable, signature: String /* plus the stage 4 fields as merged */ }`. Definitions and fixtures are leaked (`Box::leak`) when entered, as `register_module_block` does today, so the views return `&'static` and every caller keeps compiling; a removed entry's memory stays leaked (say so in a comment). The `translatable` of an entry is computed when it is entered, which replaces the `OnceLock` cache in `block_translatable` (that cache would be wrong for anything entered after its first call).

The kernel's own entries:
- `fn kernel_entries()` enters `header` and `footer` (`Owner::Kernel`) on first use of the table (a `std::sync::Once`), with their fixtures from `crates/core/src/site/fixtures.json`.
- **For this task only**, the same `Once` also calls `install(kernel_page_catalogue())`, where `kernel_page_catalogue()` builds a `Catalogue` from today's 17 page `BlockDef`s, today's five page groups and their fixtures. Task 3 deletes this call and the function.

`check_base_block(b: &ModuleBlock, groups: &[(&str, &str)]) -> anyhow::Result<()>`: the type is `[a-z0-9_]+`; `b.def.slot == Slot::Page`; the group is in `groups`; at least one variant; every variant's template starts with `blocks/`; the schema compiles (`jsonschema::validator_for`); `crate::definition::ensure_schema("base", type, schema)`; the fixture is valid against the schema; plus whatever stage 4 merged for a block's `data` (Task 0 Step 5). `check_module_block` keeps its checks and refuses a type the table holds for any other owner (it reads `all_blocks()` today; it reads the table now).

`page.rs`: `catalogue()` builds `x-block-groups` from `catalogue_groups()` then `module_block_groups()`, instead of `GROUPS` then `module_block_groups()`; `x-blocks` from `builtin_blocks()` then `module_block_catalogue()`, as today. `GROUPS` stays exported in this task (Task 3 removes it).

- [x] **Step 1: Write the failing tests** in `crates/core/tests/catalogue.rs`. The table is process-wide and the tests of one file run on threads of one process: guard every test with `static LOCK: std::sync::Mutex<()>` and restore the table at the end of each test (re-install what you removed).

```rust
#[test] fn the_kernel_fills_the_table_once() {
    // all_blocks() lists today's 19 types in today's order; calling it twice gives the same list;
    // builtin_blocks() is the first 17; block_def("header").unwrap().slot == Slot::Header
}
#[test] fn installing_the_same_catalogue_twice_is_a_no_op() {
    // install(kernel_like()) where kernel_like() rebuilds the same 17 blocks from all_blocks()
    // (definition, fixture, groups from catalogue_groups() minus "chrome"): Ok, and all_blocks() is unchanged
}
#[test] fn a_catalogue_declared_differently_is_refused() {
    // the same catalogue with one label changed: Err naming the type
}
#[test] fn a_catalogue_type_may_not_shadow_a_kernel_type() {
    // after uninstall(): a catalogue with a block typed "header", then one typed "section",
    // then one typed "page": each Err; then re-install the original
}
#[test] fn a_base_block_needs_a_blocks_template_and_a_known_group() {
    // a block whose variant template is "x/hero.html": Err; one whose group is "nope": Err
}
#[test] fn uninstall_removes_the_base_and_keeps_the_rest() {
    // register a module block (through ModuleRegistry::build with a test module, as
    // crates/core/tests/module_blocks.rs does); uninstall() == 17; all_blocks() == [header, footer];
    // module_block("<module>_note") is Some; block_errors("hero", ..) is None; re-install
}
#[test] fn remove_module_blocks_removes_only_that_module() { /* .. */ }
#[test] fn a_page_naming_a_removed_type_is_refused() {
    // after uninstall(): Page::check of a page with a "hero" block gives ("/doc/sections/0/blocks/0/type",
    // "block.unknown"); re-install; the same page passes
}
```

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-core --test catalogue`. Expected: does not compile (`install`, `uninstall`, `Owner` not found).
- [x] **Step 3: Implement.** Replace `MODULE_BLOCKS`, `fixtures()`, `validators()` and the `OnceLock` of `all_blocks()` with the table. `block_errors` looks the entry up by type (any owner) and keeps `missing_alt` unchanged. `module_block_catalogue` and `module_block_groups` read `Owner::Module` entries in insertion order. Keep every doc comment that still holds; rewrite the one on `MODULE_BLOCKS` ("Process-wide and append-only ...") for the table: process-wide because `Page::check` is static; install and remove exist for a later loadable module; one process serves one database (ADR 0020).
- [x] **Step 4: Run them and see them pass, and nothing else move.** `cargo test -p karb-core --test catalogue --test module_blocks --test site --test definition --test translatable --test theme_scale --test node --test page_change --lib site && cargo test -p karb-server --test catalogue_snapshots --test page_snapshots --test scale_snapshots --test binding_snapshots --test language_public --test blocks_catalogue --test module_blocks`. Expected: all pass; every golden unchanged (`schemas.json` and `catalogue.json` above all: the groups' order is the first thing to check if they differ).
- [x] **Step 5: Commit**

```bash
git add crates/core && git commit -m "refactor(site): one table for every block, with an owner per entry (#670)"
```

### Task 3: The page blocks move into `crates/modules/blocks`

**Files:**
- Create: `crates/modules/blocks/Cargo.toml`, `crates/modules/blocks/src/lib.rs`, `crates/modules/blocks/src/props.rs`, `crates/modules/blocks/src/fixtures.json`, `crates/server/tests/catalogue_install.rs`
- Modify: `crates/core/tests/catalogue.rs` (the moved tests), `crates/core/src/site/blocks.rs` (loses the 17 page props structs from `HeroProps` to `PostsProps` with their helpers `default_submit`, `default_booking_submit`, `default_count`; the 17 page entries of `all_blocks`; `kernel_page_catalogue` and its call; the five page groups of `GROUPS`; `IMG`; the in-file tests that name a page type), `crates/core/src/site/fixtures.json` (only `header` and `footer` stay), `crates/core/src/site/mod.rs` (`GROUPS` no longer exported), `crates/core/src/sdk.rs`, `crates/modules/all/Cargo.toml`, `crates/modules/all/src/lib.rs`, `crates/server/src/app.rs`, `crates/core/Cargo.toml` (the dev-dependency of Task 4, added now for `crates/core/tests/catalogue.rs`)

**Interfaces:**
- Produces:

```rust
// crates/core/src/sdk.rs
/// The base block catalogue: the page blocks every site has (`crates/modules/blocks`).
/// Installed once at boot; a module adds its own blocks with `ModuleBuilder::block`.
pub mod catalogue {
    pub use crate::site::blocks::{Catalogue, install, uninstall};
}
// (BlockDef, ModuleBlock, Slot, Variant are already exported; keep them.)

// crates/modules/blocks/src/lib.rs
//! The base block catalogue: the seventeen page blocks every site has, as data
//! the kernel checks at install (UI primitives stage 5a, #670). The templates
//! are the theme's (`themes/default/blocks/`); this crate only describes them.
pub fn catalogue() -> karb_core::sdk::catalogue::Catalogue;
/// Installs `catalogue()`; a no-op when it is already installed. Panics with the
/// kernel's message if the catalogue fails its checks (a build that ships a bad
/// catalogue must not start).
pub fn install();

// crates/modules/all/src/lib.rs
/// The base catalogue, installed before any module registers its blocks.
pub fn install_catalogue() { karb_module_blocks::install() }
pub fn all() -> Vec<Box<dyn Module>> { install_catalogue(); /* as today */ }
```

`crates/modules/blocks/Cargo.toml`: package `karb-module-blocks`, `license.workspace = true` (decision C4: the licence does not change in this move), the workspace's `edition`, `version`, `authors`, `homepage`, `repository`; dependencies `karb-core = { path = "../../core" }`, `schemars = "1"`, `serde` (as `crates/modules/faq/Cargo.toml` writes it), `serde_json` (the workspace's version). `crates/modules/all/Cargo.toml`: `karb-module-blocks = { path = "../blocks" }`, not optional (the production build is `--no-default-features --features leads`).

The move, character for character:
- `src/props.rs`: the 17 props structs and their item structs, `HREF` (copied: the kernel keeps its own for `HeaderProps`), `IMG`, the three default functions. `ENAMAD_*` stay in the kernel (only the footer uses them).
- `src/lib.rs`: a `variants!` macro (copied from the kernel's, which stays for the chrome entries), `schema_of`, the five page groups, `catalogue()` building `ModuleBlock { def: BlockDef { .. }, group_label: "", fixture, /* stage 4 fields */ }` for each of the 17 types with every label, hint, description, icon, group, variant, slot and version exactly as in `all_blocks()`, in the same order.
- `src/fixtures.json`: the 17 page entries of `crates/core/src/site/fixtures.json`, unchanged.
- The kernel's in-file tests that name page types (`every_block_has_variants_fixture_and_a_known_group`, `every_block_and_layout_has_a_persian_hint`, `image_needs_alt_text`, `variant_lookup`) move, unchanged in what they assert, into the kernel's integration test `crates/core/tests/catalogue.rs` (Task 2's file), each calling `karb_module_blocks::install()` first. They do not go into the crate's own `tests/`: `sdk_boundary` scans every `.rs` file under `crates/modules` except `target` (`rust_files` in `crates/core/tests/sdk_boundary.rs`), tests included, and these tests read `builtin_blocks`, `block_def` and `block_errors`, which the SDK does not export. Keep `page_catalogue_excludes_chrome` in the kernel's in-file tests, reduced to the chrome half. If decision C5 fell to (b), they go into `crates/modules/blocks/tests/catalogue.rs` instead, and `sdk::catalogue` also exports the read views they need (`builtin_blocks`, `block_def`, `block_errors`), which a module author can use too; say so in the pull request.

`crates/server/src/app.rs`: the first line of `build_parts` calls `karb_modules::install_catalogue()`, so `build_app`, `build_app_with` and every test that builds an app have the catalogue before `ModuleRegistry::build`. The CLI paths in `crates/server/src/main.rs` all call `karb_modules::all()`, which installs it.

Every server test that reads `builtin_blocks()` or `all_blocks()` before building an app (search `crates/server/tests` for both names and read each use) calls `karb_modules::install_catalogue()` first; otherwise the list is empty and the test may pass on nothing. `page_snapshots.rs` and `scale_snapshots.rs` build the app first (checked on the 3a base): confirm it on yours.

- [x] **Step 1: Write the failing tests**

```rust
// crates/core/tests/catalogue.rs (besides the moved tests; under the file's LOCK)
#[test] fn the_crate_installs_what_the_kernel_had() {
    // karb_module_blocks::install(); builtin_blocks() has 17 types in this order:
    // hero, text, cards, image_text, image, gallery, services, team, testimonials, faq,
    // hours, contact, actions, before_after, posts, form, booking; 35 variants in all;
    // catalogue_groups() == [intro, content, media, trust, contact, chrome] with today's labels
}
#[test] fn install_twice_is_a_no_op() { /* install(); install(); builtin_blocks().len() == 17 */ }

// crates/server/tests/catalogue_install.rs (create; alone in its binary, because it empties the
// process-wide table, which would break any test running beside it)
#[tokio::test] async fn the_server_installs_the_catalogue_before_any_page_is_read() {
    // karb_core::site::blocks::uninstall(); then build_app(..): builtin_blocks().len() == 17 and a
    // page with a hero block is created through POST /v1/entities/page with 201.
}
```

In Task 2, `crates/core/tests/catalogue.rs` relied on the kernel filling the table itself; from this task on, each of its tests calls `karb_module_blocks::install()` first (Task 4 adds the dev-dependency; do Task 4 Step 2 for this file now), and `the_kernel_fills_the_table_once` becomes `the_kernel_fills_only_the_chrome`: under the lock, `uninstall()`, then `all_blocks()` lists exactly `header`, `footer`, then `install()` again.

- [x] **Step 2: Run them and see them fail.** `cargo test -p karb-server --test catalogue_install`. Expected: does not compile (`karb_modules::install_catalogue` not found).
- [x] **Step 3: Implement**, then delete the moved code from the kernel and the `kernel_page_catalogue` call.
- [x] **Step 4: Run them and see them pass, and nothing else move.** `cargo test -p karb-module-blocks && cargo test -p karb-core --test catalogue --test sdk_boundary --test architecture --lib && cargo test -p karb-server --test catalogue_install --test catalogue_snapshots --test page_snapshots --test scale_snapshots --test binding_snapshots --test language_public --test blocks_catalogue --test module_blocks --test public_site --test forms --test booking_flow --test demo_packs --test cli`. Expected: all pass; every golden unchanged. The kernel's integration tests (`cargo test -p karb-core` beyond the three named) fail here with `block.unknown`: Task 4 fixes them. Do not commit a red kernel suite as the end of the part, but this intermediate commit may carry them red if the message says so; better, do Task 4 before committing if the two fit in one sitting.
- [x] **Step 5: Commit**

```bash
git add crates themes Cargo.lock && git commit -m "refactor(site): the seventeen page blocks move into crates/modules/blocks and install through the SDK (#670)"
```

### Task 4: The kernel's tests read the installed catalogue

**Files:**
- Modify (the dev-dependency `karb-module-blocks = { path = "../modules/blocks" }` in `crates/core/Cargo.toml` is already there from Task 3) these test files, each where it first checks, renders, lists or translates a page: `crates/core/tests/agent_turn.rs`, `changeset.rs`, `changeset_theme.rs`, `definition.rs`, `node.rs`, `page_change.rs`, `site.rs`, `site_edit.rs`, `translatable.rs`, `translation.rs`, `module_blocks.rs` (only if a test there asserts the built-in part of `x-blocks`), and any other file the full run names

The edit in each: `karb_module_blocks::install();` as the first line of the file's setup helper (`setup`, `boot`, or the helper each file has) and of every `#[test]` that has no helper. Nothing else changes in these files: no assertion is edited, added or removed. If decision C5 fell to (b) in Task 0 Step 4, move instead each test function that needs the catalogue, unchanged, into `crates/modules/blocks/tests/kernel_<file>.rs`, and say so in the pull request.

- [x] **Step 1: Run the whole kernel suite and list what fails.** `cargo test -p karb-core 2>&1 | grep -E "^test .* FAILED|panicked"`. Expected: failures in the files above, each `block.unknown` or an empty catalogue.
- [x] **Step 2: Add the line, file by file**, rerunning each file (`cargo test -p karb-core --test <file>`) until it passes.
- [x] **Step 3: Run everything once more.** `cargo test -p karb-core && cargo test -p karb-module-blocks && cargo test -p karb-server --test catalogue_snapshots --test page_snapshots --test scale_snapshots --test binding_snapshots --test language_public --test changesets_api --test agent_api`. Expected: all pass; every golden unchanged.
- [x] **Step 4: Commit**

```bash
git add crates && git commit -m "test(kernel): the kernel's tests read the block catalogue the crate installs (#670)"
```

### Task 5: Records and the measured limit; the draft pull request

**Files:**
- Modify: `crates/core/tests/architecture.rs`, `KERNEL.md`, `docs/adr/README.md`, `crates/core/src/sdk.rs` (the module doc at the top: one paragraph "# The base catalogue")
- Create: `docs/adr/00NN-catalogue-out.md` (check the next free number first: `ls /Users/bm/svelte-rust-stack/.worktrees/ui-stage5a-catalogue/docs/adr`, the same on `origin/dev`, and `git ls-tree -r --name-only origin/<branch> -- docs/adr` for every `origin/feat/ui-*` branch; 0032 to 0035 are taken on the 3a base and stage 4 takes one more)

- [ ] **Step 1: Empty `KNOWN_INDUSTRY_TERMS`.** The two exceptions (`site/blocks.rs`, "clinic" and "patient") were the catalogue's descriptions. Set it to `&[]` and run `cargo test -p karb-core --test architecture f21`. Expected: passes. If a term is still found in `site/blocks.rs`, a page description stayed behind: move it.
- [ ] **Step 2: Set the limit to what this part changed.** Count `find crates/core/src -name '*.rs' | xargs cat | wc -l` on this branch (call it A). Set `CORE_LINE_BUDGET` to L + (A − B), using L and B from Task 0 Step 6 (a lower number than L). Replace the working-room comment with: "Lowered to N by the block catalogue leaving the kernel (UI primitives stage 5a, `core-change`, #670): about M lines (B before, A after); the seventeen page blocks are in crates/modules/blocks." Run `cargo test -p karb-core --test architecture`.
- [ ] **Step 3: Measure what left.** Count the Rust lines of `crates/modules/blocks/src` (call it C). C is the catalogue that left; B − A is smaller by the table code Task 2 added. Both numbers go in the pull request and in the index's line table (a documents change after merge, not in this pull request).
- [ ] **Step 4: Write the ADR.** Decision: the kernel keeps the block contract (types, one table with owners, checks, page validation, the catalogue written into the page schema); the base catalogue (17 page blocks: descriptions, props schemas, variants, fixtures, groups) is a crate installed at boot through `sdk::catalogue::install`, not a module, because it can never be switched off (C2); the header and footer stay in the kernel until the chrome becomes nodes (C3); the crate keeps the moved code's licence, AGPL-3.0-only (C4; whether it becomes Apache-2.0 like the other module crates is the founder's decision alone). Consequences: a new block type or variant is no longer a kernel change; the table is process-wide (one process serves one database, ADR 0020); `install`, `uninstall` and `remove_module_blocks` exist for a later loadable module; the templates stay in the theme; stage 5's layout primitives and compositions are born in the crate.
- [ ] **Step 5: Ledger.** `KERNEL.md`: under the row for the site model or the block contract (search "block"), note "the base catalogue lives in `crates/modules/blocks` (ADR 00NN, #670); the kernel keeps the contract". If no such row exists, add none and say so in the pull request.
- [ ] **Step 6: Run the kernel's own checks and the whole set once.** `cargo test -p karb-core && cargo test -p karb-module-blocks && cargo test -p karb-module-shop && cargo test -p karb-server --test catalogue_snapshots --test page_snapshots --test scale_snapshots --test binding_snapshots --test language_public --test blocks_catalogue --test module_blocks --test h0_safety --test demo_packs`. Expected: all pass.
- [ ] **Step 7: Commit, push, open the draft**

```bash
git add docs KERNEL.md crates
git commit -m "docs: ADR for the catalogue leaving the kernel; kernel limit lowered to the measured size (#670)"
git push -u origin feat/ui-catalogue-out
gh pr create --draft --base feat/ui-binding-action --head feat/ui-catalogue-out --title "refactor(site): the block catalogue leaves the kernel (UI primitives stage 5a) (#670)" --body-file <file under .claude-drafts/>
```

The body follows `.github/pull_request_template.md`: what and why (the RFC's §5.1, the map's U15), `Part of #670`, the box (engine), how it was checked (each test binary run and its result; B, A, L, the new limit and C; that no golden was refreshed; the differences from this plan found in Task 0 Step 5; whether C5 was (a) or (b)), that it stacks on stage 4, that the crate's licence is decision C4 for the founder, and that it waits for the `core-change` label and the order of U12. Report the number with a description in parentheses.

---

## Back-out

Revert the pull request. No stored row, template or type name changed, so a binary from before it reads every site exactly as this one does. The only thing to undo outside the code is the ledger row, which the revert carries.

## What is not hidden

- The kernel's integration tests now depend on a module crate for their fixtures of the catalogue. That is a dev-dependency only; the kernel's library does not depend on it, and `sdk_boundary` still holds for the crate.
- The table is process-wide. In one test process, `uninstall` affects every test of that file; the tests of Task 2 hold a lock for that reason. In production one process serves one database (ADR 0020).
- Removed entries stay leaked in memory (definitions and fixtures are `&'static`). Removal happens at most a handful of times per process.
- The moved descriptions keep their licence, AGPL-3.0-only (C4). Every other module crate is Apache-2.0; making this one Apache-2.0 is a relicensing and is the founder's decision alone, taken after this part by one line in `Cargo.toml`.
- The line numbers in this plan are those of the stage 3a base (`feat/ui-scale`); stage 4 moves them. Names were checked; positions will differ.

## How this part was checked

Read on `feat/ui-scale` (stage 3a, `59f3c175`, kernel 28,576 lines against a limit of 28,581), with the stage 4 plan for what it adds: `crates/core/src/site/blocks.rs` (1,165 lines: `Variant`, `Slot`, `BlockDef`, `BlockDef::definition`, `describe`, `BlockLoader`, `ModuleBlock`, `ModuleEntry`, `MODULE_BLOCKS`, `check_module_block`, `register_module_block`, `module_block_catalogue`, `module_block_groups`, `module_block`, `block_translatable` with its `OnceLock`, `GROUPS`, `HREF`, `IMG`, `ENAMAD_ID`, `ENAMAD_CODE`, the props structs from line 302 to 665, `HeaderProps`, `FooterProps`, `variants!`, `all_blocks` with 19 entries from line 710, `builtin_blocks`, `block_def`, `fixtures`, `validators`, `block_errors`, `missing_alt`, `props_valid`, five in-file tests); `crates/core/src/site/fixtures.json` (113 lines, read only by `fixtures()`); `page.rs` (`catalogue`, `with_catalogue`, `refresh_catalogue`, `Page::check`); `node.rs` (`page_accepts` reads `builtin_blocks` and `module_block`); `chrome.rs` (`header_block`, `footer_block`, `check` with `block_def(..).expect`); `site/mod.rs` exports; `sdk.rs` exports; `module.rs` (`ModuleBuilder::block`, the registry's boot loop calling `check_module_block`, `register_module_block`, `refresh_catalogue`); `crates/modules/all/src/lib.rs` and `Cargo.toml`; `crates/server/src/app.rs` (`build_app`, `build_app_with`, `build_parts`); `crates/server/src/main.rs` (five calls of `karb_modules::all()`); `crates/core/tests/architecture.rs` (`f20`, `f21` with `KNOWN_INDUSTRY_TERMS`, `f22` with `ALLOWED_MODULE_EDGES`); `crates/core/tests/sdk_boundary.rs`; the tests that read the catalogue (`grep` for `builtin_blocks`, `all_blocks`, `block_def`, `block_errors`, `block_translatable` and built-in type names in `crates/core/tests`: ten files; none in `crates/modules/*/tests`); `crates/server/tests/page_snapshots.rs` and `scale_snapshots.rs` (both build the app before reading `builtin_blocks`).

Measured on that base: the catalogue part of `blocks.rs` is about 690 lines (page props 365, page entries 256, the catalogue's in-file tests about 60, page groups 5, `IMG` 3); stage 4 adds about 25 lines to `blocks.rs`, part of which moves too.

Not determined: stage 4's merged shape of `BlockDef`, `ModuleBlock` and `module_block()` (Task 0 Step 5); whether `sdk_boundary` scans a module crate's `tests/` directory (Task 3); whether Cargo builds the dev-dependency cycle on this workspace (Task 0 Step 4); the next free ADR number at the time.
