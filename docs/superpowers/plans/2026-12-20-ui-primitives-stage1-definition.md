# UI Primitives Stage 1: Definition Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The description of a type becomes a kernel primitive: one checked table of `x-` keywords, one `Definition` record that describes a page block and a record type alike, a version on each, and the keyword `x-translatable` in place of the side table `SPECS`.

**Architecture:** A new kernel file, `crates/core/src/definition.rs`, holds the vocabulary (`VOCABULARY`, `WIDGETS`), a pure check over a JSON Schema (`check_schema`), the derivation of translatable fields from a schema (`translatable`) and the `Definition` record with its one serializer. `BlockDef` and `EntityDef` each produce a `Definition`. The module registry refuses to boot a module whose block or record schema breaks the vocabulary. Nothing new is stored; no stored data changes.

**Tech Stack:** Rust 2024, schemars 1, serde_json (no `preserve_order`: object keys are sorted), jsonschema. No new dependency.

**Spec:** `docs/superpowers/plans/2026-12-20-ui-primitives.md` (primitive 1, Definition), with `docs/superpowers/specs/2026-12-20-ui-descriptor-design.md` §5.1 and §5.4 and `KERNEL.md`.
**Status:** approved to build (the founder, 2026-12-20: "go till the end"); U1, U2 and U16 stand at their defaults. Under U12 the pull request is opened as a draft and marked ready only after the AI program's stage 1 has merged, or when he says so. **Issue:** #670 (UI primitives program).

## Global Constraints

- This is a kernel change: one pull request for the whole stage, with the founder's `core-change` label. Never add the label yourself. Build it now. Under decision U12's default the pull request is opened as a draft; it is marked ready after the AI program's stage 1 pull request has merged, or when the founder says so.
- The kernel line limit (`CORE_LINE_BUDGET` in `crates/core/tests/architecture.rs`, 27,100 with 27,078 used on 2026-12-20) rises by exactly the lines this stage adds. Task 5 sets the number. Estimate: about +190.
- **Behaviour does not change.** Every public page renders byte-identical (the golden files in `crates/server/tests/fixtures/golden/` pass without `UPDATE_GOLDEN`). Translation output is identical. Served schemas change only by added keys and by one renamed key: a block's `fixture` becomes the list `fixtures`. No migration, no stored data change.
- The vocabulary check is strict at boot (decision U16 default): every schema is compiled into the binary, so a bad keyword fails CI before a binary exists.
- A keyword enters the vocabulary only with a consumer. This stage adds exactly one, `x-translatable`. `x-agent` is added by the AI program's stage 3 (map decision U14); `x-permission`, `x-pattern`, `x-shape` and `x-command` wait for their stages.
- Modules use `karb_core::sdk` only (`crates/core/tests/sdk_boundary.rs`). Modules write keywords inside `#[schemars(extend(...))]` and import nothing new.
- If PR #664 (linked cards, section anchors) has merged when you start, `CardItem` has four more fields. Mark nothing new: the table in Task 3 is the contract, and `image_alt` on a card stays untranslated as it is today. Say so in the pull request as a follow-up.
- Local runs: only the named test binaries, with `export CARGO_BUILD_JOBS=3` and a private `CARGO_TARGET_DIR` inside the worktree; check `df -h /` first and do not cold-build Rust under 60 GB free. CI is the gate for the workspace.
- Plain English in code comments, no em dashes.

## Review Focus

1. **A misspelt keyword stops the boot**, naming the module, the type and the pointer. Tests in Tasks 1 and 2.
2. **The walk reads schemas, not data.** It never descends into the value of an `x-` keyword (the page schema's `x-blocks` holds whole block descriptions) and treats the keys under `properties` and `$defs` as names, not keywords. Tests in Task 1.
3. **Translation is unchanged.** The derived fields equal the old `SPECS` table, in order. Test in Task 3, plus the golden files of `language_public`.
4. **Readers of the served shape.** The dashboard reads `x-blocks` entries and `/v1/modules` entities; two Playwright specs read a block's fixture. Every reader is updated in Task 4 and nothing is dropped.
5. **The dashboard cannot invent a keyword.** Test in Task 2.

## File Structure

| File | Responsibility |
|---|---|
| `crates/core/src/definition.rs` (create) | `Keyword`, `VOCABULARY`, `WIDGETS`, `check_schema`, `ensure_schema`, `translatable`, `Definition` |
| `crates/core/src/lib.rs` (modify) | `pub mod definition;` |
| `crates/core/src/module.rs` (modify) | The boot check on record schemas; records listed as Definitions |
| `crates/core/src/site/blocks.rs` (modify) | The boot check on module block schemas; `x-translatable` marks; `BlockDef.version`; `Slot::name`; `BlockDef::definition`; `block_translatable` |
| `crates/core/src/site/translatable.rs` (modify) | `SPECS` removed; reads the block's schema |
| `crates/core/src/entity/mod.rs` (modify) | `Entity::VERSION`, `EntityDef.version`, `EntityDef::definition` |
| `crates/core/src/sdk.rs` (modify) | The doc table of keywords replaced by a pointer to `VOCABULARY` |
| `crates/modules/shop/src/block.rs` (modify) | `version: 1` on its `BlockDef` |
| `crates/core/tests/definition.rs`, `crates/server/tests/vocabulary.rs` (create) | The new tests |
| `crates/core/tests/translatable.rs`, `crates/core/tests/module_blocks.rs`, `crates/server/tests/module_blocks.rs` (modify) | The golden table; `version` and `fixtures` in fixtures |
| `web/dashboard/e2e-site/catalogue.spec.ts`, `web/dashboard/e2e-site/looks.spec.ts` (modify) | Read `fixtures[0]` |
| `KERNEL.md`, `docs/PRIMITIVES.md`, `docs/adr/` (modify, create) | The records |
| `crates/core/tests/architecture.rs` (modify) | The final limit |

---

### Task 1: The vocabulary and its check

**Files:**
- Create: `crates/core/src/definition.rs`
- Modify: `crates/core/src/lib.rs` (`pub mod definition;`, in alphabetical place after `pub mod db;`), `crates/core/tests/architecture.rs` (`CORE_LINE_BUDGET` to `27_400` for now, or the limit on `dev` plus 300 if the AI stage 1 pull request has already raised it)
- Test: `crates/core/tests/definition.rs` (create)

**Interfaces:**
- Produces:

```rust
/// Where a keyword may appear. Documentation for the table and its JSON
/// export; stage 1 checks names, value types and values, not placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum On { Any, Field, Object, Enum }

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueKind { String, Bool, Integer, Strings, Object, Array }

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Keyword {
    pub name: &'static str,
    pub on: On,
    pub value: ValueKind,
    /// One plain line.
    pub meaning: &'static str,
}

/// Every `x-` keyword a schema served by Karb may carry.
pub const VOCABULARY: &[Keyword];

/// The values `x-widget` may name: the dashboard's `WIDGETS`
/// (`web/dashboard/src/lib/SchemaForm.svelte`), in the same order.
pub const WIDGETS: &[&str] = &[
    "text", "textarea", "datetime", "date", "image", "link", "color", "number",
    "boolean", "select", "markdown", "bale_link", "blocks", "image_file",
];

/// The values `x-type` may name.
pub const TYPES: &[&str] = &[crate::types::PHONE];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeywordError {
    /// JSON pointer of the schema node that carries the keyword.
    pub at: String,
    pub keyword: String,
    /// "keyword.unknown", "keyword.value", "widget.unknown" or "type.unknown".
    pub code: &'static str,
}
impl std::fmt::Display for KeywordError { /* "{code}: {keyword} at {at}" */ }

/// Every keyword problem in `schema`, in walk order. Empty means it passes.
pub fn check_schema(schema: &serde_json::Value) -> Vec<KeywordError>;

/// `check_schema` as a boot error: "module {module}: {type_}: {errors joined by "; "}".
pub fn ensure_schema(module: &str, type_: &str, schema: &serde_json::Value) -> anyhow::Result<()>;
```

`VOCABULARY`, exactly these 19 rows, in this order (the 18 in use on `dev` on 2026-12-20, then the new one):

| name | on | value | meaning |
|---|---|---|---|
| `x-label` | Any | String | Persian label |
| `x-widget` | Field | String | which form widget, one of `WIDGETS` |
| `x-hint` | Field | String | one plain line under the field |
| `x-order` | Object | Strings | the visible fields, in form order |
| `x-labels` | Enum | Strings | Persian label per `enum` value, same order |
| `x-ref` | Field | String | the id of a row of another record type |
| `x-icon` | Object | String | the menu icon of a record's list |
| `x-description` | Object | String | one plain Persian line on what a record holds |
| `x-hidden` | Field | Bool | saved, never shown on the form |
| `x-section` | Object | String | the menu section of a record |
| `x-type` | Field | String | a semantic type the kernel normalizes, one of `TYPES` |
| `x-menu` | Object | Bool | whether a record has a menu entry |
| `x-menu-order` | Object | Integer | the place of a record in its menu section |
| `x-menu-advanced` | Object | Bool | the menu entry sits under "advanced" |
| `x-show-when` | Field | Object | shown only while other fields hold given values |
| `x-blocks` | Field | Array | the block catalogue for a page editor (added by the kernel) |
| `x-block-groups` | Field | Array | the picker's groups for a page editor (added by the kernel) |
| `x-timezone` | Field | String | the site's timezone (added by the server) |
| `x-translatable` | Field | Bool | an owner's text that a translation may replace |

The walk, for a JSON object `node` at pointer `at` (the root is `""`):
1. For each key starting with `x-`: look it up in `VOCABULARY` (else `keyword.unknown`), check the value against its `ValueKind` (else `keyword.value`; `Strings` is an array of strings; `Integer` is `is_i64()`), then for `x-widget` check the value is in `WIDGETS` (else `widget.unknown`) and for `x-type` that it is in `TYPES` (else `type.unknown`). Never descend into the value.
2. `properties`, `$defs`, `definitions`, `patternProperties`: each entry's key is a name; walk its value at `{at}/{key}/{name}` (escape `~` as `~0` and `/` as `~1`).
3. `items`, `additionalProperties`, `not`, `if`, `then`, `else`, `contains`: walk the value when it is an object.
4. `anyOf`, `oneOf`, `allOf`, `prefixItems`: walk each element that is an object.
5. Nothing else is walked (`enum`, `const`, `default`, `examples`, `required` and the rest are data).

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn every_keyword_is_listed_once_and_starts_with_x() { /* 19 rows; names unique; each starts with "x-" */ }
#[test] fn a_known_keyword_with_the_right_value_passes() {
    // json!({"type":"object","x-order":["a"],"properties":{"a":{"type":"string","x-label":"الف","x-widget":"text"}}}) -> []
}
#[test] fn a_misspelt_keyword_is_refused_with_its_pointer() {
    // {"properties":{"title":{"x-lable":"عنوان"}}} -> [KeywordError { at: "/properties/title", keyword: "x-lable", code: "keyword.unknown" }]
}
#[test] fn a_wrong_value_type_is_refused() {
    // x-hidden: "yes" -> keyword.value; x-order: "a" -> keyword.value; x-menu-order: 1.5 -> keyword.value
}
#[test] fn an_unknown_widget_is_refused() { /* x-widget: "slider" -> widget.unknown */ }
#[test] fn an_unknown_semantic_type_is_refused() { /* x-type: "email" -> type.unknown; x-type: "phone" passes */ }
#[test] fn the_walk_reaches_defs_items_and_any_of() {
    // a bad keyword under $defs/Item/properties/x, under items, and under anyOf/1 -> three errors with those pointers
}
#[test] fn the_walk_never_descends_into_a_keyword_value() {
    // {"x-blocks":[{"schema":{"properties":{"t":{"x-bogus":1}}}}]} -> []
}
#[test] fn a_property_named_like_a_keyword_is_a_name() {
    // {"properties":{"x-foo":{"type":"string"}}} -> []; and enum/default values starting with "x-" are data
}
#[test] fn a_pointer_escapes_slash_and_tilde() { /* property "a/b~c" -> at "/properties/a~1b~0c" */ }
#[test] fn ensure_schema_names_the_module_the_type_and_the_pointer() {
    // Err text contains "module m1", "thing", "x-lable" and "/properties/title"
}
```

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p karb-core --test definition`
Expected: does not compile, `karb_core::definition` not found.

- [ ] **Step 3: Implement** the table, the walk and `ensure_schema`. The module doc comment says what a Definition is in two lines and points to the map.

- [ ] **Step 4: Run them and see them pass**

Run: `cargo test -p karb-core --test definition --test architecture`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates/core && git commit -m "feat(core): the x- vocabulary as one checked table (#670)"
```

### Task 2: Every schema passes, and the dashboard keeps in step

**Files:**
- Modify: `crates/core/src/site/blocks.rs` (`check_module_block`: call `crate::definition::ensure_schema(module, t, &b.def.schema)?` after the schema compiles), `crates/core/src/module.rs` (in `ModuleRegistry::build`, phase 1, right after the `check_module_block` loop: `for def in &builder.entities { crate::definition::ensure_schema(&manifest.id, &def.type_, &def.schema)?; }`), `crates/core/src/sdk.rs` (replace the "Schema extensions" table, lines 15 to 32, with three lines: entity fields carry annotations through `#[schemars(extend(...))]`; the full list is `VOCABULARY` in `crates/core/src/definition.rs`; an unknown keyword, a wrong value or an unknown widget stops the boot)
- Test: `crates/core/tests/definition.rs`, `crates/server/tests/vocabulary.rs` (create)

**Interfaces:**
- Consumes: `check_schema`, `ensure_schema`, `WIDGETS`, `VOCABULARY` (Task 1).
- Produces: no new function. A module with a bad keyword in a block or record schema fails `ModuleRegistry::build` with `ensure_schema`'s message.

- [ ] **Step 1: Write the failing tests**

In `crates/core/tests/definition.rs`, copy the `M`, `boot` and `module` helpers of `crates/core/tests/module_blocks.rs` (lines 13 to 52) and add:

```rust
// A test record with a misspelt keyword:
// #[derive(Serialize, Deserialize, JsonSchema)] struct Bad { #[schemars(extend("x-lable" = "عنوان"))] title: String }
// impl Entity for Bad { TYPE "bad_thing", LABEL, LABEL_PLURAL, TITLE_FIELD "title" }
#[tokio::test] async fn a_record_with_a_misspelt_keyword_stops_the_boot() {
    // boot(vec![module("vb1", |m| m.entity::<Bad>())]) is Err; text contains "vb1", "bad_thing", "x-lable"
}
#[tokio::test] async fn a_block_with_an_unknown_widget_stops_the_boot() {
    // a module block whose schema has {"properties":{"text":{"type":"string","x-widget":"slider"}}}: Err names the block type and "widget.unknown"
}
#[test] fn every_built_in_block_passes_the_vocabulary() {
    // for b in karb_core::site::all_blocks(): check_schema(&b.schema) == []
}
#[test] fn the_dashboard_names_no_keyword_the_kernel_does_not_know() {
    // read ../../web/dashboard/src/lib/types.ts (path from CARGO_MANIFEST_DIR, as tests/settings_form.rs does);
    // every quoted 'x-…' in it is a VOCABULARY name
}
#[test] fn the_dashboard_widgets_are_the_kernel_widgets() {
    // read ../../web/dashboard/src/lib/SchemaForm.svelte; take the line with "const WIDGETS"; the quoted names inside
    // its brackets, in order, == definition::WIDGETS
}
```

In `crates/server/tests/vocabulary.rs`:

```rust
#[tokio::test] async fn every_schema_the_server_serves_passes_the_vocabulary() {
    // let (_app, state) = karb_server::app::build_app(Config::minimal(dir.path())).await.unwrap();
    // for g in state.registry.schemas()["groups"]: check_schema(&g["schema"]) == [] (names the group on failure)
    // for m in state.modules.list(), for e in m["entities"]: check_schema(&e["schema"]) == [] (names the type)
    // for b in karb_core::site::module_block_catalogue(): check_schema(&b["schema"]) == []
}
```

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p karb-core --test definition && cargo test -p karb-server --test vocabulary`
Expected: the two boot tests fail (the boot succeeds); the others pass already or do not compile until `vocabulary.rs` exists. That is fine: they guard the schemas from now on.

- [ ] **Step 3: Implement** the two calls and the `sdk.rs` text. If any schema in the repository fails, fix the schema (not the table), and list each fix in the pull request. None is expected: every keyword and widget value in use was counted on 2026-12-20.

- [ ] **Step 4: Run them and see them pass**

Run: `cargo test -p karb-core --test definition --test module_blocks --test module --test sdk_boundary && cargo test -p karb-server --test vocabulary --test module_blocks --test faq_module`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates/core crates/server/tests/vocabulary.rs && git commit -m "feat(core): a module with an unknown x- keyword does not boot; the dashboard keeps in step (#670)"
```

### Task 3: `x-translatable` replaces `SPECS`

**Files:**
- Modify: `crates/core/src/definition.rs` (`Translatable`, `translatable`), `crates/core/src/site/blocks.rs` (the marks below; `block_translatable`), `crates/core/src/site/translatable.rs` (delete `SPECS`, `Lists` and `spec`; read `block_translatable`)
- Test: `crates/core/tests/definition.rs`, `crates/core/tests/translatable.rs`

**Interfaces:**
- Produces:

```rust
// definition.rs
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Translatable {
    /// Top-level props, in field order.
    pub props: Vec<String>,
    /// `(list prop, item props)`, in field order.
    pub lists: Vec<(String, Vec<String>)>,
}
/// The fields marked `x-translatable: true` in an object schema. Field order:
/// the names in the object's `x-order`, then the other properties by name.
/// A property with `items` is a list; its items follow a local `#/$defs/<name>`
/// reference, and the list counts only when an item field is marked.
pub fn translatable(schema: &serde_json::Value) -> Translatable;

// site/blocks.rs
/// The translatable fields of a block type, built in or from a module;
/// `None` for an unknown type and for a type with no marked field.
pub fn block_translatable(type_: &str) -> Option<Translatable>;
```

Built-in results are computed once (a `OnceLock<BTreeMap<&'static str, Translatable>>` over `all_blocks()`); a module block's result is computed from `module_block(type_)`'s schema on each call (one module block exists today).

The marks: add `"x-translatable" = true` to exactly these fields (this is `SPECS` as on `dev` on 2026-12-20; if `SPECS` differs when you start, `SPECS` wins and the pull request says so):

| Props struct | Top-level fields | List and item struct | Item fields |
|---|---|---|---|
| `HeroProps` | title, subtitle, cta_label, image_alt | | |
| `TextProps` | markdown | | |
| `CardsProps` | title | `items`: `CardItem` | title, body |
| `FormProps` | title, submit_label | | |
| `BookingProps` | title, submit_label | | |
| `ImageTextProps` | title, markdown, image_alt, cta_label | | |
| `ImageProps` | image_alt, caption | | |
| `GalleryProps` | title | `items`: `GalleryItem` | image_alt, caption |
| `ServicesProps` | title, intro, note | `items`: `ServiceItem` | name, description, price |
| `TeamProps` | title | `items`: `TeamMember` | name, role, photo_alt, bio |
| `TestimonialsProps` | title | `items`: `Testimonial` | quote, name, detail |
| `FaqProps` | title | `items`: `FaqEntry` | question, answer |
| `HoursProps` | title, note | `rows`: `HoursRow` | days, hours |
| `ContactProps` | title, address, note | | |
| `ActionsProps` | title, text | `buttons`: `ActionButton` | label |
| `BeforeAfterProps` | title | `items`: `BeforeAfterPair` | before_alt, after_alt, caption |
| `PostsProps` | title | | |

`HeaderProps`, `FooterProps` and the shop's block carry no mark, as today (the chrome is translated through `chrome_fields`).

- [ ] **Step 1: Write the failing tests**

```rust
// crates/core/tests/definition.rs
#[test] fn translatable_follows_x_order_then_names() {
    // object with x-order ["b","a"], properties a, b, c all marked -> props == ["b","a","c"]
}
#[test] fn a_list_counts_only_with_a_marked_item_field() {
    // items -> $defs/Item with one marked field -> lists == [("items", ["t"])]; with none marked -> lists == []
}
#[test] fn unmarked_fields_are_not_translatable() { /* x-translatable absent or false -> not listed */ }

// crates/core/tests/translatable.rs
/// `SPECS` as it stood before this stage, kept here as the contract.
const BEFORE: &[(&str, &[&str], &[(&str, &[&str])])] = &[ /* the 17 rows of translatable.rs:18-36, copied */ ];
#[test] fn the_schema_marks_match_the_table_they_replace() {
    // for each row: block_translatable(type) == Some(Translatable { props, lists }) in the same order;
    // block_translatable("header"), ("footer") and ("nope") are None
}
```

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p karb-core --test definition --test translatable`
Expected: does not compile, `translatable` and `block_translatable` not found.

- [ ] **Step 3: Implement** the derivation, the marks and the switch in `translatable.rs`: `spec(ty)` becomes `block_translatable(ty)`; `page_fields` iterates `t.props` then `t.lists`; `apply_page` iterates `t.lists`; `untranslatable_blocks` keeps a block whose `block_translatable` is `None`. Delete `SPECS`, `Lists` and `spec`.

- [ ] **Step 4: Run them and see them pass**

Run: `cargo test -p karb-core --test definition --test translatable --test translation && cargo test -p karb-server --test language_public --test booking_language`
Expected: all pass, the golden files unchanged.

- [ ] **Step 5: Commit**

```bash
git add crates/core && git commit -m "refactor(site): translatable block text is a schema keyword, not a side table (#670)"
```

### Task 4: One Definition for blocks and records, with a version

**Files:**
- Modify: `crates/core/src/definition.rs` (`Kind`, `VariantInfo`, `Definition`), `crates/core/src/site/blocks.rs` (`BlockDef.version`, `version: 1` on all 19 built-in types, `Slot::name`, `BlockDef::definition`, `describe` and `describe_entry` through it), `crates/core/src/entity/mod.rs` (`Entity::VERSION`, `EntityDef.version`, `EntityDef::definition`), `crates/core/src/module.rs` (`ModuleRegistry::list`: each entity entry is its Definition plus `label_plural` and `title_field`), `crates/modules/shop/src/block.rs` (`version: 1`), `crates/core/tests/module_blocks.rs` and `crates/server/tests/module_blocks.rs` (`version: 1` in their `BlockDef` literals; `crates/core/tests/module_blocks.rs:121` reads `entry["fixtures"][0]`), `web/dashboard/e2e-site/catalogue.spec.ts` and `web/dashboard/e2e-site/looks.spec.ts` (the `Def` type has `fixtures: Record<string, unknown>[]`; props are `d.fixtures[0]`)
- Test: `crates/core/tests/definition.rs`

**Interfaces:**
- Produces:

```rust
// definition.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind { Block, Record }

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct VariantInfo { pub id: String, pub label: String, pub hint: String, pub description: String }

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Definition {
    pub kind: Kind,
    #[serde(rename = "type")]
    pub type_: String,
    pub version: u32,
    pub label: String,
    pub hint: String,
    pub description: String,
    pub icon: Option<String>,
    pub group: Option<String>,
    /// Where a block may go: "page", "header" or "footer". `None` for a record.
    pub region: Option<&'static str>,
    /// JSON Schema plus the vocabulary.
    pub schema: serde_json::Value,
    /// Not deprecated, first is the default. Empty for a record.
    pub variants: Vec<VariantInfo>,
    /// Named holes of a composition (map stage 5). Always empty in this stage.
    pub slots: Vec<String>,
    pub fixtures: Vec<serde_json::Value>,
}
impl Definition { pub fn to_json(&self) -> serde_json::Value; }

// site/blocks.rs
pub struct BlockDef { /* existing fields */ pub version: u32 }
impl Slot { pub fn name(self) -> &'static str; }   // "page" | "header" | "footer"
impl BlockDef { pub fn definition(&self, fixture: &Value) -> Definition; }
// describe() == self.definition(self.fixture()).to_json(); describe_entry(def, fixture) == def.definition(fixture).to_json()

// entity/mod.rs
pub trait Entity { /// The version of this record's Definition. Raise it only with a migration of stored rows;
                   /// the migration hook arrives with the first record that needs one.
                   const VERSION: u32 = 1; /* … */ }
pub struct EntityDef { /* existing fields */ pub version: u32 }
impl EntityDef { pub fn definition(&self) -> Definition; }
// a record: hint "", description = schema "x-description" or "", icon = schema "x-icon",
// group = schema "x-section", region None, variants [], slots [], fixtures []
```

The served JSON of a block entry gains `kind`, `version`, `region` and `slots`, and its `fixture` becomes `fixtures` (a list of one). A `/v1/modules` entity entry keeps `type`, `label`, `label_plural`, `title_field` and `schema` and gains the other Definition keys. Nothing is dropped except `fixture`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test] fn a_block_and_a_record_are_described_by_the_same_keys() {
    // block_def("hero").unwrap().definition(..).to_json() and EntityDef::of::<karb_core::site::Page>("site").definition().to_json()
    // have the same set of top-level keys
}
#[test] fn a_block_definition_carries_its_region_version_variants_and_fixture() {
    // hero: kind "block", version 1, region "page", variants[0].id "centered", fixtures.len() == 1, slots == []
    // header: region "header"
}
#[test] fn a_deprecated_variant_is_not_described() { /* a BlockDef with one deprecated variant: variants has only the others */ }
#[test] fn a_record_definition_reads_its_menu_keywords() {
    // Page: kind "record", version 1, icon Some("file"), description = its x-description, variants == []
}
#[tokio::test] async fn the_module_list_keeps_every_key_the_dashboard_reads() {
    // boot a module with one entity; list()[0]["entities"][0] has type, label, label_plural, title_field, schema, and version == 1
}
```

- [ ] **Step 2: Run them and see them fail**

Run: `cargo test -p karb-core --test definition`
Expected: does not compile, `Definition` not found.

- [ ] **Step 3: Implement.** Add `version: 1` to every `BlockDef` literal (19 in `all_blocks`, one in the shop, one in each of the two test files). Then run `grep -rn '"fixture"\|\.fixture\b' crates web/dashboard/src web/dashboard/e2e web/dashboard/e2e-site` and move every reader of the served `fixture` key to `fixtures[0]`; the two `e2e-site` specs and `crates/core/tests/module_blocks.rs:121` were the only ones on 2026-12-20. `BlockDef::fixture()` (the Rust method) stays.

- [ ] **Step 4: Run them and see them pass**

Run: `cargo test -p karb-core --test definition --test module_blocks --test site --test module && cargo test -p karb-module-shop && cargo test -p karb-server --test module_blocks --test blocks_catalogue --test entities_api --test faq_module --test public --test agent_tools`
Expected: all pass. A test that compares a whole entry gains the new keys in its expected value; never drop a key to make it pass. The Playwright specs are checked by CI (`e2e-site`); do not run Docker e2e locally unless asked, and then only under the lock in the brief's rules.

- [ ] **Step 5: Commit**

```bash
git add crates web/dashboard/e2e-site && git commit -m "feat(core): one Definition describes a block and a record, each with a version (#670)"
```

### Task 5: Records and the line limit

**Files:**
- Create: `docs/adr/00NN-definition-vocabulary.md` (the next free number; the jobs stage of the AI program may take 0031)
- Modify: `KERNEL.md` (a row under Proposed), `docs/PRIMITIVES.md` (row 2), `docs/adr/README.md`, `crates/core/tests/architecture.rs` (the final limit and its comment)

- [ ] **Step 1: Set the limit to what was added.**

Run: `find crates/core/src -name '*.rs' | xargs cat | wc -l` on this branch and on `origin/dev`.
Set `CORE_LINE_BUDGET` to (the limit on `origin/dev`) + (this branch's count − the `origin/dev` count). Add a comment line above it in the style of the others: "Raised to N by the Definition vocabulary and record (UI primitives stage 1, `core-change`): about M lines." Put both counts in the pull request's description.

- [ ] **Step 2: Write the ADR.** Decision: one closed table of `x-` keywords lives in the kernel beside the schemas it checks; a module whose block or record schema carries an unknown keyword, a wrong value type, an unknown widget or an unknown semantic type does not boot; a keyword enters the table only with its consumer; blocks and records are described by one `Definition` record with a version; which text is translatable is a keyword, not a table. Consequences: a misspelt keyword is a CI failure, not a silent text field; the agent-readable field list of the AI program becomes a keyword when that stage comes (map decision U14); merging the registries is not done here; the migration hook arrives with the first version 2.
- [ ] **Step 3: Add the ledger row** in `KERNEL.md` under Proposed: "Definition: one checked table of `x-` keywords; blocks and records described in one format, each with a version", consumers "page blocks (`site`, `shop`) and records (every entity module)", review by 2027-02-18. In `docs/PRIMITIVES.md` row 2 ("Schema registry + SchemaForm"), add to its status: "the `x-` vocabulary is one table checked at boot (#670)".
- [ ] **Step 4: Run the kernel's own checks.**

Run: `cargo test -p karb-core --test architecture --test sdk_boundary --test definition`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add docs KERNEL.md crates/core/tests/architecture.rs && git commit -m "docs: ADR for the Definition vocabulary, ledger row, primitives row 2; kernel limit set to the measured size (#670)"
```

---

## Not in this stage

The catalogue leaving the kernel (map stage 1b or 5, decision U15). One registry for every Definition with install and remove. Definitions for settings groups, module public pages and the dashboard's `CatalogEntry` and `EntityDescription`. The keywords `x-agent`, `x-permission`, `x-pattern`, `x-shape`, `x-command`. Checking where a keyword may appear (`On`) and that `x-order` names existing fields. A migration hook for a Definition at version 2. An endpoint that serves the vocabulary as JSON.
