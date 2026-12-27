//! The text of a page, the chrome and the site settings that can be
//! translated, and the merge of a translation over the base text.

use super::blocks::{block_def, block_translatable, is_container};
use super::node::{doc_blocks, for_each_block_mut};
use crate::definition::Translatable;
use crate::translation::{Translation, source_hash};
use serde_json::Value;
use std::collections::BTreeMap;

type Fields = Vec<(String, String)>;

/// Block text an owner wrote is the block schema's `x-translatable` fields
/// ([`block_translatable`]): links, image sources, ids, phone numbers, emails
/// and form targets are not marked on purpose. A list item has no id, so its
/// translation is keyed by the hash of its base text
/// (`block:<id>/<list>/<prop>#<hash>`): reordering or deleting items cannot
/// attach a translation to the wrong item, and an edited text shows as missing.
fn item_path(id: &str, list: &str, prop: &str, base: &str) -> String {
    format!("block:{id}/{list}/{prop}#{}", source_hash(base))
}

fn item_text(v: &Value) -> Option<&str> {
    v.as_str().filter(|s| !s.trim().is_empty())
}

/// Whether a type shows no text of its own: a container (its children
/// carry the text) or a built-in block without props (a divider).
fn textless(t: &str) -> bool {
    let piece = t == super::node::SLOT || super::composition::is_piece(t);
    piece || is_container(t) || block_def(t).is_some_and(|d| d.schema.get("properties").is_none())
}

/// A block's translatable fields: a piece instance's from its version's
/// props schema (stage 5c), any other block's from its type.
fn spec_of(b: &Value) -> Option<Translatable> {
    let t = b["type"].as_str()?;
    match super::composition::is_instance(t, !b["version"].is_null()) {
        true => super::composition::translatable_of(b),
        false => block_translatable(t),
    }
}

/// Ids of the page's blocks whose text cannot be translated yet (every
/// block with no `x-translatable` field, at any depth): publishing such a
/// page would show part of it in the base language.
pub fn untranslatable_blocks(page: &Value) -> Vec<String> {
    doc_blocks(&page["doc"])
        .into_iter()
        .map(|(_, b)| b)
        .filter(|b| {
            b["type"]
                .as_str()
                .is_none_or(|t| spec_of(b).is_none() && !textless(t))
        })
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

pub fn page_fields(page: &Value) -> Fields {
    let mut out = Fields::new();
    if let Some(t) = text(&page["title"]) {
        out.push(("title".into(), t.into()));
    }
    for (_, b) in doc_blocks(&page["doc"]) {
        let (Some(id), Some(spec)) = (b["id"].as_str(), spec_of(b)) else {
            continue;
        };
        for p in &spec.props {
            if let Some(t) = text(&b["props"][p]) {
                out.push((format!("block:{id}/{p}"), t.into()));
            }
        }
        for (list, item_props) in &spec.lists {
            for item in b["props"][list].as_array().into_iter().flatten() {
                for p in item_props {
                    if let Some(t) = item_text(&item[p]) {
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

/// The lists of the grouped footer: rows and titles have no id, so each is
/// keyed by its base text (a link by its address), like a block's list items.
const FOOTER_LISTS: [(&str, &str); 2] = [("hours", "days"), ("hours", "hours")];

/// Address, hours, group titles and group link labels of the `footer` group.
pub fn footer_fields(footer: &Value) -> Fields {
    let mut out = Fields::new();
    if let Some(t) = text(&footer["address"]) {
        out.push(("address".into(), t.into()));
    }
    for (list, prop) in FOOTER_LISTS {
        for row in footer[list].as_array().into_iter().flatten() {
            if let Some(t) = text(&row[prop]) {
                out.push((format!("{list}/{prop}#{}", source_hash(t)), t.into()));
            }
        }
    }
    for group in footer["link_groups"].as_array().into_iter().flatten() {
        if let Some(t) = text(&group["title"]) {
            out.push((format!("group/title#{}", source_hash(t)), t.into()));
        }
        for item in group["links"].as_array().into_iter().flatten() {
            if let (Some(l), Some(h)) = (text(&item["label"]), item["href"].as_str()) {
                out.push((format!("link:{h}/label"), l.into()));
            }
        }
    }
    // The same text or address twice is one thing to translate.
    let mut seen = std::collections::BTreeSet::new();
    out.retain(|(path, _)| seen.insert(path.clone()));
    out
}

/// Replaces `v[key]` with the translation keyed by its own base text.
fn set_keyed(v: &mut Value, key: &str, m: &Merged, path: &str) {
    if let Some(base) = v.get(key).and_then(Value::as_str) {
        let path = format!("{path}#{}", source_hash(base));
        set(v, key, m, &path);
    }
}

pub fn apply_footer(footer: &mut Value, m: &Merged) {
    set(footer, "address", m, "address");
    for (list, prop) in FOOTER_LISTS {
        let rows = footer.get_mut(list).and_then(Value::as_array_mut);
        for row in rows.into_iter().flatten() {
            set_keyed(row, prop, m, &format!("{list}/{prop}"));
        }
    }
    let groups = footer.get_mut("link_groups").and_then(Value::as_array_mut);
    for group in groups.into_iter().flatten() {
        set_keyed(group, "title", m, "group/title");
        let links = group.get_mut("links").and_then(Value::as_array_mut);
        for item in links.into_iter().flatten() {
            let href = item["href"].as_str().unwrap_or_default().to_owned();
            set(item, "label", m, &format!("link:{href}/label"));
        }
    }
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
    if let Some(doc) = page.get_mut("doc") {
        for_each_block_mut(doc, &mut |b| apply_block(b, m));
    }
}

fn apply_block(b: &mut Value, m: &Merged) {
    let id = b
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let Some(spec) = spec_of(b) else {
        return;
    };
    let Some(props) = b.get_mut("props").and_then(Value::as_object_mut) else {
        return;
    };
    for (k, v) in props.iter_mut() {
        if let Some(text) = m.values.get(&format!("block:{id}/{k}"))
            && v.is_string()
        {
            *v = Value::String(text.clone());
        }
    }
    for (list, item_props) in &spec.lists {
        let items = props.get_mut(list).and_then(Value::as_array_mut);
        for item in items.into_iter().flatten() {
            for p in item_props {
                let Some(slot) = item.get_mut(p) else {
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
