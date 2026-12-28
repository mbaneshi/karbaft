//! The page's save asks the readability measure ([`crate::theme::readable`]):
//! here are the rows it needs, the theme's and the page's earlier versions.

use super::Page;
use super::composition::is_instance;
use super::expand::detached;
use super::theme::ThemeSettings;
use crate::command_error::{CommandError, FieldErrors};
use crate::theme::{finding::Nearest, readable::unreadable};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqliteConnection;
use std::collections::HashSet;

/// [`unreadable`] as the page's save asks it: against the stored row, and
/// against the page's earlier versions only when the row does not explain a
/// finding (a restore, or a removed box put back).
pub(crate) async fn refuse(
    tx: &mut SqliteConnection,
    id: Option<&str>,
    before: Option<&Value>,
    after: &Value,
) -> Result<(), CommandError> {
    let row: Option<String> =
        sqlx::query_scalar(r#"SELECT value FROM settings WHERE "group" = 'theme'"#)
            .fetch_optional(&mut *tx)
            .await
            .map_err(anyhow::Error::from)?;
    let settings: ThemeSettings = match row {
        Some(v) => serde_json::from_str::<Value>(&v)
            .ok()
            .and_then(|v| serde_json::from_value(ThemeSettings::upgrade_value(v)).ok())
            .unwrap_or_default(),
        None => ThemeSettings::default(),
    };
    let Ok(look) = settings.derive() else {
        return Ok(());
    };
    let mut found = unreadable(after, before, &look);
    if let (false, Some(id)) = (found.is_empty(), id) {
        let history: Vec<String> =
            sqlx::query_scalar("SELECT body FROM document_version WHERE kind = 'page' AND id = ?")
                .bind(id)
                .fetch_all(&mut *tx)
                .await
                .map_err(anyhow::Error::from)?;
        let history: Vec<Value> = history
            .iter()
            .filter_map(|b| serde_json::from_str(b).ok())
            .collect();
        found = unreadable(after, before.into_iter().chain(&history), &look);
    }
    if let Some(before) = before {
        let mut shown = detached_pictures(before, after);
        found.retain(|f| {
            let node = f.at.strip_suffix("/style/scrim");
            let key = node.and_then(|at| after.pointer(at)).map(picture);
            match key.and_then(|k| shown.iter().position(|s| *s == k)) {
                Some(i) => {
                    shown.swap_remove(i);
                    false
                }
                None => true,
            }
        });
    }
    if found.is_empty() {
        return Ok(());
    }
    let mut errors = FieldErrors::default();
    for f in found {
        let (value, hint) = match f.nearest {
            Some(Nearest::Veil(v)) => (v, "پردهٔ پررنگ‌تر را انتخاب کنید"),
            Some(Nearest::Text(_)) => ("text.default", "رنگ متن اصلی را انتخاب کنید"),
            _ => ("remove", "تصویر را بردارید"),
        };
        errors.insert(
            format!("/data{}", f.at),
            format!("contrast.use.{value}"),
            format!("متن روی این پرده خوانا نیست؛ {hint}."),
        );
    }
    Err(CommandError::Invalid(errors))
}

/// A box's picture and veil.
fn picture(node: &Value) -> (String, String) {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    (
        text(&node["props"]["backdrop"]),
        text(&node["style"]["scrim"]),
    )
}

/// What the stored page showed through the pieces `after` no longer has as
/// pieces: a detach puts those boxes on the page under new ids, so they are
/// told by their picture and veil, one for one.
fn detached_pictures(before: &Value, after: &Value) -> Vec<(String, String)> {
    let tree = |v: &Value| Page::deserialize(v).ok().map(|p| p.doc.to_node());
    let (Some(before), Some(after)) = (tree(before), tree(after)) else {
        return vec![];
    };
    let kept: HashSet<&str> = after.walk().map(|(_, n)| n.id.as_str()).collect();
    let mut out = vec![];
    let gone = before.walk().filter(|(_, n)| {
        is_instance(&n.type_, n.version.is_some()) && !kept.contains(n.id.as_str())
    });
    for (_, instance) in gone {
        for node in detached(&before, instance).unwrap_or_default() {
            pictures(&json!(node), &mut out);
        }
    }
    out
}

fn pictures(node: &Value, out: &mut Vec<(String, String)>) {
    if node["props"]["backdrop"].is_string() && node["style"]["scrim"].is_string() {
        out.push(picture(node));
    }
    for child in node["children"].as_array().into_iter().flatten() {
        pictures(child, out);
    }
}
