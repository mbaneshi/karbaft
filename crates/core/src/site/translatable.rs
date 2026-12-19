//! The text of a page, the chrome and the site settings that can be
//! translated, and the merge of a translation over the base text.

use crate::translation::{Translation, source_hash};
use serde_json::Value;
use std::collections::BTreeMap;

type Fields = Vec<(String, String)>;

/// Block text an owner wrote: per built-in page block type, the scalar props
/// and the lists of items with their text props. Links, image sources, ids,
/// phone numbers, emails and form targets are not here on purpose. A list
/// item has no id, so its translation is keyed by the hash of its base text
/// (`block:<id>/<list>/<prop>#<hash>`): reordering or deleting items cannot
/// attach a translation to the wrong item, and an edited text shows as missing.
type Lists = &'static [(&'static str, &'static [&'static str])];
#[rustfmt::skip]
const SPECS: &[(&str, &[&str], Lists)] = &[
    ("hero", &["title", "subtitle", "cta_label", "image_alt"], &[]),
    ("text", &["markdown"], &[]),
    ("cards", &["title"], &[("items", &["title", "body"])]),
    ("form", &["title", "submit_label"], &[]),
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
];

fn spec(ty: &str) -> Option<&'static (&'static str, &'static [&'static str], Lists)> {
    SPECS.iter().find(|s| s.0 == ty)
}

fn item_path(id: &str, list: &str, prop: &str, base: &str) -> String {
    format!("block:{id}/{list}/{prop}#{}", source_hash(base))
}

fn item_text(v: &Value) -> Option<&str> {
    v.as_str().filter(|s| !s.trim().is_empty())
}

/// Ids of the page's blocks whose text cannot be translated yet (every
/// block but the types in `PROPS`): publishing such a page would show part of
/// it in the base language.
pub fn untranslatable_blocks(page: &Value) -> Vec<String> {
    let blocks = page["doc"]["sections"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|s| s["blocks"].as_array().into_iter().flatten());
    blocks
        .filter(|b| b["type"].as_str().is_none_or(|t| spec(t).is_none()))
        .map(|b| b["id"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// What a merge found: the text to show per path, which paths have no
/// translation (they show the base text) and which were translated from
/// text that has since changed (they keep showing the translation).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Merged {
    pub values: BTreeMap<String, String>,
    pub missing: Vec<String>,
    pub stale: Vec<String>,
}

fn text(v: &Value) -> Option<&str> {
    v.as_str().filter(|s| !s.is_empty())
}

fn blocks_mut(page: &mut Value) -> impl Iterator<Item = &mut Value> {
    page.get_mut("doc")
        .and_then(|d| d.get_mut("sections"))
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(|s| s.get_mut("blocks").and_then(Value::as_array_mut))
        .flatten()
}

pub fn page_fields(page: &Value) -> Fields {
    let mut out = Fields::new();
    if let Some(t) = text(&page["title"]) {
        out.push(("title".into(), t.into()));
    }
    let blocks = page["doc"]["sections"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|s| s["blocks"].as_array().into_iter().flatten());
    for b in blocks {
        let (Some(id), Some(ty)) = (b["id"].as_str(), b["type"].as_str()) else {
            continue;
        };
        let Some((_, props, lists)) = spec(ty) else {
            continue;
        };
        for p in *props {
            if let Some(t) = text(&b["props"][*p]) {
                out.push((format!("block:{id}/{p}"), t.into()));
            }
        }
        for (list, item_props) in *lists {
            for item in b["props"][*list].as_array().into_iter().flatten() {
                for p in *item_props {
                    if let Some(t) = item_text(&item[*p]) {
                        let path = item_path(id, list, p, t);
                        if !out.iter().any(|(q, _)| *q == path) {
                            out.push((path, t.into()));
                        }
                    }
                }
            }
        }
    }
    out
}

/// A post's title and Markdown body.
pub fn post_fields(post: &Value) -> Fields {
    ["title", "body"]
        .iter()
        .filter_map(|k| text(&post[*k]).map(|t| ((*k).to_owned(), t.to_owned())))
        .collect()
}

pub fn apply_post(post: &mut Value, m: &Merged) {
    for k in ["title", "body"] {
        set(post, k, m, k);
    }
}

/// Header button, footer note, then menu and footer-link labels keyed by
/// their link, so reordering the menu keeps each label with its link.
pub fn chrome_fields(chrome: &Value) -> Fields {
    let mut out = Fields::new();
    for k in ["header_cta_label", "footer_note"] {
        if let Some(t) = text(&chrome[k]) {
            out.push((k.into(), t.into()));
        }
    }
    for (list, key) in [("menu", "menu"), ("footer_links", "footer_link")] {
        for item in chrome[list].as_array().into_iter().flatten() {
            if let (Some(l), Some(h)) = (text(&item["label"]), item["href"].as_str()) {
                out.push((format!("{key}:{h}/label"), l.into()));
            }
        }
    }
    out
}

pub fn site_fields(site: &Value) -> Fields {
    ["name", "tagline"]
        .iter()
        .filter_map(|k| text(&site[*k]).map(|t| ((*k).to_owned(), t.to_owned())))
        .collect()
}

pub fn merge(base: &[(String, String)], tr: &Translation) -> Merged {
    let mut m = Merged::default();
    for (path, from) in base {
        match tr.fields.get(path).filter(|f| !f.text.is_empty()) {
            Some(f) => {
                if f.source_hash != source_hash(from) {
                    m.stale.push(path.clone());
                }
                m.values.insert(path.clone(), f.text.clone());
            }
            None => {
                m.missing.push(path.clone());
                m.values.insert(path.clone(), from.clone());
            }
        }
    }
    m
}

/// Replaces the string at `v[key]` when there is one; never adds a key.
fn set(v: &mut Value, key: &str, m: &Merged, path: &str) {
    if let (Some(text), Some(slot)) = (m.values.get(path), v.get_mut(key))
        && slot.is_string()
    {
        *slot = Value::String(text.clone());
    }
}

pub fn apply_page(page: &mut Value, m: &Merged) {
    set(page, "title", m, "title");
    for b in blocks_mut(page) {
        let id = b
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let Some((_, _, lists)) = b.get("type").and_then(Value::as_str).and_then(spec) else {
            continue;
        };
        let Some(props) = b.get_mut("props").and_then(Value::as_object_mut) else {
            continue;
        };
        for (k, v) in props.iter_mut() {
            if let Some(text) = m.values.get(&format!("block:{id}/{k}"))
                && v.is_string()
            {
                *v = Value::String(text.clone());
            }
        }
        for (list, item_props) in *lists {
            let items = props.get_mut(*list).and_then(Value::as_array_mut);
            for item in items.into_iter().flatten() {
                for p in *item_props {
                    let Some(slot) = item.get_mut(*p) else {
                        continue;
                    };
                    let Some(base) = item_text(slot).map(str::to_owned) else {
                        continue;
                    };
                    if let Some(text) = m.values.get(&item_path(&id, list, p, &base)) {
                        *slot = Value::String(text.clone());
                    }
                }
            }
        }
    }
}

pub fn apply_chrome(chrome: &mut Value, m: &Merged) {
    for k in ["header_cta_label", "footer_note"] {
        set(chrome, k, m, k);
    }
    for (list, key) in [("menu", "menu"), ("footer_links", "footer_link")] {
        let items = chrome.get_mut(list).and_then(Value::as_array_mut);
        for item in items.into_iter().flatten() {
            let href = item
                .get("href")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            set(item, "label", m, &format!("{key}:{href}/label"));
        }
    }
}

pub fn apply_site(site: &mut Value, m: &Merged) {
    for k in ["name", "tagline"] {
        set(site, k, m, k);
    }
}
