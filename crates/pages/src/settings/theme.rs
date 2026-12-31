//! The `theme` settings group: a shell around [`ThemeSettings`], which lives
//! in `karb-theme` under the kernel. The stored value and the schema are the
//! value's own, its title included.

use karb_core::sdk::{FieldErrors, SettingsGroup};
use karb_theme::settings::ThemeSettings;
use karb_theme::{self as theme, CURRENT_DERIVATION, DeriveError, scale};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct ThemeGroup(pub ThemeSettings);

impl SettingsGroup for ThemeGroup {
    const GROUP: &'static str = "theme";
    /// A theme stored by a later release may hold a key this one lacks (the
    /// way back reads it, leaves the key out): see docs/architecture/STORED_SHAPES.md.
    const TOLERANT_READ: bool = true;
    const LABEL: &'static str = "رنگ و فونت";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "preset",
        "look",
        "primary",
        "accent",
        "type_pair",
        "roundness",
        "density",
        "motion",
        "heading_face",
        "body_face",
        "scales",
        "palette",
        "derivation_version",
    ];

    fn upgrade(value: Value) -> Value {
        ThemeSettings::upgrade_value(value)
    }

    /// Refuses a theme the derivation refuses (naming the pair, the ratio
    /// and the nearest passing colour) or a derivation version this build
    /// does not have.
    fn check(&self) -> Result<(), FieldErrors> {
        let chosen = &self.0;
        let mut errors = FieldErrors::default();
        if chosen.derivation_version > CURRENT_DERIVATION {
            errors.insert(
                "/derivation_version".to_owned(),
                "maximum".to_owned(),
                format!("this build derives versions 1 to {CURRENT_DERIVATION}"),
            );
            return Err(errors);
        }
        for (at, code) in scale::check_order(&chosen.choices()) {
            let why = "each step must be larger than the one before it";
            errors.insert(at, code, why.to_owned());
        }
        if !errors.codes.is_empty() {
            return Err(errors);
        }
        match chosen.derive() {
            Ok(_) => {
                let input = chosen.input().ok_or_else(|| errors.clone())?;
                for (at, code, why) in theme::palette::problems(&input) {
                    errors.insert(at, code, why);
                }
                if errors.codes.is_empty() {
                    Ok(())
                } else {
                    Err(errors)
                }
            }
            Err(DeriveError::Refused(r)) => {
                errors.insert(
                    format!("/{}", r.field),
                    "contrast".to_owned(),
                    r.to_string(),
                );
                Err(errors)
            }
            Err(e) => {
                errors.insert(String::new(), "invalid".to_owned(), e.to_string());
                Err(errors)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_is_accepted() {
        assert!(ThemeGroup::default().check().is_ok());
    }

    #[test]
    fn rejects_a_future_derivation_version() {
        let t = ThemeGroup(ThemeSettings {
            derivation_version: CURRENT_DERIVATION + 1,
            ..Default::default()
        });
        let e = t.check().unwrap_err();
        assert_eq!(
            e.codes.get("/derivation_version").map(String::as_str),
            Some("maximum")
        );
    }

    #[test]
    fn the_shell_shows_in_neither_the_schema_nor_the_value() {
        let shell = schemars::schema_for!(ThemeGroup);
        let value = schemars::schema_for!(ThemeSettings);
        let text = |s| serde_json::to_string(&s).unwrap();
        assert_eq!(text(shell), text(value));
        let stored = serde_json::to_string(&ThemeGroup::default()).unwrap();
        assert_eq!(
            stored,
            serde_json::to_string(&ThemeSettings::default()).unwrap()
        );
    }
}
