use crate::phone_codes::{self, RESEND_SECS};
use crate::{app::AppState, limiter::ClientKey, problem::Problem};
use axum::{
    Json, Router,
    extract::{FromRequestParts, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use karb_core::auth::{self, Actor};
use karb_core::phone_signin::{self, CodeError, Purpose};
use karb_core::policy::Decision;
use karb_core::types::phone::Country;
use karb_core::types::phone::local_mobile;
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
        .route("/auth/methods", get(methods))
        .route("/auth/code", post(ask_code))
        .route("/auth/code/verify", post(verify_code))
        .route("/auth/phone", post(ask_phone_code))
        .route("/auth/phone/current", post(ask_current_code))
        .route("/auth/phone/verify", post(verify_phone))
}

/// The authenticated user, resolved from the session cookie.
pub struct CurrentUser(pub Actor);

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

/// A signed-in user who may read the site's visitor statistics.
pub struct Statistics;

impl FromRequestParts<AppState> for Statistics {
    type Rejection = Problem;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Problem> {
        let CurrentUser(user) = CurrentUser::from_request_parts(parts, state).await?;
        match state.policy.check(&user, "analytics:read") {
            Decision::Allow => Ok(Statistics),
            Decision::Deny { .. } => Err(Problem::forbidden()),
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

async fn me(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Json<serde_json::Value>, Problem> {
    // The verified phone as a hint only: the last four digits.
    let phone = phone_signin::phone_of(&state.pool, &user.sub)
        .await
        .map_err(|e| Problem::internal(&e))?
        .map(|p| karb_core::end_user::phone_hint(&p));
    Ok(Json(serde_json::json!({
        "sub": user.sub,
        "username": user.username,
        "perms": user.perms,
        "phone": phone,
    })))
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

// ------------------------------------------------- phone codes (#192)

#[derive(Deserialize)]
struct PhoneBody {
    phone: String,
}

#[derive(Deserialize)]
struct CodeBody {
    phone: String,
    code: String,
    /// Operators only: the second factor.
    #[serde(default)]
    password: Option<String>,
}

fn invalid_phone(country: Country) -> Problem {
    Problem::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "auth.invalid_phone",
        country.refusal(),
    )
}

fn code_problem(e: CodeError, country: Country) -> Problem {
    match e {
        CodeError::InvalidPhone => invalid_phone(country),
        CodeError::NoCode => Problem::new(
            StatusCode::BAD_REQUEST,
            "auth.code_invalid",
            "this code is not valid; ask for a new one",
        ),
        CodeError::WrongCode { left } => Problem::new(
            StatusCode::BAD_REQUEST,
            "auth.code_wrong",
            "the code is wrong",
        )
        .with_left(left),
        CodeError::Burnt => Problem::new(
            StatusCode::BAD_REQUEST,
            "auth.code_burnt",
            "too many wrong tries; ask for a new code",
        ),
        CodeError::PhoneTaken => Problem::new(
            StatusCode::CONFLICT,
            "auth.phone_taken",
            "another user has this phone",
        ),
        CodeError::TooSoon { .. } => too_many_codes(),
        CodeError::Other(e) => Problem::internal(&e),
    }
}

fn too_many_codes() -> Problem {
    Problem::new(
        StatusCode::TOO_MANY_REQUESTS,
        "auth.too_many_codes",
        "too many codes asked for; try again later",
    )
}

fn retry_after(wait: chrono::Duration, p: Problem) -> Response {
    let secs = wait.num_seconds().max(1).to_string();
    (
        [(
            header::RETRY_AFTER,
            HeaderValue::from_str(&secs).expect("digits"),
        )],
        p,
    )
        .into_response()
}

/// What the sign-in screen may offer, asked before anyone is signed in:
/// whether this site can send a code at all. It says nothing about any
/// account, and no more than asking for a code would.
async fn methods(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({ "code": state.phone_codes.ready() }))
}

/// The answer to every accepted code request, known number or not.
fn code_sent() -> Response {
    Json(serde_json::json!({
        "sent": true,
        "resend_after": RESEND_SECS,
        "ttl": phone_signin::CODE_TTL_SECS,
    }))
    .into_response()
}

/// Throttles, then the normalized phone; `Err` is the response to give.
fn admit(state: &AppState, client: &str, raw: &str) -> Result<String, Response> {
    let phone = local_mobile(raw, state.config.country)
        .ok_or_else(|| invalid_phone(state.config.country).into_response())?;
    let pc = &state.phone_codes;
    if !pc.ready() {
        return Err(Problem::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "auth.code_unavailable",
            "this site cannot send codes; sign in with the password",
        )
        .into_response());
    }
    let now = state.clock.now();
    if let Some(wait) = pc.wait(client, &phone, now) {
        tracing::warn!(client = %client, "sign-in code throttled");
        return Err(retry_after(wait, too_many_codes()));
    }
    pc.count_request(client, &phone, now);
    Ok(phone)
}

/// #192: asks for a sign-in code. The same answer whether or not the
/// number has an account; only a known number gets a code.
async fn ask_code(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    body: Result<Json<PhoneBody>, JsonRejection>,
) -> Result<Response, Problem> {
    let Json(body) = body?;
    let phone = match admit(&state, &client, &body.phone) {
        Ok(p) => p,
        Err(res) => return Ok(res),
    };
    let now = state.clock.now();
    if let Some(r) = phone_signin::request_sign_in(&state.pool, &phone, now)
        .await
        .map_err(|e| code_problem(e, state.config.country))?
    {
        state.phone_codes.count_site(now);
        phone_codes::deliver(&state, r, Purpose::SignIn);
    }
    Ok(code_sent())
}

/// #192: signs in with the code; an operator also gives the password (a
/// missing one leaves the code usable, a wrong one spends a try).
async fn verify_code(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    body: Result<Json<CodeBody>, JsonRejection>,
) -> Result<Response, Problem> {
    let Json(body) = body?;
    let phone = local_mobile(&body.phone, state.config.country)
        .ok_or_else(|| invalid_phone(state.config.country))?;
    let pc = &state.phone_codes;
    let now = state.clock.now();
    if let Some(wait) = pc.wrong_by_ip.retry_after(&client, now) {
        tracing::warn!(client = %client, "sign-in code check throttled");
        return Ok(retry_after(wait, Problem::too_many_attempts()));
    }
    let user_id = match phone_signin::check_sign_in(&state.pool, &phone, &body.code, now).await {
        Ok(u) => u,
        Err(e) => {
            if !matches!(e, CodeError::Other(_)) {
                pc.wrong_by_ip.record(&client, now);
            }
            return Err(code_problem(e, state.config.country));
        }
    };
    let user = auth::user_by_id(&state.pool, &user_id)
        .await
        .map_err(|e| Problem::internal(&e))?
        .ok_or_else(|| code_problem(CodeError::NoCode, state.config.country))?;
    let operator = phone_codes::is_operator(&user, pc.control_room);
    if operator {
        let Some(password) = body.password.as_deref().filter(|p| !p.is_empty()) else {
            return Err(Problem::new(
                StatusCode::UNAUTHORIZED,
                "auth.password_required",
                "this account also needs its password",
            ));
        };
        if !state
            .passwords
            .check_password(&state.pool, &user_id, password)
            .await?
        {
            pc.wrong_by_ip.record(&client, now);
            return Err(
                match phone_signin::miss(&state.pool, &phone, &user_id, now).await {
                    CodeError::WrongCode { left } => Problem::new(
                        StatusCode::BAD_REQUEST,
                        "auth.password_wrong",
                        "the password is wrong",
                    )
                    .with_left(left),
                    e => code_problem(e, state.config.country),
                },
            );
        }
    }
    let token = phone_signin::finish_sign_in(&state.pool, &phone, &user_id, operator, now)
        .await
        .map_err(|e| code_problem(e, state.config.country))?;
    Ok((
        StatusCode::NO_CONTENT,
        [(header::SET_COOKIE, cookie_header(&state, &token, false))],
    )
        .into_response())
}

#[derive(Deserialize)]
struct NewPhoneBody {
    phone: String,
    #[serde(flatten)]
    proof: Proof,
}

/// What a signed-in user shows before a door that outlives the session: a
/// new sign-in phone, a chat that gets codes, management rights.
#[derive(Default, Deserialize)]
pub(crate) struct Proof {
    /// The account's password, or [`Self::current_code`].
    #[serde(default)]
    pub(crate) password: Option<String>,
    /// The code sent to the phone the account has now.
    #[serde(default)]
    pub(crate) current_code: Option<String>,
}

/// The one place that asks: judges the proof and uses up its code.
pub(crate) async fn proven(
    state: &AppState,
    client: &str,
    user: &Actor,
    proof: &Proof,
) -> Result<(), Problem> {
    let Some((_, code)) = prove(state, client, user, proof).await? else {
        return Ok(());
    };
    phone_signin::spend_current(&state.pool, &user.sub, code, state.clock.now())
        .await
        .map_err(|e| code_problem(e, state.config.country))
}

fn can_text(state: &AppState) -> Result<(), Problem> {
    if state.phone_codes.sms.configured() {
        return Ok(());
    }
    Err(Problem::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "auth.code_unavailable",
        "this site cannot send text messages",
    ))
}

fn proof_required() -> Problem {
    Problem::new(
        StatusCode::FORBIDDEN,
        "auth.proof_required",
        "give your password or the code sent to your current phone",
    )
}

/// #192: a code to the phone the account has now, to prove it is at hand.
async fn ask_current_code(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    CurrentUser(user): CurrentUser,
) -> Result<Response, Problem> {
    can_text(&state)?;
    let current = phone_signin::phone_of(&state.pool, &user.sub)
        .await
        .map_err(|e| Problem::internal(&e))?
        .ok_or_else(proof_required)?;
    let phone = match admit(&state, &client, &current) {
        Ok(p) => p,
        Err(res) => return Ok(res),
    };
    send_verify(&state, &user.sub, &phone, None).await
}

/// Judges the password or the current phone's code. For a code, returns the
/// phone and the code, to be used up with the request. Passwords are counted
/// before they are judged.
async fn prove<'a>(
    state: &AppState,
    client: &str,
    user: &Actor,
    body: &'a Proof,
) -> Result<Option<(String, &'a str)>, Problem> {
    let now = state.clock.now();
    let pc = &state.phone_codes;
    if pc.wrong_by_ip.retry_after(client, now).is_some() {
        return Err(Problem::too_many_attempts());
    }
    if let Some(password) = body.password.as_deref().filter(|p| !p.is_empty()) {
        if !pc.proofs.allow(&user.sub, now) {
            return Err(Problem::too_many_attempts());
        }
        if state
            .passwords
            .check_password(&state.pool, &user.sub, password)
            .await?
        {
            return Ok(None);
        }
        pc.wrong_by_ip.record(client, now);
        return Err(auth::AuthError::WrongPassword.into());
    }
    let Some(code) = body.current_code.as_deref().filter(|c| !c.is_empty()) else {
        return Err(proof_required());
    };
    let current = phone_signin::check_current(&state.pool, &user.sub, code, now)
        .await
        .map_err(|e| {
            if matches!(e, CodeError::WrongCode { .. } | CodeError::Burnt) {
                pc.wrong_by_ip.record(client, now);
            }
            code_problem(e, state.config.country)
        })?;
    Ok(Some((current, code)))
}

async fn send_verify(
    state: &AppState,
    user_id: &str,
    phone: &str,
    spend: Option<(&str, &str)>,
) -> Result<Response, Problem> {
    let now = state.clock.now();
    let r = phone_signin::request_verify_spending(&state.pool, user_id, phone, spend, now)
        .await
        .map_err(|e| code_problem(e, state.config.country))?;
    state.phone_codes.count_site(now);
    phone_codes::deliver(state, r, Purpose::Verify);
    Ok(code_sent())
}

/// #192: a signed-in user asks for a code to the phone they want to add,
/// showing the password or a code from their current phone.
async fn ask_phone_code(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    CurrentUser(user): CurrentUser,
    body: Result<Json<NewPhoneBody>, JsonRejection>,
) -> Result<Response, Problem> {
    let Json(body) = body?;
    can_text(&state)?;
    if local_mobile(&body.phone, state.config.country).is_none() {
        return Err(invalid_phone(state.config.country));
    }
    let spend = prove(&state, &client, &user, &body.proof).await?;
    let phone = match admit(&state, &client, &body.phone) {
        Ok(p) => p,
        Err(res) => return Ok(res),
    };
    let spend = spend.as_ref().map(|(p, c)| (p.as_str(), *c));
    send_verify(&state, &user.sub, &phone, spend).await
}

/// #192: the code sent to the new phone makes it the user's.
async fn verify_phone(
    State(state): State<AppState>,
    ClientKey(client): ClientKey,
    headers: HeaderMap,
    CurrentUser(user): CurrentUser,
    body: Result<Json<CodeBody>, JsonRejection>,
) -> Result<Response, Problem> {
    let Json(body) = body?;
    let pc = &state.phone_codes;
    let now = state.clock.now();
    if let Some(wait) = pc.wrong_by_ip.retry_after(&client, now) {
        return Ok(retry_after(wait, Problem::too_many_attempts()));
    }
    let token = token_from(&headers).ok_or_else(Problem::unauthorized)?;
    let site = state.live.site().name.clone();
    let notice = crate::wording::t(state.live.base(), "phone_changed").replace("{site}", &site);
    let change = phone_signin::Change {
        keep_token: &token,
        notice: &notice,
    };
    let (phone, code) = (&body.phone, &body.code);
    match phone_signin::confirm_verify(&state.pool, &user.sub, phone, code, change, now).await {
        Ok(()) => Ok(StatusCode::NO_CONTENT.into_response()),
        Err(e) => {
            if matches!(e, CodeError::WrongCode { .. } | CodeError::Burnt) {
                pc.wrong_by_ip.record(&client, now);
            }
            Err(code_problem(e, state.config.country))
        }
    }
}
