//! Which text of a page, the site chrome and the site settings can be
//! translated, and how a translation is laid over the base text.

use karb_core::site::translatable::{
    apply_chrome, apply_page, chrome_fields, page_fields, site_fields,
};
use karb_site::translation::{FieldValue, Merged, Translation, merge, source_hash};
use serde_json::json;
use std::collections::BTreeMap;

fn page() -> serde_json::Value {
    json!({"slug": "home", "title": "خانه", "published": true, "doc": {"sections": [
        {"blocks": [
            {"id": "h1", "type": "hero", "props": {"title": "عنوان", "subtitle": "زیر", "cta_href": "/x", "image_src": "/media/a"}},
            {"id": "c1", "type": "cards", "props": {"title": "کارت", "items": [{"title": "الف", "body": "ب"}]}},
            {"id": "t1", "type": "text", "props": {"markdown": "سلام"}}
        ]}
    ]}})
}

fn tr(pairs: &[(&str, &str, &str)]) -> Translation {
    // (path, text, the base text it was made from)
    let fields: BTreeMap<String, FieldValue> = pairs
        .iter()
        .map(|(p, t, from)| {
            (
                (*p).to_owned(),
                FieldValue {
                    text: (*t).to_owned(),
                    source_hash: source_hash(from),
                },
            )
        })
        .collect();
    Translation {
        fields,
        published: true,
    }
}

#[test]
fn page_fields_lists_only_marked_props() {
    karb_module_blocks::install();
    let fields = page_fields(&page());
    let paths: Vec<String> = fields.iter().map(|(p, _)| p.clone()).collect();
    assert_eq!(
        paths,
        [
            "title".to_owned(),
            "block:h1/title".to_owned(),
            "block:h1/subtitle".to_owned(),
            "block:c1/title".to_owned(),
            format!("block:c1/items/title#{}", source_hash("الف")),
            format!("block:c1/items/body#{}", source_hash("ب")),
            "block:t1/markdown".to_owned(),
        ]
    );
    assert_eq!(fields[1].1, "عنوان");
}

#[test]
fn empty_base_text_is_not_a_field() {
    let mut p = page();
    p["doc"]["sections"][0]["blocks"][0]["props"]["subtitle"] = json!("");
    let paths: Vec<String> = page_fields(&p).into_iter().map(|(p, _)| p).collect();
    assert!(!paths.contains(&"block:h1/subtitle".to_owned()));
}

#[test]
fn merge_flags_missing_and_stale() {
    let base = vec![
        ("title".to_owned(), "b".to_owned()),
        ("block:h1/title".to_owned(), "base two".to_owned()),
    ];
    // "title" was translated from "a", but the base is now "b": stale, and
    // it still shows the translation. The second path has no entry: missing,
    // and it shows the base text.
    let m: Merged = merge(&base, &tr(&[("title", "english", "a")]));
    assert_eq!(m.stale, ["title"]);
    assert_eq!(m.missing, ["block:h1/title"]);
    assert_eq!(m.values["title"], "english");
    assert_eq!(m.values["block:h1/title"], "base two");
}

#[test]
fn apply_page_replaces_only_translated_strings() {
    karb_module_blocks::install();
    let p = page();
    let base = page_fields(&p);
    let t = tr(&[
        ("title", "Home", "خانه"),
        ("block:h1/title", "Heading", "عنوان"),
    ]);
    let m = merge(&base, &t);
    let mut out = p.clone();
    apply_page(&mut out, &m.values);
    assert_eq!(out["title"], "Home");
    let hero = &out["doc"]["sections"][0]["blocks"][0];
    assert_eq!(hero["props"]["title"], "Heading");
    assert_eq!(
        hero["props"]["subtitle"], "زیر",
        "missing keeps the base text"
    );
    assert_eq!(hero["props"]["cta_href"], "/x");
    assert_eq!(hero["props"]["image_src"], "/media/a");
    assert_eq!(hero["id"], "h1");
    assert_eq!(out["slug"], "home");
}

#[test]
fn menu_labels_are_keyed_by_href() {
    let chrome = json!({"menu": [{"label": "خانه", "href": "/"}, {"label": "درباره", "href": "/about"}],
                        "footer_links": [{"label": "حریم", "href": "/privacy"}],
                        "header_cta_label": "تماس", "footer_note": "یادداشت"});
    let fields = chrome_fields(&chrome);
    let paths: Vec<String> = fields.iter().map(|(p, _)| p.clone()).collect();
    assert_eq!(
        paths,
        [
            "header_cta_label",
            "footer_note",
            "menu://label",
            "menu:/about/label",
            "footer_link:/privacy/label"
        ]
    );
    // Translate, then reorder the menu: each label stays with its link.
    let t = tr(&[
        ("menu://label", "Home", "خانه"),
        ("menu:/about/label", "About", "درباره"),
    ]);
    let mut reordered =
        json!({"menu": [{"label": "درباره", "href": "/about"}, {"label": "خانه", "href": "/"}]});
    let m = merge(&chrome_fields(&reordered), &t);
    apply_chrome(&mut reordered, &m.values);
    assert_eq!(reordered["menu"][0]["label"], "About");
    assert_eq!(reordered["menu"][0]["href"], "/about");
    assert_eq!(reordered["menu"][1]["label"], "Home");
}

#[test]
fn site_fields_are_the_name_and_tagline() {
    let fields =
        site_fields(&json!({"name": "فرزانیکا", "tagline": "", "primary_color": "#000000"}));
    assert_eq!(fields, [("name".to_owned(), "فرزانیکا".to_owned())]);
}

fn cards_page(items: serde_json::Value) -> serde_json::Value {
    json!({"slug": "x", "title": "", "published": true, "doc": {"sections": [
        {"blocks": [{"id": "c1", "type": "cards", "props": {"items": items}}]}
    ]}})
}

fn item_path(prop: &str, base: &str) -> String {
    format!("block:c1/items/{prop}#{}", source_hash(base))
}

fn first_titles(p: &serde_json::Value) -> Vec<String> {
    p["doc"]["sections"][0]["blocks"][0]["props"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["title"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn reordering_list_items_keeps_each_translation_with_its_text() {
    karb_module_blocks::install();
    let before = cards_page(json!([{"title": "یک"}, {"title": "دو"}]));
    let t = tr(&[
        (&item_path("title", "یک"), "One", "یک"),
        (&item_path("title", "دو"), "Two", "دو"),
    ]);
    let mut after = cards_page(json!([{"title": "دو"}, {"title": "یک"}, {"title": "سه"}]));
    let m = merge(&page_fields(&after), &t);
    apply_page(&mut after, &m.values);
    assert_eq!(first_titles(&after), ["Two", "One", "سه"]);
    assert_eq!(m.missing, [item_path("title", "سه")]);
    // the page before the reorder reads the same two translations
    let mut b = before;
    let mb = merge(&page_fields(&b), &t);
    apply_page(&mut b, &mb.values);
    assert_eq!(first_titles(&b), ["One", "Two"]);
}

#[test]
fn deleting_a_list_item_drops_only_its_path() {
    karb_module_blocks::install();
    let p = cards_page(json!([{"title": "یک"}]));
    let paths: Vec<String> = page_fields(&p).into_iter().map(|(p, _)| p).collect();
    assert_eq!(paths, [item_path("title", "یک")]);
}

#[test]
fn identical_item_texts_share_one_path() {
    karb_module_blocks::install();
    let p = cards_page(json!([{"title": "همان"}, {"title": "همان"}]));
    let t = tr(&[(&item_path("title", "همان"), "Same", "همان")]);
    assert_eq!(page_fields(&p).len(), 1);
    let mut q = p.clone();
    apply_page(&mut q, &merge(&page_fields(&p), &t).values);
    assert_eq!(first_titles(&q), ["Same", "Same"]);
}

#[test]
fn an_edited_base_text_shows_as_missing_not_as_the_old_translation() {
    karb_module_blocks::install();
    let t = tr(&[(&item_path("title", "قدیم"), "Old", "قدیم")]);
    let mut p = cards_page(json!([{"title": "جدید"}]));
    let m = merge(&page_fields(&p), &t);
    apply_page(&mut p, &m.values);
    assert_eq!(first_titles(&p), ["جدید"]);
    assert_eq!(m.missing, [item_path("title", "جدید")]);
}

#[test]
fn blank_item_text_is_not_a_field() {
    let p = cards_page(json!([{"title": ""}, {"title": "  "}, {}]));
    assert!(
        page_fields(&p)
            .iter()
            .all(|(path, _)| !path.contains("items"))
    );
}

#[test]
fn links_sources_and_ids_are_never_translatable() {
    karb_module_blocks::install();
    let p = json!({"slug": "x", "title": "ت", "published": true, "doc": {"sections": [{"blocks": [
        {"id": "a1", "type": "actions", "props": {"buttons": [{"label": "تماس", "kind": "call", "href": "tel:0912"}]}},
        {"id": "g1", "type": "gallery", "props": {"items": [{"image_src": "/media/a", "image_alt": "عکس"}]}},
        {"id": "k1", "type": "contact", "props": {"phone": "021", "email": "a@b.c", "map_href": "https://m", "address": "تهران"}}
    ]}]}});
    let all: String = page_fields(&p)
        .iter()
        .map(|(a, b)| format!("{a}={b}\n"))
        .collect();
    for banned in ["tel:0912", "/media/a", "021", "a@b.c", "https://m"] {
        assert!(
            !all.contains(banned),
            "{banned} must not be translatable: {all}"
        );
    }
    for wanted in ["تماس", "عکس", "تهران"] {
        assert!(
            all.contains(wanted),
            "{wanted} should be translatable: {all}"
        );
    }
}

#[test]
fn every_built_in_page_block_is_translatable() {
    use karb_core::site::blocks::{Slot, all_blocks};
    use karb_core::site::translatable::untranslatable_blocks;
    for def in all_blocks().iter().filter(|b| b.slot == Slot::Page) {
        let p = json!({"doc": {"sections": [{"blocks": [{"id": "b1", "type": def.type_, "props": {}}]}]}});
        assert!(
            untranslatable_blocks(&p).is_empty(),
            "built-in block {} has no translatable spec",
            def.type_
        );
    }
    let p = json!({"doc": {"sections": [{"blocks": [{"id": "m1", "type": "shop_grid", "props": {}}]}]}});
    assert_eq!(untranslatable_blocks(&p), ["m1"]);
}

/// `SPECS` of `site/translatable.rs` as it stood before UI primitives stage 1
/// (#670), kept here as the contract the `x-translatable` marks must meet.
type Lists = &'static [(&'static str, &'static [&'static str])];
#[rustfmt::skip]
const BEFORE: &[(&str, &[&str], Lists)] = &[
    ("hero", &["title", "subtitle", "cta_label", "image_alt"], &[]),
    ("text", &["markdown"], &[]),
    ("cards", &["title"], &[("items", &["title", "body"])]),
    ("form", &["title", "submit_label"], &[("questions", &["label"])]),
    ("booking", &["title", "submit_label"], &[]),
    ("image_text", &["title", "markdown", "image_alt", "cta_label"], &[]),
    ("image", &["image_alt", "caption"], &[]),
    ("gallery", &["title"], &[("items", &["image_alt", "caption"])]),
    ("services", &["title", "intro", "note"], &[("items", &["name", "description", "price"])]),
    ("team", &["title"], &[("items", &["name", "role", "photo_alt", "bio"])]),
    ("testimonials", &["title"], &[("items", &["quote", "name", "detail"])]),
    ("faq", &["title"], &[("items", &["question", "answer"])]),
    ("hours", &["title", "note"], &[("rows", &["days", "hours"])]),
    ("contact", &["title", "address", "note"], &[]),
    ("actions", &["title", "text"], &[("buttons", &["label"])]),
    ("before_after", &["title"], &[("items", &["before_alt", "after_alt", "caption"])]),
    ("posts", &["title"], &[]),
    ("facts", &["title", "note"], &[("items", &["term", "value"])]),
];

#[test]
fn the_schema_marks_match_the_table_they_replace() {
    karb_module_blocks::install();
    use karb_core::definition::Translatable;
    use karb_core::site::blocks::block_translatable;
    let owned = |xs: &[&str]| xs.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    for (ty, props, lists) in BEFORE {
        let want = Translatable {
            props: owned(props),
            lists: lists
                .iter()
                .map(|(l, items)| ((*l).to_owned(), owned(items)))
                .collect(),
        };
        assert_eq!(block_translatable(ty), Some(want), "block {ty}");
    }
    for ty in ["header", "footer", "nope"] {
        assert_eq!(block_translatable(ty), None, "{ty}");
    }
}
