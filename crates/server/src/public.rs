//! The public site: `GET /` and theme static files.

use crate::app::AppState;
use axum::{
    Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use minijinja::context;

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/", get(home))
        .route("/static/{*path}", get(static_file))
}

async fn home(State(state): State<AppState>) -> Response {
    let site = state.live.site();
    match state.renderer.render(
        "home.html",
        context! { site => minijinja::Value::from(minijinja::value::Serde(&*site)) },
    ) {
        Ok(html) => Html(html).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "home.html render failed");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Html(state.renderer.render_error()),
            )
                .into_response()
        }
    }
}

async fn static_file(State(state): State<AppState>, Path(path): Path<String>) -> Response {
    match state.renderer.static_file(&path) {
        Some((bytes, mime)) => (
            [
                (header::CONTENT_TYPE, mime),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_owned()),
            ],
            bytes,
        )
            .into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
