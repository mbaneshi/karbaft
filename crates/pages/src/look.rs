//! `pages.look`: what a public page takes of the program's two groups. A group
//! that cannot be read is `null` here, and said in the log; the reader then
//! takes the default.

use crate::settings::header::HeaderSettings;
use crate::settings::theme::ThemeGroup;
use karb_core::sdk::{CommandError, NamedRead, Read, Value, json};

pub(crate) fn read() -> NamedRead {
    NamedRead::new("pages.look")
        .value("theme")
        .gives(&["json"])
        .value("header")
        .gives(&["stay"])
        .load(|read, _| Box::pin(look(read)))
}

/// The theme is one text: it holds nested choices, which a field cannot.
async fn look(read: &mut Read) -> Result<Value, CommandError> {
    let theme = read.settings::<ThemeGroup>().await;
    let theme = theme.and_then(|g| {
        let text = serde_json::to_string(&g.0).map_err(karb_core::sdk::anyhow::Error::from)?;
        Ok(json!({ "json": text }))
    });
    let theme = theme.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "theme settings unreadable; using defaults");
        Value::Null
    });
    let header = match read.settings::<HeaderSettings>().await {
        Ok(h) => json!({ "stay": h.stay }),
        Err(e) => {
            tracing::warn!(error = %e, "header settings unreadable; the header scrolls away");
            Value::Null
        }
    };
    Ok(json!({ "theme": theme, "header": header }))
}
