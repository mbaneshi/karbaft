use crate::{app::AppState, forms::ClientKey, problem::Problem};
use axum::{
    Json, Router,
    extract::{FromRequestParts, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use karb_core::auth::{self, User};
use serde::Deserialize;

const COOKIE_NAME: &str = "karb_session";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/login", post(login))
        .route("/auth/logout", post(logout))
        .route("/auth/me", get(me))
        .route("/auth/password", post(change_password))
        .route("/auth/sessions/revoke", post(revoke_sessions))
        .route("/auth/setup", post(setup))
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

/// The per-username throttle key: case-folded, length-capped, so variants
/// of one name share a budget and a long name cannot bloat the map.
fn user_key(username: &str) -> String {
    username.trim().to_lowercase().chars().take(64).collect()
}

/// Failed sign-ins are counted per client address and per username (#53);
/// over either limit the attempt is refused before the password is checked.
/// Successful sign-ins are never counted.
async fn login(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    body: Result<Json<LoginBody>, JsonRejection>,
) -> Result<Response, Problem> {
    let Json(body) = body?;
    let now = state.clock.now();
    let user = user_key(&body.username);
    let wait = [
        state.login_by_ip.retry_after(&client, now),
        state.login_by_user.retry_after(&user, now),
    ]
    .into_iter()
    .flatten()
    .max();
    if let Some(wait) = wait {
        tracing::warn!(client = %client, "sign-in throttled");
        let secs = wait.num_seconds().max(1).to_string();
        return Ok((
            [(
                header::RETRY_AFTER,
                HeaderValue::from_str(&secs).expect("digits"),
            )],
            Problem::too_many_attempts(),
        )
            .into_response());
    }
    let token = match state
        .passwords
        .login(&state.pool, &body.username, &body.password)
        .await
    {
        Ok(token) => token,
        Err(e) => {
            if matches!(e, auth::AuthError::InvalidCredentials) {
                state.login_by_ip.record(&client, now);
                state.login_by_user.record(&user, now);
            }
            return Err(e.into());
        }
    };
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

#[derive(Deserialize)]
struct PasswordBody {
    current: String,
    new: String,
}

/// H0-10: changes the caller's password; every other session of theirs
/// ends, this one stays.
async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    CurrentUser(user): CurrentUser,
    body: Result<Json<PasswordBody>, JsonRejection>,
) -> Result<Response, Problem> {
    let Json(body) = body?;
    let token = token_from(&headers).ok_or_else(Problem::unauthorized)?;
    state
        .passwords
        .change_password(&state.pool, &user.sub, &body.current, &body.new, &token)
        .await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

/// H0-10: signs the caller out everywhere but here.
async fn revoke_sessions(
    State(state): State<AppState>,
    headers: HeaderMap,
    CurrentUser(user): CurrentUser,
) -> Result<Json<serde_json::Value>, Problem> {
    let token = token_from(&headers).ok_or_else(Problem::unauthorized)?;
    let revoked = auth::revoke_other_sessions(&state.pool, &user.sub, &token)
        .await
        .map_err(|e| Problem::internal(&e))?;
    Ok(Json(serde_json::json!({ "revoked": revoked })))
}

#[derive(Deserialize)]
struct SetupBody {
    token: String,
    password: String,
}

/// #201: the new owner sets a first password with the one-time setup link
/// and is signed in. The token is a credential: never logged. An unknown or
/// used link is `auth.link_invalid`, an expired one `auth.link_expired`.
async fn setup(
    State(state): State<AppState>,
    body: Result<Json<SetupBody>, JsonRejection>,
) -> Result<Response, Problem> {
    let Json(body) = body?;
    let username = auth::redeem_setup_link(&state.pool, &body.token, &body.password)
        .await
        .map_err(|e| match e {
            auth::AuthError::InvalidCredentials => Problem::new(
                StatusCode::BAD_REQUEST,
                "auth.link_invalid",
                "this setup link is not valid or was already used",
            ),
            e => e.into(),
        })?;
    let token = state
        .passwords
        .login(&state.pool, &username, &body.password)
        .await?;
    Ok((
        StatusCode::OK,
        [(header::SET_COOKIE, cookie_header(&state, &token, false))],
        Json(serde_json::json!({ "username": username })),
    )
        .into_response())
}
