//! What the brand screen is told of a draft theme.

use karb_core::sdk::{Value, json};
use karb_theme::settings::ThemeSettings;
use karb_theme::{DeriveError, shown_ratio};

/// `{ok: true, derivation_version, modes, bands, statics, verdict, css}` for a
/// theme that derives; `{ok: false, refusal: {field, scope, text, surface,
/// ratio, min, suggestion, message}}` when an exact colour cannot serve its
/// role. An error: this build does not have the theme's derivation.
pub fn theme_verdict(theme: &ThemeSettings) -> Result<Value, DeriveError> {
    match theme.derive() {
        Ok(d) => {
            let mut out = d.to_json();
            out["ok"] = json!(true);
            out["css"] = json!(d.css());
            Ok(out)
        }
        Err(DeriveError::Refused(r)) => Ok(json!({
            "ok": false,
            "refusal": {
                "field": r.field,
                "scope": r.scope,
                "text": r.text,
                "surface": r.surface,
                "ratio": shown_ratio(r.ratio),
                "min": r.min,
                "suggestion": r.suggestion.to_string(),
                "message": r.to_string(),
            },
        })),
        Err(e) => Err(e),
    }
}
