//! A site's pieces over HTTP (UI primitives stage 5c-2, ADR 0039): where a
//! piece is used, and adopt, which proposes one changeset that pins every
//! linked use to another version, previewed page by page before approval.

use crate::{api::auth::CurrentUser, app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use karb_core::{
    auth::Actor,
    ctx::Ctx,
    policy::Decision,
    site::{composition, library},
};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/compositions/shipped", get(shipped))
        .route("/compositions/{type}/uses", get(uses))
        .route("/compositions/{type}/adopt", post(adopt))
}

fn require(state: &AppState, user: &Actor, perm: &str) -> Result<(), Problem> {
    match state.policy.check(user, perm) {
        Decision::Allow => Ok(()),
        Decision::Deny { .. } => Err(Problem::forbidden()),
    }
}

/// `[{type, version, label, variants}]`: the latest version of each piece
/// whose type has a template block, the base catalogue's twins (stage 5d),
/// for the editor's picker and its convert.
async fn shipped(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<Value>, Problem> {
    require(&state, &user, "page:read")?;
    let twins = composition::latest_each().into_iter();
    let twins = twins.filter(|p| composition::has_template(&p.type_));
    let items: Vec<Value> = twins
        .map(|p| {
            let variants: Vec<&str> = p.variants.iter().map(|v| v.id.as_str()).collect();
            json!({"type": p.type_, "version": p.version, "label": p.label, "variants": variants})
        })
        .collect();
    Ok(Json(Value::Array(items)))
}

/// `{items: [{page_id, slug, title, instance, version}]}`: every linked use.
async fn uses(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(type_): Path<String>,
) -> Result<Json<Value>, Problem> {
    require(&state, &user, "page:read")?;
    let mut conn = state
        .read_pool
        .acquire()
        .await
        .map_err(|e| Problem::internal(&e.into()))?;
    let items = library::uses(&mut conn, &type_)
        .await
        .map_err(|e| Problem::internal(&e))?;
    Ok(Json(json!({ "items": items })))
}

#[derive(Deserialize)]
struct AdoptIn {
    to: u32,
}

/// Proposes the changeset and returns its view (each changed page with its
/// preview). 422 `composition.version` for a version the library does not
/// hold; 409 `composition.none` when no use would move.
async fn adopt(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(type_): Path<String>,
    Json(input): Json<AdoptIn>,
) -> Result<Json<Value>, Problem> {
    require(&state, &user, "page:write")?;
    let Some(piece) = composition::piece(&type_, input.to) else {
        let message = "the library has no such version of this piece";
        return Err(Problem::invalid_field(
            "/to",
            "composition.version",
            message,
        ));
    };
    let mut conn = state
        .pool
        .acquire()
        .await
        .map_err(|e| Problem::internal(&e.into()))?;
    let ops = library::adopt_ops(&mut conn, &type_, input.to)
        .await
        .map_err(|e| Problem::internal(&e))?;
    drop(conn);
    if ops.is_empty() {
        let detail = "every linked use is already at this version";
        return Err(Problem::new(
            StatusCode::CONFLICT,
            "composition.none",
            detail,
        ));
    }
    let summary = format!(
        "به‌روزرسانی «{}» به نسخهٔ {} در {} صفحه",
        piece.label,
        input.to,
        ops.len()
    );
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let id = state.changesets.propose(&ctx, &summary, ops, None).await?;
    let view = state
        .changesets
        .get(&id)
        .await
        .map_err(|e| Problem::internal(&e))?
        .ok_or_else(Problem::changeset_not_found)?;
    Ok(Json(json!(view)))
}
