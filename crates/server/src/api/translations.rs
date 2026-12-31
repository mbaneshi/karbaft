//! The translation view for the dashboard: base text beside the translation,
//! per record and language. Writing goes through the `translation.set` and
//! `translation.delete` commands (`POST /v1/commands/...`).

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem, translations_view::view};
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use karb_core::text::Lang;
use karb_core::{command::CommandError, policy::Decision, settings::languages::Languages};
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new().route("/translations/{lang}/{type}/{id}", get(read))
}

async fn read(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path((lang, target_type, id)): Path<(Lang, String, String)>,
) -> Result<Json<Value>, Problem> {
    if let Decision::Deny { .. } = state.policy.check(&user, "translation:write") {
        return Err(Problem::forbidden());
    }
    let enabled = state
        .settings
        .get_typed::<Languages>()
        .await
        .map_err(|e| Problem::internal(&e))?
        .enabled;
    if !enabled.contains(&lang) {
        return Err(Problem::invalid_field(
            "/lang",
            "translation.lang_off",
            "this language is not enabled for the site",
        ));
    }
    let mut conn = state
        .pool
        .acquire()
        .await
        .map_err(|e| Problem::internal(&e.into()))?;
    match view(&state.settings, &mut conn, &target_type, &id, lang).await {
        Ok(v) => Ok(Json(json!(v))),
        Err(CommandError::EntityNotFound) => Err(Problem::entity_not_found()),
        Err(CommandError::Invalid(_)) => Err(Problem::invalid_field(
            "/type",
            "translation.target",
            "translate a `page`, or `settings` `site` / `chrome`",
        )),
        Err(e) => Err(Problem::internal(&anyhow::anyhow!("{e}"))),
    }
}
