//! The page's save asks the readability measure ([`crate::theme::readable`]):
//! here are the rows it needs, the theme's and the page's earlier versions.

use super::theme::ThemeSettings;
use crate::command_error::{CommandError, FieldErrors};
use crate::theme::{finding::Nearest, readable::unreadable};
use serde_json::Value;
use sqlx::SqliteConnection;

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
