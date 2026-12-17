//! The text of a page, the chrome and the site settings that can be
//! translated, and the merge of a translation over the base text.

use crate::translation::{Translation, source_hash};
use serde_json::Value;
use std::collections::BTreeMap;

type Fields = Vec<(String, String)>;

/// Block props that hold text an owner wrote. Lists of items are not here
/// yet: their items have no ids to key a translation by (slice 2b).
const PROPS: &[(&str, &[&str])] = &[
    ("hero", &["title", "subtitle", "cta_label", "image_alt"]),
    ("text", &["markdown"]),
];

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
    page["doc"]["sections"]
        .as_array_mut()
        .into_iter()
        .flatten()
        .flat_map(|s| s["blocks"].as_array_mut().into_iter().flatten())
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
        let props = PROPS
            .iter()
            .find(|(n, _)| *n == ty)
            .map_or(&[][..], |p| p.1);
        for p in props {
            if let Some(t) = text(&b["props"][*p]) {
                out.push((format!("block:{id}/{p}"), t.into()));
            }
        }
    }
    out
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

fn set(slot: &mut Value, m: &Merged, path: &str) {
    if let (Some(v), true) = (m.values.get(path), slot.is_string()) {
        *slot = Value::String(v.clone());
    }
}

pub fn apply_page(page: &mut Value, m: &Merged) {
    set(&mut page["title"], m, "title");
    for b in blocks_mut(page) {
        let id = b["id"].as_str().unwrap_or_default().to_owned();
        if let Some(props) = b["props"].as_object_mut() {
            for (k, v) in props {
                set(v, m, &format!("block:{id}/{k}"));
            }
        }
    }
}

pub fn apply_chrome(chrome: &mut Value, m: &Merged) {
    for k in ["header_cta_label", "footer_note"] {
        set(&mut chrome[k], m, k);
    }
    for (list, key) in [("menu", "menu"), ("footer_links", "footer_link")] {
        for item in chrome[list].as_array_mut().into_iter().flatten() {
            let href = item["href"].as_str().unwrap_or_default().to_owned();
            set(&mut item["label"], m, &format!("{key}:{href}/label"));
        }
    }
}

pub fn apply_site(site: &mut Value, m: &Merged) {
    for k in ["name", "tagline"] {
        set(&mut site[k], m, k);
    }
}
