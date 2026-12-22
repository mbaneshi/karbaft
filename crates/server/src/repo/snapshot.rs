//! The site's declarative state, read through the stores: what [`export`]
//! writes and what [`import`] compares against.
//!
//! [`export`]: super::export
//! [`import`]: super::import

use super::{CELL_PACK_ID, SITE_LOCAL_FIELDS};
use crate::app::AppState;
use crate::pack::Pack;
use anyhow::{Context as _, anyhow};
use karb_core::settings::SettingsGroup as _;
use karb_core::site::theme::ThemeSettings;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The modules a pack never switches (see `pack::will_enable`).
const NOT_A_PACKS: &[&str] = &["site", "fleet"];

/// The state as a pack, plus what a change of it must name: each page's row
/// and version, and the theme's version.
#[derive(Debug, Clone)]
pub struct Snapshot {
    pub pack: Pack,
    /// Page slug to `(id, version)`.
    pub pages: BTreeMap<String, (String, i64)>,
    pub theme_version: i64,
}

/// Every row of an entity type, oldest id last, as `(id, version, data)`.
async fn rows(state: &AppState, type_: &str) -> anyhow::Result<Vec<(String, i64, Value)>> {
    let def = state
        .modules
        .entity(type_)
        .ok_or_else(|| anyhow!("no record type {type_}"))?;
    let mut out = Vec::new();
    let mut after: Option<String> = None;
    loop {
        let page = state
            .entities
            .list(&def, None, after.as_deref(), 200)
            .await?;
        for item in page["items"].as_array().into_iter().flatten() {
            out.push((
                item["id"].as_str().unwrap_or_default().to_owned(),
                item["version"].as_i64().unwrap_or_default(),
                item["data"].clone(),
            ));
        }
        match page["next"].as_str() {
            Some(next) => after = Some(next.to_owned()),
            None => return Ok(out),
        }
    }
}

/// A settings group's value, only when it was ever saved.
async fn saved(state: &AppState, group: &str) -> anyhow::Result<Option<Value>> {
    let (value, version) = state
        .settings
        .get(group)
        .await
        .map_err(|e| anyhow!("reading {group} settings: {e}"))?;
    Ok((version > 0).then_some(value))
}

/// Reads the site's declarative state. It writes nothing.
pub async fn snapshot(state: &AppState) -> anyhow::Result<Snapshot> {
    let (theme, theme_version) = state
        .settings
        .get(ThemeSettings::GROUP)
        .await
        .map_err(|e| anyhow!("reading theme settings: {e}"))?;

    let mut site = saved(state, "site").await?;
    if let Some(Value::Object(site)) = &mut site {
        // The id of a stored file means nothing on another site.
        for field in SITE_LOCAL_FIELDS {
            site.remove(*field);
        }
    }
    let layout = saved(state, "layout")
        .await?
        .and_then(|v| v["enabled"].as_bool());

    let mut modules: Vec<String> = state
        .modules
        .list()
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m["id"].as_str())
        .filter(|id| !NOT_A_PACKS.contains(id) && state.modules.is_enabled(id))
        .map(String::from)
        .collect();
    modules.sort();

    let mut page_rows = rows(state, "page").await?;
    page_rows.sort_by(|a, b| a.2["slug"].as_str().cmp(&b.2["slug"].as_str()));
    let pages: BTreeMap<String, (String, i64)> = page_rows
        .iter()
        .map(|(id, version, data)| {
            let slug = data["slug"].as_str().unwrap_or_default().to_owned();
            (slug, (id.clone(), *version))
        })
        .collect();

    let mut posts: Vec<Value> = rows(state, "post")
        .await?
        .into_iter()
        .map(|r| r.2)
        .collect();
    posts.sort_by(|a, b| a["slug"].as_str().cmp(&b["slug"].as_str()));

    let mut pieces: Vec<Value> = rows(state, "composition")
        .await?
        .into_iter()
        .map(|r| r.2)
        .collect();
    pieces.sort_by(|a, b| {
        (a["type"].as_str(), a["version"].as_u64())
            .cmp(&(b["type"].as_str(), b["version"].as_u64()))
    });

    let mut pack = json!({
        "id": CELL_PACK_ID,
        "version": 1,
        "theme": theme,
        "modules": modules,
        "pages": page_rows.into_iter().map(|r| r.2).collect::<Vec<_>>(),
        "posts": posts,
    });
    let optional = [
        ("site", site),
        ("chrome", saved(state, "chrome").await?),
        ("languages", saved(state, "languages").await?),
        ("brain", saved(state, "brain").await?),
        ("layout", layout.map(Value::Bool)),
        (
            "compositions",
            (!pieces.is_empty()).then_some(Value::Array(pieces)),
        ),
    ];
    for (key, value) in optional {
        if let Some(value) = value {
            pack[key] = value;
        }
    }
    let pack: Pack = serde_json::from_value(pack).context("reading the site's state as a pack")?;
    Ok(Snapshot {
        pack,
        pages,
        theme_version,
    })
}
