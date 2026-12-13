# Shop slice 1a: catalogue core Implementation Plan

> **Status: executed, merged in #230.** The checkboxes below were not ticked during execution; the merged PR is the record.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A `shop` module that holds a store's catalogue (categories with attribute sets, products with photos and price) and its purchase requests, usable from the dashboard's generated screens and through commands, proven on a mobile-phone shop's data.

**Architecture:** One compile-time module crate, `crates/modules/shop`, written only against `karb_core::sdk`. Three entities plus three read commands; all rules that need no other row live in `Entity::check`, and the one rule that does (a product's attributes against its category's set) is a pure function exposed through a command. No kernel, server or dashboard source changes: the public pages and the shop's own dashboard screens are separate plans (see "What this plan leaves out").

**Tech Stack:** Rust, `schemars` 1, `serde`, `sqlx` (through the SDK), the SDK test kit (`karb_core::sdk::testkit::TestSite`).

**Spec:** `docs/superpowers/specs/2026-12-12-commerce-design.md` (§5.2 data, §5.6 configuration layer, §6 slice 1). Research: `docs/research/2026-12-13-commerce-platforms-and-goal-layer.md` (§7.1 item 5).

## Global Constraints

- The module imports from `karb_core::sdk` only (`crates/core/tests/sdk_boundary.rs`). No dependency on another module crate (F22).
- No file under `crates/core/src` or `crates/core/migrations` changes: this PR must not need the `core-change` label.
- Entity types are global: every type is prefixed `shop_`. Tables are therefore `shop_shop_category`, `shop_shop_product`, `shop_shop_request`. Every index is named `shop_…` and created `IF NOT EXISTS` through `ModuleBuilder::setup`.
- Money is integer rials in an `i64` field ending `_rial` (ADR 0003, K11). Never toman, never a float.
- Slugs are ASCII: `^[a-z0-9-]{1,60}$`.
- Persian labels (`x-label`, `LABEL`, `LABEL_PLURAL`) on every entity and field; right-to-left needs nothing extra in generated screens.
- Validation codes returned from `check` and from `shop.product.check` are JSON-Schema keywords the dashboard already translates (`web/dashboard/src/lib/messages/index.ts`): `required`, `enum`, `type`, `additionalProperties`, `pattern`, `minItems`, `maxItems`. Do not invent a code where one of these fits.
- A request holds personal data: phone uses `"x-type" = "phone"`, `AUDIT_VALUES` lists no personal field, and the entity has a retention rule.
- Icons come from `design/icons/icons.json`; it has no cart or tag icon. Use `squares` (products), `folder` (categories), `envelope` (requests).
- Crate licence `Apache-2.0`. No file headers.
- Disk is tight on the build machine: build and test in the worktree you were given; do not create another target directory.

## Review Focus

1. **A category's attribute set changes after products exist** (an attribute is added as required, or removed). Expected: existing products still load, list and show; `shop.product.check` reports what is now missing; nothing panics. Test in Task 4.
2. **A product points at a category, then someone tries to delete the category.** Expected: the delete is refused, the product is intact. Test in Task 3.
3. **Two products with the same code or slug**, including a second one created after the first was deleted. Expected: the duplicate is refused with the field named; after a delete the code is free again. Test in Task 3.
4. **Persian and mixed input in attribute values**: Persian digits in a number («۲۵۶»), a choice typed with an Arabic `ي` or `ك`, surrounding spaces. Expected: digits and letter forms are folded before comparing, so the owner is not told a correct value is wrong. Test in Task 2.
5. **A visitor's request form carries extra fields** (`status`, or anything not in the intake list). Expected: they are dropped, the request is stored with `status` = `new`. Test in Task 5.

---

## File structure

| File | Responsibility |
|---|---|
| `crates/modules/shop/Cargo.toml`, `module.toml` | Crate and manifest (`id = "shop"`, label «فروشگاه») |
| `crates/modules/shop/src/lib.rs` | `Shop` module registration; re-exports |
| `crates/modules/shop/src/category.rs` | `Category`, `AttributeDef`, `AttrKind` |
| `crates/modules/shop/src/attributes.rs` | `AttrValue`, `fold`, `validate_attributes` (pure) |
| `crates/modules/shop/src/product.rs` | `Product`, `Photo` |
| `crates/modules/shop/src/request.rs` | `Request`, `RequestStatus`, owner alert |
| `crates/modules/shop/src/catalogue.rs` | Commands `shop.catalogue`, `shop.product`, `shop.product.check` |
| `crates/modules/shop/tests/catalogue.rs` | Categories, products, read commands |
| `crates/modules/shop/tests/requests.rs` | Intake and the owner alert |
| `crates/modules/shop/tests/mobile.rs`, `tests/data/mobile.json` | The mobile-shop data set loads and reads back |
| `crates/modules/all/Cargo.toml`, `src/lib.rs` | The two lines that compile the module in (written by the scaffold) |
| `crates/server/tests/kernel_invariants.rs` | Sample rows and command fixtures for the new types |
| `docs/architecture/SYSTEM_MAP.md` | Regenerated |

---

### Task 1: The module and `shop_category`

**Files:**
- Create: `crates/modules/shop/` via `scripts/new-karb shop`, then replace `src/lib.rs` and delete the generated `tests/shop.rs`
- Create: `crates/modules/shop/src/category.rs`
- Test: `crates/modules/shop/tests/catalogue.rs`

**Interfaces:**
- Produces:
  ```rust
  // src/lib.rs
  pub struct Shop;                      // impl Module; manifest = include_str!("../module.toml")
  pub use category::{AttrKind, AttributeDef, Category};

  // src/category.rs
  pub enum AttrKind { Text, Number, Choice, Boolean }   // serde rename_all = "lowercase"
  pub struct AttributeDef {
      pub key: String,          // ^[a-z][a-z0-9_]{0,30}$
      pub label: String,        // 1..=60
      pub kind: AttrKind,
      pub unit: Option<String>, // max 20, e.g. "گیگابایت"
      pub choices: Vec<String>, // only for Choice; max 50 items
      pub required: bool,
      pub on_site: bool,        // shown on the public product page
      pub varies: bool,         // reserved for variants (next plan); stored, not used
  }
  pub struct Category {
      pub name: String,                 // 1..=80
      pub slug: String,                 // ^[a-z0-9-]{1,60}$, unique
      pub position: i64,                // x-hidden
      pub attributes: Vec<AttributeDef>,// max 30
      pub published: bool,
  }
  // Entity: TYPE "shop_category", LABEL "دسته", LABEL_PLURAL "دسته‌های کالا",
  // TITLE_FIELD "name", x-icon "folder", AUDIT_VALUES = every field.
  ```
- `module.toml`: `id = "shop"`, `label = "فروشگاه"`, `requires = []`, `provides = ["shop"]`.
- `Shop::register` adds `m.entity::<Category>()` and `m.setup(...)` with
  `CREATE UNIQUE INDEX IF NOT EXISTS shop_shop_category_slug_uq ON shop_shop_category (json_extract(data, '$.slug'))`. The store maps a violation of an index named `<table>_<field>_uq` to pointer `/data/slug`, code `slug.taken`.

- [ ] **Step 1: Scaffold.** Run `scripts/new-karb shop` from the repo root. Confirm it added the dependency in `crates/modules/all/Cargo.toml` and the `modules.push` line in `crates/modules/all/src/lib.rs`. Delete `crates/modules/shop/tests/shop.rs`.

- [ ] **Step 2: Write the failing tests** in `tests/catalogue.rs`:

```rust
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json};
use karb_module_shop::Shop;

async fn site() -> Site { Site::new(vec![Box::new(Shop)]).await }

pub fn phone_set() -> Value {
    json!([
        {"key": "brand", "label": "برند", "kind": "choice", "unit": null,
         "choices": ["سامسونگ", "اپل", "شیائومی"], "required": true, "on_site": true, "varies": false},
        {"key": "storage", "label": "حافظه", "kind": "number", "unit": "گیگابایت",
         "choices": [], "required": true, "on_site": true, "varies": true},
        {"key": "colour", "label": "رنگ", "kind": "text", "unit": null,
         "choices": [], "required": false, "on_site": true, "varies": true},
        {"key": "dual_sim", "label": "دو سیم‌کارت", "kind": "boolean", "unit": null,
         "choices": [], "required": false, "on_site": true, "varies": false},
        {"key": "imei_tracked", "label": "ثبت IMEI", "kind": "boolean", "unit": null,
         "choices": [], "required": false, "on_site": false, "varies": false}
    ])
}

async fn phones(s: &Site) -> String {
    s.create("shop_category", json!({"name": "گوشی موبایل", "slug": "phones", "position": 1,
        "attributes": phone_set(), "published": true})).await.unwrap()
}

fn codes(e: CommandError) -> Vec<(String, String)> {
    match e { CommandError::Invalid(f) => f.codes.into_iter().collect(), other => panic!("{other:?}") }
}

#[tokio::test]
async fn a_category_keeps_its_attribute_set() {
    let s = site().await;
    let id = phones(&s).await;
    let row = s.get("shop_category", &id).await.unwrap();
    assert_eq!(row["data"]["attributes"].as_array().unwrap().len(), 5);
    assert_eq!(row["data"]["attributes"][1]["unit"], "گیگابایت");
}

#[tokio::test]
async fn a_second_category_with_the_same_slug_is_refused() {
    let s = site().await;
    phones(&s).await;
    let err = s.create("shop_category", json!({"name": "تکراری", "slug": "phones", "position": 2,
        "attributes": [], "published": true})).await.unwrap_err();
    assert_eq!(codes(err), [("/data/slug".to_owned(), "slug.taken".to_owned())]);
}

#[tokio::test]
async fn an_attribute_set_must_make_sense() {
    let s = site().await;
    let make = |attrs: Value| json!({"name": "x", "slug": "x", "position": 1,
        "attributes": attrs, "published": true});
    let attr = |key: &str, kind: &str, choices: Value| json!({"key": key, "label": "ل", "kind": kind,
        "unit": null, "choices": choices, "required": false, "on_site": true, "varies": false});
    // the same key twice
    let e = s.create("shop_category", make(json!([attr("a", "text", json!([])), attr("a", "text", json!([]))]))).await.unwrap_err();
    assert_eq!(codes(e), [("/data/attributes/1/key".to_owned(), "pattern".to_owned())]);
    // a choice with nothing to choose
    let e = s.create("shop_category", make(json!([attr("a", "choice", json!([]))]))).await.unwrap_err();
    assert_eq!(codes(e), [("/data/attributes/0/choices".to_owned(), "minItems".to_owned())]);
    // choices on something that is not a choice
    let e = s.create("shop_category", make(json!([attr("a", "number", json!(["۱"]))]))).await.unwrap_err();
    assert_eq!(codes(e), [("/data/attributes/0/choices".to_owned(), "maxItems".to_owned())]);
    // a key that is not a plain identifier is caught by the schema
    let e = s.create("shop_category", make(json!([attr("Brand Name", "text", json!([]))]))).await.unwrap_err();
    assert_eq!(codes(e)[0].1, "pattern");
}
```

- [ ] **Step 3: Run them and see them fail.** `cargo test -p karb-module-shop --test catalogue` — expected: does not compile (`Shop` has no `Category`).

- [ ] **Step 4: Implement** `Category`, `AttributeDef`, `AttrKind` and `Entity for Category` with `check` returning: a repeated key → `("/attributes/{i}/key", "pattern")` on the later one; `Choice` with no choices → `("/attributes/{i}/choices", "minItems")`; any other kind with choices → `("/attributes/{i}/choices", "maxItems")`. Register in `Shop::register` with the slug index.

- [ ] **Step 5: Run and see them pass.** `cargo test -p karb-module-shop --test catalogue` — expected: 3 passed.

- [ ] **Step 6: Commit.** `git add crates/modules/shop crates/modules/all && git commit -m "feat(shop): module and categories with attribute sets"`

---

### Task 2: Attribute values against a set (pure)

**Files:**
- Create: `crates/modules/shop/src/attributes.rs` (with its unit tests in a `#[cfg(test)] mod tests`)

**Interfaces:**
- Consumes: `AttributeDef`, `AttrKind` (Task 1).
- Produces:
  ```rust
  pub struct AttrValue { pub key: String, pub value: String }   // key ^[a-z][a-z0-9_]{0,30}$, value 1..=200
  /// Persian/Arabic digits to ASCII, Arabic ي/ك to Persian ی/ک, ZWNJ and outer spaces removed, lowercased.
  pub fn fold(s: &str) -> String;
  /// `(pointer, code)` pairs; pointers are relative to the values list: "/{i}/value" or "/{i}/key",
  /// and "" (the list itself) for a required attribute that is absent.
  pub fn validate_attributes(set: &[AttributeDef], values: &[AttrValue]) -> Vec<(String, String)>;
  ```
- Rules, in this order per value: key not in the set → `("/{i}/key", "additionalProperties")`; the same key given twice → `("/{i}/key", "pattern")` on the later one; `Number` whose folded value does not parse as a decimal number → `("/{i}/value", "type")`; `Boolean` whose folded value is none of `true`, `false`, `بله`, `خیر` → `("/{i}/value", "type")`; `Choice` whose folded value equals no folded choice → `("/{i}/value", "enum")`. Then each required attribute with no value → `("", "required")` once in total.

- [ ] **Step 1: Write the failing unit tests** (in `attributes.rs`, using a five-attribute set equal to `phone_set()` in Task 1):

```rust
#[test] fn a_complete_phone_passes() {
    assert!(validate_attributes(&set(), &vals(&[("brand","سامسونگ"),("storage","256"),("colour","مشکی"),("dual_sim","بله")])).is_empty());
}
#[test] fn persian_digits_and_arabic_letters_are_accepted() {
    // «۲۵۶» is a number; «شيائومي» typed with Arabic ي matches the choice «شیائومی»
    assert!(validate_attributes(&set(), &vals(&[("brand"," شيائومي "),("storage","۲۵۶")])).is_empty());
}
#[test] fn each_fault_names_its_place() {
    let e = validate_attributes(&set(), &vals(&[("brand","نوکیا"),("storage","زیاد"),("dual_sim","شاید"),("weight","۲۰۰"),("brand","اپل")]));
    assert_eq!(e, [("/0/value","enum"),("/1/value","type"),("/2/value","type"),("/3/key","additionalProperties"),("/4/key","pattern")]
        .map(|(p,c)| (p.to_owned(), c.to_owned())));
}
#[test] fn a_missing_required_attribute_is_reported_once() {
    assert_eq!(validate_attributes(&set(), &vals(&[("colour","آبی")])), [(String::new(), "required".to_owned())]);
}
#[test] fn an_empty_set_accepts_no_values_only() {
    assert!(validate_attributes(&[], &[]).is_empty());
    assert_eq!(validate_attributes(&[], &vals(&[("a","b")])), [("/0/key".to_owned(), "additionalProperties".to_owned())]);
}
```

- [ ] **Step 2: Run and see them fail.** `cargo test -p karb-module-shop --lib` — expected: does not compile.
- [ ] **Step 3: Implement** `AttrValue`, `fold`, `validate_attributes`; add `mod attributes; pub use attributes::{AttrValue, fold, validate_attributes};` to `lib.rs`.
- [ ] **Step 4: Run and see them pass.** `cargo test -p karb-module-shop --lib` — expected: 5 passed.
- [ ] **Step 5: Commit.** `git commit -am "feat(shop): attribute values checked against a category's set"`

---

### Task 3: `shop_product`

**Files:**
- Create: `crates/modules/shop/src/product.rs`
- Modify: `crates/modules/shop/src/lib.rs` (register, two unique indexes)
- Test: `crates/modules/shop/tests/catalogue.rs`

**Interfaces:**
- Consumes: `AttrValue` (Task 2), `Category` (Task 1).
- Produces:
  ```rust
  pub struct Photo { pub image: String /* ^[0-9A-Za-z-]{1,64}$, "x-widget" = "image_file" */, pub alt: String /* max 160 */ }
  pub struct Product {
      pub name: String,               // 1..=160
      pub slug: String,               // ^[a-z0-9-]{1,60}$, unique
      pub code: String,               // 1..=40, unique (the shop's own product code)
      pub category: String,           // "x-ref" = "shop_category"
      pub price_rial: i64,            // minimum 0; label "قیمت (ریال)"
      pub in_stock: bool,             // label "موجود است"
      pub photos: Vec<Photo>,         // max 12
      pub description: String,        // max 5000, "x-widget" = "textarea"
      pub attributes: Vec<AttrValue>, // max 30
      pub published: bool,
  }
  // Entity: TYPE "shop_product", LABEL "کالا", LABEL_PLURAL "کالاها", TITLE_FIELD "name",
  // x-icon "squares", AUDIT_VALUES = every field.
  ```
- `check`: a repeated attribute key → `("/attributes/{i}/key", "pattern")`. (Attributes are not checked against the category here: `check` sees one row only. See Task 4.)
- Indexes in `Shop::register`: `shop_shop_product_slug_uq` on `json_extract(data,'$.slug')` and `shop_shop_product_code_uq` on `json_extract(data,'$.code')`.

- [ ] **Step 1: Write the failing tests** (append to `tests/catalogue.rs`):

```rust
fn s24(cat: &str) -> Value {
    json!({"name": "گلکسی S24", "slug": "galaxy-s24", "code": "SM-S921", "category": cat,
        "price_rial": 520_000_000_i64, "in_stock": true, "photos": [], "description": "",
        "attributes": [{"key": "brand", "value": "سامسونگ"}, {"key": "storage", "value": "256"}],
        "published": true})
}

#[tokio::test]
async fn a_product_belongs_to_a_category() {
    let s = site().await;
    let cat = phones(&s).await;
    let id = s.create("shop_product", s24(&cat)).await.unwrap();
    assert_eq!(s.get("shop_product", &id).await.unwrap()["data"]["price_rial"], 520_000_000_i64);
    let mut orphan = s24(&cat); orphan["category"] = json!("no-such-id"); orphan["slug"] = json!("x"); orphan["code"] = json!("x");
    assert_eq!(codes(s.create("shop_product", orphan).await.unwrap_err()), [("/data/category".to_owned(), "ref".to_owned())]);
}

#[tokio::test]
async fn code_and_slug_are_unique_and_freed_by_a_delete() {
    let s = site().await;
    let cat = phones(&s).await;
    let id = s.create("shop_product", s24(&cat)).await.unwrap();
    let mut twin = s24(&cat); twin["slug"] = json!("other");
    assert_eq!(codes(s.create("shop_product", twin).await.unwrap_err()), [("/data/code".to_owned(), "code.taken".to_owned())]);
    let mut twin = s24(&cat); twin["code"] = json!("OTHER");
    assert_eq!(codes(s.create("shop_product", twin).await.unwrap_err()), [("/data/slug".to_owned(), "slug.taken".to_owned())]);
    let version = s.get("shop_product", &id).await.unwrap()["version"].clone();
    s.run("shop_product.delete", json!({"id": id, "version": version})).await.unwrap();
    s.create("shop_product", s24(&cat)).await.unwrap();
}

#[tokio::test]
async fn a_category_in_use_cannot_be_deleted() {
    let s = site().await;
    let cat = phones(&s).await;
    let id = s.create("shop_product", s24(&cat)).await.unwrap();
    let version = s.get("shop_category", &cat).await.unwrap()["version"].clone();
    let err = s.run("shop_category.delete", json!({"id": cat, "version": version})).await.unwrap_err();
    assert!(matches!(err, CommandError::EntityReferenced { count: 1, .. }), "{err:?}");
    assert!(s.get("shop_product", &id).await.is_some());
}

#[tokio::test]
async fn a_price_is_whole_rials_and_never_negative() {
    let s = site().await;
    let cat = phones(&s).await;
    let mut p = s24(&cat); p["price_rial"] = json!(-1);
    assert_eq!(codes(s.create("shop_product", p).await.unwrap_err()), [("/data/price_rial".to_owned(), "minimum".to_owned())]);
    let mut p = s24(&cat); p["price_rial"] = json!(1.5);
    assert_eq!(codes(s.create("shop_product", p).await.unwrap_err())[0].0, "/data/price_rial");
}
```

If `shop_product.delete` takes a different input shape than `{id, version}`, use the shape `crates/modules/crm/tests/crm.rs` uses for a delete.

- [ ] **Step 2: Run and see them fail.** `cargo test -p karb-module-shop --test catalogue` — expected: the four new tests fail to compile or fail with "unknown entity type".
- [ ] **Step 3: Implement** `Product`, `Photo`, `Entity for Product`; register it after `Category` with the two indexes.
- [ ] **Step 4: Run and see them pass.** Expected: 7 passed in `catalogue`.
- [ ] **Step 5: Commit.** `git commit -am "feat(shop): products with price, photos and attributes"`

---

### Task 4: Read commands

**Files:**
- Create: `crates/modules/shop/src/catalogue.rs`
- Modify: `crates/modules/shop/src/lib.rs`
- Test: `crates/modules/shop/tests/catalogue.rs`

**Interfaces:**
- Consumes: everything above; `Db` from the SDK (`m.command_with(|db| …)`), reading `shop_shop_category` and `shop_shop_product` with `json_extract`.
- Produces three commands, all `AUTONOMY = Autonomy::Auto`, `PERMISSION = "shop_product:read"`:
  - **`shop.catalogue`** — input `{category: Option<String> /* slug */, limit: Option<u32> /* default 24, clamped 1..=60 */, after: Option<String> /* slug of the last product seen */}`; output
    `{"categories": [{"slug","name"}], "products": [{"slug","name","code","price_rial","in_stock","photo": Option<String>,"category": slug}], "next": Option<String>}`.
    Only `published` categories and `published` products in published categories. Categories by `position` then `name`; products by `name` then `slug`. `photo` is the first photo's `image`. An unknown or unpublished category slug gives `CommandError::NotFound`.
  - **`shop.product`** — input `{slug: String}`; output the product's `slug, name, code, price_rial, in_stock, description`, `photos: [{image, alt}]`, `category: {slug, name}`, and `attributes: [{key, label, value, unit}]` holding only values whose key is in the category's set with `on_site = true`, in the set's order. Unpublished, or in an unpublished category, or missing → `CommandError::NotFound`.
  - **`shop.product.check`** — input `{category: String /* id */, attributes: Vec<AttrValue>}`; output `{"errors": [{"pointer": "/attributes/2/value", "code": "enum"}]}` (pointers from `validate_attributes`, prefixed `/attributes`; the absent-required case is `/attributes`). Unknown category id → `CommandError::NotFound`.

- [ ] **Step 1: Write the failing tests** (append to `tests/catalogue.rs`):

```rust
#[tokio::test]
async fn the_catalogue_shows_only_what_is_published() {
    let s = site().await;
    let cat = phones(&s).await;
    s.create("shop_product", s24(&cat)).await.unwrap();
    let mut hidden = s24(&cat); hidden["slug"] = json!("hidden"); hidden["code"] = json!("H"); hidden["published"] = json!(false);
    s.create("shop_product", hidden).await.unwrap();
    let draft_cat = s.create("shop_category", json!({"name": "پیش‌نویس", "slug": "draft", "position": 2,
        "attributes": [], "published": false})).await.unwrap();
    s.create("shop_product", json!({"name": "قاب", "slug": "case", "code": "C1", "category": draft_cat,
        "price_rial": 1_000_000, "in_stock": true, "photos": [{"image": "img-1", "alt": "قاب"}],
        "description": "", "attributes": [], "published": true})).await.unwrap();

    let out = s.run("shop.catalogue", json!({})).await.unwrap();
    assert_eq!(out["categories"], json!([{"slug": "phones", "name": "گوشی موبایل"}]));
    assert_eq!(out["products"].as_array().unwrap().len(), 1);
    assert_eq!(out["products"][0], json!({"slug": "galaxy-s24", "name": "گلکسی S24", "code": "SM-S921",
        "price_rial": 520_000_000_i64, "in_stock": true, "photo": null, "category": "phones"}));
    assert_eq!(out["next"], Value::Null);
    assert!(matches!(s.run("shop.catalogue", json!({"category": "draft"})).await, Err(CommandError::NotFound(_))));
}

#[tokio::test]
async fn the_catalogue_pages_through_products() {
    let s = site().await;
    let cat = phones(&s).await;
    for n in 1..=5 {
        let mut p = s24(&cat); p["name"] = json!(format!("گوشی {n}")); p["slug"] = json!(format!("p{n}")); p["code"] = json!(format!("P{n}"));
        s.create("shop_product", p).await.unwrap();
    }
    let first = s.run("shop.catalogue", json!({"limit": 2})).await.unwrap();
    assert_eq!(first["products"].as_array().unwrap().len(), 2);
    let second = s.run("shop.catalogue", json!({"limit": 2, "after": first["next"]})).await.unwrap();
    assert_eq!(second["products"][0]["slug"], "p3");
    assert_eq!(s.run("shop.catalogue", json!({"limit": 500})).await.unwrap()["products"].as_array().unwrap().len(), 5);
}

#[tokio::test]
async fn a_product_page_shows_the_set_attributes_marked_for_the_site() {
    let s = site().await;
    let cat = phones(&s).await;
    let mut p = s24(&cat);
    p["attributes"] = json!([{"key": "imei_tracked", "value": "بله"}, {"key": "storage", "value": "256"},
        {"key": "brand", "value": "سامسونگ"}, {"key": "gone", "value": "x"}]);
    s.create("shop_product", p).await.unwrap();
    let out = s.run("shop.product", json!({"slug": "galaxy-s24"})).await.unwrap();
    // the set's order; `imei_tracked` is not for the site; `gone` is not in the set
    assert_eq!(out["attributes"], json!([
        {"key": "brand", "label": "برند", "value": "سامسونگ", "unit": null},
        {"key": "storage", "label": "حافظه", "value": "256", "unit": "گیگابایت"}]));
    assert_eq!(out["category"], json!({"slug": "phones", "name": "گوشی موبایل"}));
    assert!(matches!(s.run("shop.product", json!({"slug": "nope"})).await, Err(CommandError::NotFound(_))));
}

#[tokio::test]
async fn a_set_that_changed_later_does_not_break_existing_products() {   // Review Focus 1
    let s = site().await;
    let cat = phones(&s).await;
    s.create("shop_product", s24(&cat)).await.unwrap();
    // the owner now requires a warranty and drops `storage` from the set
    let row = s.get("shop_category", &cat).await.unwrap();
    let mut data = row["data"].clone();
    let mut attrs: Vec<Value> = data["attributes"].as_array().unwrap().iter()
        .filter(|a| a["key"] != "storage").cloned().collect();
    attrs.push(json!({"key": "warranty", "label": "گارانتی", "kind": "number", "unit": "ماه",
        "choices": [], "required": true, "on_site": true, "varies": false}));
    data["attributes"] = json!(attrs);
    s.run("shop_category.update", json!({"id": cat, "data": data, "version": row["version"]})).await.unwrap();

    let page = s.run("shop.product", json!({"slug": "galaxy-s24"})).await.unwrap();
    assert_eq!(page["attributes"], json!([{"key": "brand", "label": "برند", "value": "سامسونگ", "unit": null}]));
    assert_eq!(s.run("shop.catalogue", json!({})).await.unwrap()["products"].as_array().unwrap().len(), 1);
    let check = s.run("shop.product.check", json!({"category": cat,
        "attributes": [{"key": "brand", "value": "سامسونگ"}, {"key": "storage", "value": "256"}]})).await.unwrap();
    assert_eq!(check["errors"], json!([{"pointer": "/attributes/1/key", "code": "additionalProperties"},
        {"pointer": "/attributes", "code": "required"}]));
}
```

- [ ] **Step 2: Run and see them fail.** Expected: `unknown command shop.catalogue`.
- [ ] **Step 3: Implement** the three commands and register each with `m.command_with(|db| …)`. Paging: `WHERE (name, slug) > (name_of(after), after)` in the same order; return `next` only when a further row exists.
- [ ] **Step 4: Run and see them pass.** Expected: 11 passed in `catalogue`.
- [ ] **Step 5: Commit.** `git commit -am "feat(shop): read commands for the catalogue, a product page and attribute checks"`

---

### Task 5: `shop_request` (a visitor asks to buy)

**Files:**
- Create: `crates/modules/shop/src/request.rs`
- Modify: `crates/modules/shop/src/lib.rs`
- Test: `crates/modules/shop/tests/requests.rs`

**Interfaces:**
- Produces:
  ```rust
  pub enum RequestStatus { New, Contacted, Done }       // serde lowercase; default New
  pub struct Request {
      pub name: String,            // 1..=80
      pub phone: String,           // "x-type" = "phone"
      pub message: String,         // max 2000, textarea
      pub page: Option<String>,    // the page slug the form was on (the public form handler sends it)
      pub product: Option<String>, // "x-ref" = "shop_product"
      #[serde(default)] pub status: RequestStatus,
  }
  // Entity: TYPE "shop_request", LABEL "درخواست خرید", LABEL_PLURAL "درخواست‌های خرید",
  // TITLE_FIELD "name", x-icon "envelope", "x-section" = "audience",
  // INTAKE_FIELDS = ["name","phone","message","page","product"],
  // RETENTION_DAYS = Some(730)  (the same as a lead),
  // AUDIT_VALUES = ["status","product","page"].
  ```
- `on_created` queues an owner alert with the SDK's owner-alert function, exactly as `crates/modules/leads/src/lib.rs:73` does (`notify::owner(tx, ctx, &text)`), with the text
  `"درخواست خرید تازه از {name}"` followed, when a product is set, by ` برای «{product name}»` (the product's `name` read in the same transaction). No phone number and no message text in the alert.
- With `INTAKE_FIELDS` set, the kernel generates `shop_request.intake`; the existing page form block (`props.target = "shop_request"`) can already post to it.

- [ ] **Step 1: Write the failing tests** in `tests/requests.rs` (model the helpers on `crates/modules/leads/tests/leads.rs`):

```rust
#[tokio::test]
async fn a_visitor_request_keeps_only_the_intake_fields() {   // Review Focus 5
    let s = site().await;
    let id = intake(&s, json!({"name": "مریم", "phone": "09121234567", "message": "موجود است؟",
        "page": "contact", "status": "done", "admin_note": "x"})).await.unwrap();
    let row = s.get("shop_request", &id).await.unwrap();
    assert_eq!(row["data"]["status"], "new");
    assert!(row["data"].get("admin_note").is_none());
}

#[tokio::test]
async fn a_bad_phone_is_refused() {
    let s = site().await;
    let e = intake(&s, json!({"name": "مریم", "phone": "123", "message": ""})).await.unwrap_err();
    assert_eq!(codes(e), [("/data/phone".to_owned(), "phone".to_owned())]);
}

#[tokio::test]
async fn the_owner_is_told_without_personal_details() {
    let s = site().await;
    let cat = s.create("shop_category", json!({"name": "گوشی", "slug": "phones", "position": 1,
        "attributes": [], "published": true})).await.unwrap();
    let product = s.create("shop_product", json!({"name": "گلکسی S24", "slug": "galaxy-s24", "code": "S24",
        "category": cat, "price_rial": 1, "in_stock": true, "photos": [], "description": "",
        "attributes": [], "published": true})).await.unwrap();
    intake(&s, json!({"name": "مریم", "phone": "09121234567", "message": "راز", "product": product})).await.unwrap();
    assert!(s.outbox().await.is_empty(), "no chat linked: nothing queued");
    s.link_owner_chat("chat-1").await;
    intake(&s, json!({"name": "مریم", "phone": "09121234567", "message": "راز", "product": product})).await.unwrap();
    let out = s.outbox().await;
    assert_eq!(out.len(), 1);
    let text = &out[0].2;
    assert!(text.contains("مریم") && text.contains("گلکسی S24"), "{text}");
    assert!(!text.contains("0912") && !text.contains("راز"), "{text}");
}

#[tokio::test]
async fn a_visitor_cannot_read_or_change_requests() {
    let s = site().await;
    let id = intake(&s, json!({"name": "مریم", "phone": "09121234567", "message": ""})).await.unwrap();
    let e = s.run_as(&s.visitor(), "shop_request.update", json!({"id": id, "data": {}, "version": 1})).await.unwrap_err();
    assert!(matches!(e, CommandError::Forbidden { .. }), "{e:?}");
}
```

Check which tuple position of `s.outbox()` holds the text against `crates/core/src/testkit.rs:173` and adjust `out[0].2`.

- [ ] **Step 2: Run and see them fail.** `cargo test -p karb-module-shop --test requests` — expected: unknown command `shop_request.intake`.
- [ ] **Step 3: Implement** `Request`, `RequestStatus`, `Entity for Request` with the hook; register it last.
- [ ] **Step 4: Run and see them pass.** Expected: 4 passed.
- [ ] **Step 5: Commit.** `git commit -am "feat(shop): purchase requests from visitors, with an owner alert"`

---

### Task 6: The mobile shop's data

**Files:**
- Create: `crates/modules/shop/tests/data/mobile.json`, `crates/modules/shop/tests/mobile.rs`

**Interfaces:**
- `mobile.json`: `{"categories": [ {…Category data…, "key": "phones"} ], "products": [ {…Product data…, "category": "@phones"} ]}`. Three categories: «گوشی موبایل» (`phones`, the set from Task 1 plus `warranty` number «ماه», not required), «لوازم جانبی» (`accessories`: `kind` choice [قاب, شارژر, هندزفری, محافظ صفحه] required; `compatible_with` text), «تعمیرات» (`repairs`: `duration` text «مدت انجام»). Twelve products: six phones across the three brands with 128 and 256 storage, four accessories, two repairs (price 0 allowed: "تماس بگیرید"). Realistic Persian names; codes like `SM-A55-256`; prices in rials; no photos (media ids only exist on a real site).
- The loader in the test replaces `"@key"` in `products[].category` with the created category's id and drops `key` before creating the category. This is the same convention the pack seeder on `feat/appointments` uses, so the file can move into a pack when that lands.

- [ ] **Step 1: Write the failing test** `the_mobile_shop_loads_and_reads_back`: load the file through `shop_category.create` and `shop_product.create`; then assert `shop.catalogue` (limit 60) returns 3 categories and 12 products; `shop.catalogue {category: "phones"}` returns 6; for every product `shop.product.check` with its own category and attributes returns no errors; `shop.product {slug: <first phone>}` lists `storage` with unit «گیگابایت».
- [ ] **Step 2: Run and see it fail** (no data file).
- [ ] **Step 3: Write `mobile.json`.**
- [ ] **Step 4: Run and see it pass.** `cargo test -p karb-module-shop`
- [ ] **Step 5: Commit.** `git add crates/modules/shop/tests && git commit -m "test(shop): a mobile shop's catalogue loads and reads back"`

---

### Task 7: Fit into the whole build

**Files:**
- Modify: `crates/server/tests/kernel_invariants.rs` (`sample()`, a `shop_parents` helper beside `crm_parents`, and `prepare()` fixtures for the three custom commands)
- Modify: `docs/architecture/SYSTEM_MAP.md` (generated)
- Modify, only if a test names it: other fixture lists under `crates/server/tests/` that enumerate entity types, intake entities or commands

- [ ] **Step 1: Run the server suite and read what it asks for.** `cargo test -p karb-server --no-fail-fast 2>&1 | grep -E "FAILED|panicked|no sample"`. Expected: panics naming `shop_category`, `shop_product`, `shop_request` and the three `shop.*` commands.
- [ ] **Step 2: Add fixtures.** `sample()`: valid data for each type with `n` in the slug and code; `shop_product` and `shop_request` point at rows `k1-shop-cat` and `k1-shop-product` written directly by `shop_parents` (as `crm_parents` does for `crm_crm_business`). `prepare()`: inputs for `shop.catalogue` (`{}`), `shop.product` (`{"slug": …}` of a prepared row) and `shop.product.check`. Do not weaken any assertion; if a test's allowlist of intake entities or visitor-reachable commands must grow, add `shop_request` there with a one-line comment saying why.
- [ ] **Step 3: Regenerate the system map.** `KARB_UPDATE_MAP=1 cargo test -p karb-modules --test system_map`
- [ ] **Step 4: Full check.** Each must be clean:
  `cargo fmt --all -- --check`;
  `cargo clippy --workspace --all-targets -- -D warnings`;
  `cargo clippy --workspace --no-default-features --all-targets -- -D warnings`;
  `cargo test -p karb-module-shop`; `cargo test -p karb-core`; `cargo test -p karb-modules`; `cargo test -p karb-server --no-fail-fast`.
- [ ] **Step 5: Confirm the boundary.** `git diff --name-only origin/dev -- crates/core/src crates/core/migrations crates/server/src web/dashboard` prints nothing.
- [ ] **Step 6: Commit.** `git commit -am "test: fixtures and system map for the shop module"`

---

## What this plan leaves out, and why

These are slice 1 in the spec and come as their own plans; each needs something this one must not touch.

1. **Public pages** (`/products`, a product page with schema.org data for Torob, the request form on the product page, products in the sitemap). A module cannot add routes, blocks or templates today; that needs the kernel seam the spec assigns to slice 1, an ADR, and the founder's `core-change` label. The kernel has about 300 lines of its 24,500-line budget left, so the seam must be small. Until then a store can put the existing form block on any page with `target = "shop_request"`.
2. **The shop's own dashboard screens**: a product form that shows the category's attributes as real fields (calling `shop.product.check` before saving), spreadsheet import with preview, and prices shown in toman. Generated screens work meanwhile, with attributes as key/value rows.
3. **Variants** (colour and storage as separate sellable units) and **two-level categories**. `varies` is stored now so no data changes later.
4. **Seeding a new store from a pack.** Packs cannot seed module rows on `dev`; `feat/appointments` adds that. `tests/data/mobile.json` is written in that format.

## Gaps in the SDK found while planning (for the SDK owner)

- `Entity::check` sees one row, and a hook's error is not a field error, so a rule that needs another row (a product against its category's set) cannot reject a save with the field named. This plan uses a check command instead.
- No storage or media in the SDK: a photo id cannot be validated.
- A module's settings group is refused at boot, so the spec's runtime switches have nowhere to live yet.
- A new module is switched on for every site (a module is off only when a capability it requires is missing). After this lands, every site's dashboard shows the shop's three menu entries until the owner or operator runs `modules.set_enabled`. **Founder's call** whether that is acceptable or a default-off mark in the manifest is wanted first (a kernel change).

## As built (2026-12-13): where the code differs from the tasks above

The tasks are kept as written. These changes were made during the build and the review; the code and its tests are the reference.

- **The read commands are `Autonomy::Ask`, not `Auto`.** The safety test F1 (`crates/server/tests/h0_safety.rs`) lets an agent run only `*.intake` on its own; adding the shop's reads to that list is a safety decision, not a fixture. Each read also writes an audit event, as every command must (K1).
- **Catalogue reads are plain functions**, `load_catalogue` and `load_product`, which write nothing. The commands wrap them. Public pages will call the functions directly on a read-only connection.
- **Products are listed newest first** (`created_at`, then `id`), not by name: ordering by name puts پ چ ژ گ after ی. An `after` cursor that names no product is refused instead of restarting at the first page.
- **A choice is an object**, `{"value": "…"}`, not a bare string, so the generated category form can edit the list.
- **Persian number typing is accepted**: `٫` or a `/` between digits as the decimal point, `٬` or `,` between digits as a thousands separator. Only for number attributes.
- **The module is a build feature.** `shop` is on in the default (development and test) features and off in a release build unless asked for (`FEATURES=leads,shop`). A build without it has no shop screens, commands or intake. The deploy gate treats a shop build like a leads build.
- `description` on a product and `message` on a request default to empty, because the dashboard form drops empty strings.

Known limits, for the next plans: the dashboard has no Persian message for a duplicate product code; a product that a request points at cannot be deleted until the request is gone (unpublish it instead); the page form block sends only name, phone, message and page, so a request made through it carries no product.
