//! Which text of a page, the site chrome and the site settings can be
//! translated, and how a translation is laid over the base text.

use karb_core::site::translatable::{
    Merged, apply_chrome, apply_page, chrome_fields, merge, page_fields, site_fields,
};
use karb_core::translation::{FieldValue, Translation, source_hash};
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
    let fields = page_fields(&page());
    let paths: Vec<&str> = fields.iter().map(|(p, _)| p.as_str()).collect();
    assert_eq!(
        paths,
        [
            "title",
            "block:h1/title",
            "block:h1/subtitle",
            "block:t1/markdown"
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
    let p = page();
    let base = page_fields(&p);
    let t = tr(&[
        ("title", "Home", "خانه"),
        ("block:h1/title", "Heading", "عنوان"),
    ]);
    let m = merge(&base, &t);
    let mut out = p.clone();
    apply_page(&mut out, &m);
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
    let paths: Vec<&str> = fields.iter().map(|(p, _)| p.as_str()).collect();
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
    apply_chrome(&mut reordered, &m);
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
