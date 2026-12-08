//! The theme's live verdict (#82, FD-27): the dashboard sends a draft
//! `theme` value and gets back what the site would render, from the same
//! Rust derivation the renderer and the CI contrast gate use. Writes
//! nothing; saving stays `settings.update` (or a changeset).

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    routing::post,
};
use ground_core::{
    policy::Decision,
    settings::SettingsError,
    site::theme::ThemeSettings,
    theme::{DeriveError, shown_ratio},
};
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new().route("/theme/derive", post(derive))
}

/// `200 {ok: true, derivation_version, modes, bands, statics, verdict, css}`
/// for a theme that derives; `200 {ok: false, refusal: {field, scope, text,
/// surface, ratio, min, suggestion, message}}` when an exact colour cannot
/// serve its role; `422` for a value the schema refuses. Needs
/// `settings:write` (it is the brand screen's helper).
async fn derive(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    body: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Problem> {
    if let Decision::Deny { .. } = state.policy.check(&user, "settings:write") {
        return Err(Problem::forbidden());
    }
    let Json(body) = body?;
    let theme: ThemeSettings = match state.settings.check("theme", body.clone()) {
        Ok(v) => serde_json::from_value(v).map_err(|e| Problem::internal(&e.into()))?,
        // The schema passed and only the contrast rule refused: answer
        // with the refusal's details.
        Err(SettingsError::Invalid(e)) if e.codes.values().all(|c| c == "contrast") => {
            serde_json::from_value(ThemeSettings::upgrade_value(body))
                .map_err(|e| Problem::internal(&e.into()))?
        }
        Err(e) => return Err(e.into()),
    };
    match theme.derive() {
        Ok(d) => {
            let mut out = d.to_json();
            out["ok"] = json!(true);
            out["css"] = json!(d.css());
            Ok(Json(out))
        }
        Err(DeriveError::Refused(r)) => Ok(Json(json!({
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
        }))),
        Err(e) => Err(Problem::invalid_field(
            "/derivation_version",
            "maximum",
            &e.to_string(),
        )),
    }
}
