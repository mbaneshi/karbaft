//! The `languages` settings group (ADR 0028): the site's base language and
//! the extra languages its public pages are offered in. Hidden from the
//! generated settings form until the dashboard has a language screen.

use super::SettingsGroup;
use crate::command::FieldErrors;
use crate::text::Lang;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Languages {
    /// The language owner-written text is in; it also decides how that text
    /// is normalised on save.
    #[serde(default)]
    #[schemars(extend("x-label" = "زبان اصلی", "x-hidden" = true))]
    pub base: Lang,
    /// Extra languages switched on, never the base and never twice.
    #[serde(default)]
    #[schemars(extend("x-label" = "زبان‌های دیگر", "x-hidden" = true))]
    pub enabled: Vec<Lang>,
}

impl SettingsGroup for Languages {
    const GROUP: &'static str = "languages";
    const LABEL: &'static str = "زبان‌ها";
    const AUDIT_VALUES: &'static [&'static str] = &["base", "enabled"];
    const LISTED: bool = false;

    fn check(&self) -> Result<(), FieldErrors> {
        // Only `ar` and `en` have public addresses so far.
        if self.enabled.contains(&Lang::Fa) {
            let mut e = FieldErrors::default();
            e.insert(
                "/enabled".to_owned(),
                "languages.enabled".to_owned(),
                "Persian cannot be a second language yet".to_owned(),
            );
            return Err(e);
        }
        let mut seen = vec![self.base];
        for lang in &self.enabled {
            if seen.contains(lang) {
                let mut e = FieldErrors::default();
                e.insert(
                    "/enabled".to_owned(),
                    "languages.enabled".to_owned(),
                    format!("{} is the base language or listed twice", lang.as_str()),
                );
                return Err(e);
            }
            seen.push(*lang);
        }
        Ok(())
    }
}
