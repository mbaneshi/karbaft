//! How a public page looks, asked by name: `pages.look`.

use karb_core::sdk::{Read, json};
use karb_theme::settings::ThemeSettings;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Look {
    pub theme: ThemeSettings,
    /// The header stays in view.
    pub stay: bool,
}

/// The stored look; the default where it cannot be read, or nobody answers.
pub async fn look(read: &mut Read) -> Look {
    let found = match read.ask("pages.look", json!({})).await {
        Ok(Some(found)) => found,
        nothing => {
            let error = nothing.err().map(|e| e.to_string());
            tracing::warn!(?error, "theme settings unreadable; using defaults");
            tracing::warn!(
                ?error,
                "header settings unreadable; the header scrolls away"
            );
            return Look::default();
        }
    };
    let theme = found["theme"]["json"].as_str();
    let theme = theme.and_then(|t| serde_json::from_str(t).ok());
    Look {
        theme: theme.unwrap_or_default(),
        stay: found["header"]["stay"] == true,
    }
}
