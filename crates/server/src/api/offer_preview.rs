//! `GET /v1/offers/{id}/preview`: a draft offer as its reader will see it,
//! for the signed-in person who is about to make it ready. The page's data
//! comes from `crm.offer.preview` (which checks the permission) and is drawn
//! with the public page's own template; the button does nothing.

use crate::api::auth::CurrentUser;
use crate::public::{base_ctx, not_found, server_error};
use crate::{app::AppState, demo_link::with_headers, problem::Problem};
use axum::{
    Router,
    extract::{Path, State},
    middleware::map_response,
    response::{Html, IntoResponse, Response},
    routing::get,
};
use karb_core::ctx::Ctx;
use minijinja::{Value, context};
use serde_json::json;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/offers/{id}/preview", get(preview))
        .layer(map_response(with_headers))
}

async fn preview(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
    Path(id): Path<i64>,
) -> Result<Response, Problem> {
    if !state.modules.is_enabled("crm") {
        return Ok(not_found(&state).await);
    }
    let ctx = Ctx {
        lang: None,
        actor: user,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let mut data = state
        .commands
        .run(&ctx, "crm.offer.preview", json!({ "id": id }))
        .await?;
    data["preview"] = json!(true);
    // The button is shown and does nothing: it has no address yet.
    data["path"] = json!("");
    let data = Value::from(minijinja::value::Serde(&data));
    let template = "crm/offer.html";
    let (site, theme) = base_ctx(&state).await;
    let page = context! { path => "/proposal" };
    Ok(
        match state.renderer.render(
            template,
            context! { site, theme, data, page, sent => false },
        ) {
            Ok(html) => Html(html).into_response(),
            Err(e) => server_error(&state, template, &e),
        },
    )
}
