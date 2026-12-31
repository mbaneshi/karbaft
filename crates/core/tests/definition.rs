//! The `x-` vocabulary and the Definition record (UI primitives stage 1,
//! `docs/superpowers/plans/2026-12-20-ui-primitives.md`, primitive 1).

use karb_core::command::Commands;
use karb_core::db;
use karb_core::definition::{
    KeywordError, On, VOCABULARY, ValueKind, WIDGETS, check_schema, ensure_schema,
};
use karb_core::entity::Entity;
use karb_core::module::{Capabilities, Module, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::{BlockData, BlockDef, Layout, ModuleBlock, ModuleBuilder, Slot, Variant};
use karb_core::settings::Registry;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;

fn err(at: &str, keyword: &str, code: &'static str) -> KeywordError {
    KeywordError {
        at: at.to_owned(),
        keyword: keyword.to_owned(),
        code,
    }
}

#[test]
fn every_keyword_is_listed_once_and_starts_with_x() {
    assert_eq!(VOCABULARY.len(), 29);
    let mut names: Vec<&str> = VOCABULARY.iter().map(|k| k.name).collect();
    assert!(names.iter().all(|n| n.starts_with("x-")), "{names:?}");
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), VOCABULARY.len(), "a keyword is listed twice");
}

#[test]
fn a_known_keyword_with_the_right_value_passes() {
    let s = json!({"type": "object", "x-order": ["a"], "properties": {
        "a": {"type": "string", "x-label": "الف", "x-widget": "text"}
    }});
    assert_eq!(check_schema(&s), vec![]);
}

#[test]
fn a_misspelt_keyword_is_refused_with_its_pointer() {
    let s = json!({"properties": {"title": {"x-lable": "عنوان"}}});
    assert_eq!(
        check_schema(&s),
        vec![err("/properties/title", "x-lable", "keyword.unknown")]
    );
}

#[test]
fn a_wrong_value_type_is_refused() {
    let s = json!({"x-order": "a", "x-menu-order": 1.5, "properties": {"a": {"x-hidden": "yes"}}});
    let mut got = check_schema(&s);
    got.sort_by(|a, b| a.keyword.cmp(&b.keyword));
    assert_eq!(
        got,
        vec![
            err("/properties/a", "x-hidden", "keyword.value"),
            err("", "x-menu-order", "keyword.value"),
            err("", "x-order", "keyword.value"),
        ]
    );
    assert_eq!(check_schema(&json!({"x-order": ["a", 1]})).len(), 1);
    assert_eq!(check_schema(&json!({"x-menu-order": 3})), vec![]);
}

#[test]
fn an_unknown_widget_is_refused() {
    let s = json!({"properties": {"a": {"x-widget": "slider"}}});
    assert_eq!(
        check_schema(&s),
        vec![err("/properties/a", "x-widget", "widget.unknown")]
    );
}

#[test]
fn an_unknown_semantic_type_is_refused() {
    let s = json!({"properties": {"a": {"x-type": "email"}}});
    assert_eq!(
        check_schema(&s),
        vec![err("/properties/a", "x-type", "type.unknown")]
    );
    assert_eq!(
        check_schema(&json!({"properties": {"a": {"x-type": "phone"}}})),
        vec![]
    );
}

#[test]
fn the_walk_reaches_defs_items_and_any_of() {
    let s = json!({
        "$defs": {"Item": {"properties": {"x": {"x-bad1": 1}}}},
        "properties": {
            "list": {"items": {"x-bad2": 1}},
            "either": {"anyOf": [{"type": "null"}, {"x-bad3": 1}]}
        }
    });
    let mut got = check_schema(&s);
    got.sort_by(|a, b| a.keyword.cmp(&b.keyword));
    assert_eq!(
        got,
        vec![
            err("/$defs/Item/properties/x", "x-bad1", "keyword.unknown"),
            err("/properties/list/items", "x-bad2", "keyword.unknown"),
            err("/properties/either/anyOf/1", "x-bad3", "keyword.unknown"),
        ]
    );
}

#[test]
fn the_walk_never_descends_into_a_keyword_value() {
    let s = json!({"x-blocks": [{"schema": {"properties": {"t": {"x-bogus": 1}}}}]});
    assert_eq!(check_schema(&s), vec![]);
}

#[test]
fn a_property_named_like_a_keyword_is_a_name() {
    let s = json!({"properties": {"x-foo": {"type": "string"}}});
    assert_eq!(check_schema(&s), vec![]);
    let s =
        json!({"properties": {"a": {"enum": ["x-one"], "default": "x-one", "const": {"x-k": 1}}}});
    assert_eq!(check_schema(&s), vec![]);
}

#[test]
fn a_pointer_escapes_slash_and_tilde() {
    let s = json!({"properties": {"a/b~c": {"x-nope": true}}});
    assert_eq!(
        check_schema(&s),
        vec![err("/properties/a~1b~0c", "x-nope", "keyword.unknown")]
    );
}

#[test]
fn ensure_schema_names_the_module_the_type_and_the_pointer() {
    let s = json!({"properties": {"title": {"x-lable": "عنوان"}}});
    let e = ensure_schema("m1", "thing", &s).unwrap_err().to_string();
    for part in ["module m1", "thing", "x-lable", "/properties/title"] {
        assert!(e.contains(part), "{part} missing from: {e}");
    }
    assert!(ensure_schema("m1", "thing", &json!({"x-label": "ok"})).is_ok());
}

// --- every schema passes at boot ------------------------------------------

struct M {
    id: &'static str,
    f: fn(&mut ModuleBuilder),
}

impl Module for M {
    fn manifest(&self) -> &'static str {
        Box::leak(
            format!(
                "id = \"{}\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n",
                self.id
            )
            .into_boxed_str(),
        )
    }
    fn register(&self, m: &mut ModuleBuilder) {
        (self.f)(m)
    }
}

async fn boot(modules: Vec<Box<dyn Module>>) -> anyhow::Result<ModuleRegistry> {
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    ModuleRegistry::build(
        vec![],
        modules,
        pool,
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await
}

fn module(id: &'static str, f: fn(&mut ModuleBuilder)) -> Box<dyn Module> {
    Box::new(M { id, f })
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Bad {
    #[schemars(extend("x-lable" = "عنوان"))]
    title: String,
}

impl Entity for Bad {
    const TYPE: &'static str = "bad_thing";
    const LABEL: &'static str = "چیز";
    const LABEL_PLURAL: &'static str = "چیزها";
    const TITLE_FIELD: &'static str = "title";
}

#[tokio::test]
async fn a_record_with_a_misspelt_keyword_stops_the_boot() {
    let Err(e) = boot(vec![module("vb1", |m| m.entity::<Bad>())]).await else {
        panic!("boot should fail");
    };
    let e = e.to_string();
    for part in ["vb1", "bad_thing", "x-lable"] {
        assert!(e.contains(part), "{part} missing from: {e}");
    }
}

fn slider_block() -> ModuleBlock {
    ModuleBlock {
        def: BlockDef {
            type_: "vb2_note",
            label: "یادداشت",
            hint: "یک متن کوتاه.",
            icon: "article",
            group: "vb2",
            description: "A short note.",
            schema: json!({
                "type": "object",
                "properties": {"text": {"type": "string", "x-widget": "slider"}}
            }),
            variants: Box::leak(Box::new([Variant {
                id: "plain",
                label: "ساده",
                hint: "متن ساده.",
                description: "Plain text.",
                template: "vb2/n.html",
                deprecated: false,
            }])),
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        group_label: "یادداشت‌ها",
        fixture: json!({"text": "سلام"}),
    }
}

#[tokio::test]
async fn a_block_with_an_unknown_widget_stops_the_boot() {
    let Err(e) = boot(vec![module("vb2", |m| {
        m.block(slider_block());
        m.templates(&[("vb2/n.html", "x")]);
    })])
    .await
    else {
        panic!("boot should fail");
    };
    let e = e.to_string();
    assert!(
        e.contains("vb2_note") && e.contains("widget.unknown"),
        "{e}"
    );
}

#[test]
fn every_built_in_block_passes_the_vocabulary() {
    for b in karb_core::site::all_blocks() {
        assert_eq!(check_schema(&b.schema), vec![], "block {}", b.type_);
    }
}

fn dashboard_file(rel: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/dashboard/src/lib")
        .join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The `'…'` quoted strings of `text`, in order.
fn quoted(text: &str) -> Vec<&str> {
    text.split('\'').skip(1).step_by(2).collect()
}

#[test]
fn the_dashboard_names_no_keyword_the_kernel_does_not_know() {
    let types = dashboard_file("types.ts");
    let used: Vec<&str> = quoted(&types)
        .into_iter()
        .filter(|s| s.starts_with("x-"))
        .collect();
    assert!(!used.is_empty(), "types.ts names no keyword");
    for k in used {
        assert!(
            VOCABULARY.iter().any(|v| v.name == k),
            "{k} is not in VOCABULARY"
        );
    }
}

#[test]
fn the_dashboard_widgets_are_the_kernel_widgets() {
    let form = dashboard_file("SchemaForm.svelte");
    let line = form
        .lines()
        .find(|l| l.contains("const WIDGETS"))
        .expect("SchemaForm.svelte has const WIDGETS");
    let inside = &line[line.find('[').unwrap()..line.rfind(']').unwrap()];
    assert_eq!(quoted(inside), WIDGETS);
}

// --- x-translatable --------------------------------------------------------

fn marked() -> serde_json::Value {
    json!({"type": "string", "x-translatable": true})
}

#[test]
fn translatable_follows_x_order_then_names() {
    let s = json!({"type": "object", "x-order": ["b", "a"], "properties": {
        "a": marked(), "b": marked(), "c": marked()
    }});
    let t = karb_core::definition::translatable(&s);
    assert_eq!(t.props, ["b", "a", "c"]);
    assert!(t.lists.is_empty());
}

#[test]
fn a_list_counts_only_with_a_marked_item_field() {
    let with = |item_field: serde_json::Value| {
        json!({"type": "object", "properties": {
            "items": {"type": "array", "items": {"$ref": "#/$defs/Item"}}
        }, "$defs": {"Item": {"type": "object", "properties": {"t": item_field, "u": {"type": "string"}}}}})
    };
    let t = karb_core::definition::translatable(&with(marked()));
    assert_eq!(t.lists, vec![("items".to_owned(), vec!["t".to_owned()])]);
    assert!(t.props.is_empty(), "a list is not a top-level prop");
    let t = karb_core::definition::translatable(&with(json!({"type": "string"})));
    assert!(t.lists.is_empty());
}

#[test]
fn unmarked_fields_are_not_translatable() {
    let s = json!({"type": "object", "properties": {
        "a": {"type": "string"},
        "b": {"type": "string", "x-translatable": false},
        "c": marked()
    }});
    assert_eq!(karb_core::definition::translatable(&s).props, ["c"]);
}

// --- one Definition for blocks and records ---------------------------------

fn keys(v: &serde_json::Value) -> Vec<String> {
    v.as_object().expect("an object").keys().cloned().collect()
}

#[test]
fn a_block_and_a_record_are_described_by_the_same_keys() {
    karb_module_blocks::install();
    use karb_core::entity::EntityDef;
    let hero = karb_core::site::block_def("hero").unwrap();
    let block = hero.definition(hero.fixture()).to_json();
    let record = EntityDef::of::<karb_core::site::Page>("site")
        .definition()
        .to_json();
    assert_eq!(keys(&block), keys(&record));
    assert_eq!(block["kind"], "block");
    assert_eq!(record["kind"], "record");
}

#[test]
fn a_block_definition_carries_its_region_version_variants_and_fixture() {
    karb_module_blocks::install();
    use karb_core::definition::Kind;
    let hero = karb_core::site::block_def("hero").unwrap();
    let d = hero.definition(hero.fixture());
    assert_eq!(d.kind, Kind::Block);
    assert_eq!(d.type_, "hero");
    assert_eq!(d.version, 1);
    assert_eq!(d.region, Some("page"));
    assert_eq!(d.variants[0].id, "centered");
    assert_eq!(d.fixtures, vec![hero.fixture().clone()]);
    assert!(d.slots.is_empty());
    assert_eq!(hero.describe(), d.to_json());
    let header = karb_core::site::block_def("header").unwrap();
    assert_eq!(header.definition(header.fixture()).region, Some("header"));
    let footer = karb_core::site::block_def("footer").unwrap();
    assert_eq!(footer.definition(footer.fixture()).region, Some("footer"));
}

#[test]
fn a_deprecated_variant_is_not_described() {
    let mut b = slider_block().def;
    b.variants = Box::leak(Box::new([
        Variant {
            id: "old",
            label: "کهنه",
            hint: "قدیمی.",
            description: "Old.",
            template: "vb2/n.html",
            deprecated: true,
        },
        Variant {
            id: "new",
            label: "نو",
            hint: "تازه.",
            description: "New.",
            template: "vb2/n.html",
            deprecated: false,
        },
    ]));
    let d = b.definition(&json!({"text": "x"}));
    let ids: Vec<&str> = d.variants.iter().map(|v| v.id.as_str()).collect();
    assert_eq!(ids, ["new"]);
}

#[test]
fn a_record_definition_reads_its_menu_keywords() {
    use karb_core::definition::Kind;
    use karb_core::entity::EntityDef;
    let def = EntityDef::of::<karb_core::site::Page>("site");
    let d = def.definition();
    assert_eq!(d.kind, Kind::Record);
    assert_eq!(d.type_, "page");
    assert_eq!(d.version, 1);
    assert_eq!(d.icon.as_deref(), Some("file"));
    assert_eq!(
        d.description,
        def.schema["x-description"]
            .as_str()
            .expect("Page has x-description")
    );
    assert_eq!(d.region, None);
    assert!(d.variants.is_empty() && d.slots.is_empty() && d.fixtures.is_empty());
    assert_eq!(d.schema, def.schema);
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Good {
    #[schemars(extend("x-label" = "عنوان"))]
    title: String,
}

impl Entity for Good {
    const TYPE: &'static str = "good_thing";
    const LABEL: &'static str = "چیز";
    const LABEL_PLURAL: &'static str = "چیزها";
    const TITLE_FIELD: &'static str = "title";
}

#[tokio::test]
async fn the_module_list_keeps_every_key_the_dashboard_reads() {
    let reg = boot(vec![module("vb3", |m| m.entity::<Good>())])
        .await
        .unwrap();
    let list = reg.list();
    let e = &list[0]["entities"][0];
    assert_eq!(e["type"], "good_thing");
    assert_eq!(e["label"], "چیز");
    assert_eq!(e["label_plural"], "چیزها");
    assert_eq!(e["title_field"], "title");
    assert_eq!(e["schema"]["properties"]["title"]["x-label"], "عنوان");
    assert_eq!(e["version"], 1);
    assert_eq!(e["kind"], "record");
}

#[test]
fn the_page_schema_carries_the_style_keys() {
    let schema = karb_core::entity::EntityDef::of::<karb_core::site::Page>("site").schema;
    let style = &schema["properties"]["doc"]["x-style"];
    assert!(style["section"]["properties"]["gap"].is_object(), "{style}");
    assert!(
        style["block"]["properties"]["space_after"].is_object(),
        "{style}"
    );
    let errors = check_schema(&schema);
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn the_catalogue_says_what_a_block_reads() {
    karb_module_blocks::install();
    let schema = karb_core::entity::EntityDef::of::<karb_core::site::Page>("site").schema;
    let doc = &schema["properties"]["doc"];
    let entry = |t: &str| {
        doc["x-blocks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["type"] == t)
            .unwrap()
            .clone()
    };
    let posts = entry("posts");
    assert_eq!(posts["reads"]["source"], "site.posts", "{posts}");
    assert_eq!(posts["reads"]["limit_prop"], "count");
    assert_eq!(posts["reads"]["default_limit"], 3);
    assert!(entry("hero").get("reads").is_none());
    assert!(doc["x-sources"].is_array(), "{doc}");
    let errors = check_schema(&schema);
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn the_catalogue_says_what_a_form_runs() {
    karb_module_blocks::install();
    let schema = karb_core::entity::EntityDef::of::<karb_core::site::Page>("site").schema;
    let doc = &schema["properties"]["doc"];
    let entry = |t: &str| {
        doc["x-blocks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["type"] == t)
            .unwrap()
            .clone()
    };
    let form = entry("form");
    assert_eq!(form["acts"]["target_prop"], "target", "{form}");
    assert_eq!(
        form["acts"]["posts"],
        json!(["name", "phone", "message", "consent"])
    );
    assert_eq!(form["acts"]["consent_variants"], json!(["compact"]));
    assert!(entry("hero").get("acts").is_none());
    assert!(entry("posts").get("acts").is_none());
    assert!(doc["x-actions"].is_array(), "{doc}");
    let errors = check_schema(&schema);
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_slot_declares_name_label_accepts_and_max() {
    use karb_core::definition::SlotDecl;
    let v = json!({"name": "media", "label": "تصویر", "accepts": ["image"], "max": 1});
    let s: SlotDecl = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(
        s,
        SlotDecl {
            name: "media".into(),
            label: "تصویر".into(),
            accepts: vec!["image".into()],
            max: 1
        }
    );
    assert_eq!(serde_json::to_value(&s).unwrap(), v);
    let extra = json!({"name": "media", "label": "تصویر", "accepts": ["image"], "max": 1, "x": 1});
    assert!(serde_json::from_value::<SlotDecl>(extra).is_err());
}

#[test]
fn x_fact_is_a_field_flag() {
    let s = json!({"type": "object", "properties": {"value": {"type": "number", "x-fact": true}}});
    assert!(check_schema(&s).is_empty());
    let bad = json!({"type": "object", "properties": {"value": {"x-fact": "yes"}}});
    assert_eq!(check_schema(&bad)[0].code, "keyword.value");
    let k = VOCABULARY.iter().find(|k| k.name == "x-fact").unwrap();
    assert_eq!((k.on, k.value), (On::Field, ValueKind::Bool));
}

#[test]
fn a_view_kind_serializes_as_view() {
    assert_eq!(
        serde_json::to_value(karb_core::definition::Kind::View).unwrap(),
        json!("view")
    );
}

#[test]
fn x_money_is_for_whole_numbers_only() {
    // An integer, or an integer that may be absent, passes.
    for ty in [json!("integer"), json!(["integer", "null"])] {
        let s = json!({"type": "object", "properties": {
            "price": {"type": ty, "x-money": true}}});
        assert!(check_schema(&s).is_empty(), "{ty}");
    }
    // Any other type is refused, and the error says so.
    for ty in [json!("string"), json!("number"), json!(["number", "null"])] {
        let s = json!({"type": "object", "properties": {
            "price": {"type": ty, "x-money": true}}});
        let errors = check_schema(&s);
        assert_eq!(errors.len(), 1, "{ty}");
        assert_eq!(errors[0].code, "money.type");
        assert_eq!(errors[0].at, "/properties/price");
    }
    // `false` marks nothing, a non-boolean is a wrong value.
    let off = json!({"properties": {"p": {"type": "string", "x-money": false}}});
    assert!(check_schema(&off).is_empty());
    let bad = json!({"properties": {"p": {"type": "integer", "x-money": "yes"}}});
    assert_eq!(check_schema(&bad)[0].code, "keyword.value");
}

#[test]
fn x_month_is_for_text_only() {
    let with = |ty: serde_json::Value| json!({"properties": {"m": {"type": ty, "x-month": true}}});
    for ty in [json!("string"), json!(["string", "null"])] {
        assert!(check_schema(&with(ty.clone())).is_empty(), "{ty}");
    }
    for ty in [json!("integer"), json!(["string", "integer"]), json!(null)] {
        let errors = check_schema(&with(ty.clone()));
        assert_eq!(errors.len(), 1, "{ty}");
        assert_eq!(errors[0].code, "month.type");
        assert_eq!(errors[0].at, "/properties/m");
    }
    let off = json!({"properties": {"m": {"type": "integer", "x-month": false}}});
    assert!(check_schema(&off).is_empty());
    let bad = json!({"properties": {"m": {"type": "string", "x-month": "yes"}}});
    assert_eq!(check_schema(&bad)[0].code, "keyword.value");
}
