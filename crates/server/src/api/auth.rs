use crate::{app::AppState, problem::Problem};
use axum::{
    Json, Router,
    extract::{FromRequestParts, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use ground_core::auth::{self, User};
use serde::Deserialize;

const COOKIE_NAME: &str = "ground_session";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/me", get(me))
}

/// The authenticated user, resolved from the session cookie.
pub struct CurrentUser(pub User);

fn token_from(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == COOKIE_NAME)
        .map(|(_, v)| v.to_owned())
        .filter(|v| !v.is_empty())
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = Problem;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Problem> {
        let token = token_from(&parts.headers).ok_or_else(Problem::unauthorized)?;
        match auth::session_user(&state.pool, &token).await {
            Ok(Some(user)) => Ok(CurrentUser(user)),
            Ok(None) => Err(Problem::unauthorized()),
            Err(e) => Err(Problem::internal(&e)),
        }
    }
}

fn cookie_header(state: &AppState, value: &str, clear: bool) -> HeaderValue {
    let mut c = format!("{COOKIE_NAME}={value}; HttpOnly; SameSite=Lax; Path=/");
    if clear {
        c.push_str("; Max-Age=0");
    }
    if state.config.base_url.scheme() == "https" {
        c.push_str("; Secure");
    }
    HeaderValue::from_str(&c).expect("cookie is ASCII")
}

#[derive(Deserialize)]
struct LoginBody {
    username: String,
    password: String,
}

async fn login(
    State(state): State<AppState>,
    body: Result<Json<LoginBody>, JsonRejection>,
) -> Result<Response, Problem> {
    let Json(body) = body?;
    let token = state
        .passwords
        .login(&state.pool, &body.username, &body.password)
        .await?;
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, cookie_header(&state, &token, false))],
    )
        .into_response())
}

/// Always clears the cookie, even with no (or an expired) session.
async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, Problem> {
    if let Some(token) = token_from(&headers) {
        auth::logout(&state.pool, &token)
            .await
            .map_err(|e| Problem::internal(&e))?;
    }
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, cookie_header(&state, "", true))],
    )
        .into_response())
}

async fn me(CurrentUser(user): CurrentUser) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "sub": user.sub,
        "username": user.username,
        "perms": user.perms,
    }))
}
