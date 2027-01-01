//! What the host keeps of `/v1/storage`: who is calling, and `POST
//! /storage/small?filename=&kind=&subject=`, the upload whose bytes pass
//! through here. Its size limit is the site's config, and cutting off a slow
//! body is the work of who listens. Every other address is `karb-files`' own.
//!
//! An end user has private small files only ([`karb_files::MEMBER_LIMITS`]). An
//! empty file, a file over their count and an upload over their hourly cap are
//! refused. They upload one file at a time (a second gets 429; a body that
//! stalls 20 s or takes over 2 minutes ends with 408 and frees the turn), and
//! their storage is shut while no configured app may be served.

use crate::{
    api::auth::CurrentUser,
    app::AppState,
    app_mounts::member_storage_open,
    module_pages::caller_ctx,
    problem::Problem,
    storage::{MemberTurn, body_problem, problem},
};
use axum::{
    Json, Router,
    body::Body,
    extract::{FromRequestParts, Query, State},
    http::{HeaderMap, StatusCode, header, request::Parts},
    routing::post,
};
use karb_core::{auth::Actor as User, end_user, policy::Decision};
use karb_files::{
    Caller, FileView, KeepError, Kind, Sees, Storage, StorageError, SubjectRefused, valid_subject,
};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new().route(
        "/storage/small",
        post(small).layer(axum::extract::DefaultBodyLimit::disable()),
    )
}

/// Whose call to `/v1/storage` it is.
pub(crate) enum Asks {
    Person(User),
    Customer(String),
}

/// A person signed in to the dashboard, else the customer signed in to the
/// site; with `X-Karb-As: member` the dashboard's session is not looked at. A
/// customer needs an app that may be served right now, too.
pub(crate) async fn who_asks(parts: &mut Parts, state: &AppState) -> Result<Asks, Problem> {
    let as_member = parts.headers.get("x-karb-as");
    let refused = match as_member.is_some_and(|v| v == "member") {
        true => Problem::unauthorized(),
        false => match CurrentUser::from_request_parts(parts, state).await {
            Ok(CurrentUser(user)) => return Ok(Asks::Person(user)),
            Err(e) => e,
        },
    };
    let customer = state.files.subjects().subject(parts).await;
    let customer = customer.filter(|subject| valid_subject(subject));
    match customer.filter(|_| member_storage_open(state)) {
        Some(subject) => Ok(Asks::Customer(subject)),
        None => Err(refused),
    }
}

/// Who is calling, as [`Caller`] knows them.
struct StorageCaller(Caller);

impl StorageCaller {
    /// The subject of a new file; see [`Caller::subject_for`].
    fn subject_for(&self, requested: Option<&str>) -> Result<String, Problem> {
        self.0.subject_for(requested).map_err(|e| match e {
            SubjectRefused::NotTheirs => Problem::forbidden(),
            SubjectRefused::Invalid => {
                Problem::invalid_field("/subject_id", "storage.invalid", "invalid subject")
            }
        })
    }

    /// The store, under this caller's quota.
    fn storage(&self, state: &AppState) -> Storage {
        match self.0.limits() {
            Some(l) => state.files.storage.with_quota(l.quota_bytes),
            None => state.files.storage.clone(),
        }
    }
}

impl FromRequestParts<AppState> for StorageCaller {
    type Rejection = Problem;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Problem> {
        let asks = who_asks(parts, state).await?;
        let caller = match asks {
            Asks::Person(user) => {
                let holds = |right| state.policy.check(&user, right) == Decision::Allow;
                let sees = Sees {
                    site_only: !holds("storage:members"),
                    every_chat: holds("data:read"),
                };
                if !holds("storage:write") {
                    return Err(Problem::forbidden());
                }
                Caller::person(caller_ctx(state, user), sees)
            }
            Asks::Customer(subject) => {
                let ctx = caller_ctx(state, end_user::actor(&subject, Vec::new()));
                let limits = state.files.subjects().limits();
                Caller::end_user(ctx, subject, limits)
            }
        };
        Ok(StorageCaller(caller))
    }
}

#[derive(Deserialize)]
struct SmallQuery {
    filename: String,
    #[serde(default)]
    kind: Kind,
    subject: Option<String>,
}

/// The server-side path: the body is the file, its type the request's
/// `Content-Type`. Capped at `max_small_bytes`.
async fn small(
    State(state): State<AppState>,
    caller: StorageCaller,
    Query(q): Query<SmallQuery>,
    headers: HeaderMap,
    body: Body,
) -> Result<(StatusCode, Json<Value>), Problem> {
    // A customer has no site media.
    if q.kind == Kind::Media && caller.0.limits().is_some() {
        return Err(Problem::forbidden());
    }
    let subject = caller.subject_for(q.subject.as_deref())?;
    // Before the body is read: a refused attempt costs nothing.
    let turn = match caller.0.limits() {
        Some(_) => Some(
            state
                .files
                .try_member_turn(&subject)
                .ok_or_else(Problem::rate_limited)?,
        ),
        None => None,
    };
    let now = karb_core::clock::Clock::now(state.clock.as_ref());
    if caller.0.limits().is_some() && !state.files.member_may_upload(&subject, now) {
        return Err(Problem::rate_limited());
    }
    let cap = state.config.storage.site_cap_bytes;
    // Full already: refused before the body is read.
    state.files.check_site_cap(cap, 1, now).await?;
    let max = state.files.storage.limits().max_small_bytes;
    // A stalled or dripping client is cut off; `turn` drops with the error.
    let bytes = state
        .files
        .read_upload_body(body, max)
        .await
        .map_err(|e| body_problem(e, max))?;
    state
        .files
        .check_site_cap(cap, bytes.len() as u64, now)
        .await?;
    if caller.0.limits().is_some() && bytes.is_empty() {
        return Err(problem(StorageError::Invalid("empty file".into())));
    }
    let ct = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_owned();
    // On its own task: a client that hangs up drops this future, and the
    // store must still finish, or clean up after itself.
    let f = tokio::spawn(store(state, caller, turn, subject, q, ct, bytes))
        .await
        .map_err(|e| Problem::internal(&e.into()))??;
    Ok((StatusCode::CREATED, Json(json!(f))))
}

/// The part of [`small`] that writes.
async fn store(
    state: AppState,
    caller: StorageCaller,
    // Kept to the end, so the count stays true while this file is added.
    _turn: Option<MemberTurn>,
    subject: String,
    q: SmallQuery,
    content_type: String,
    bytes: Vec<u8>,
) -> Result<FileView, Problem> {
    let storage = caller.storage(&state);
    caller
        .0
        .keep_small(
            &storage,
            &subject,
            q.kind,
            &q.filename,
            &content_type,
            bytes,
        )
        .await
        .map_err(|e| match e {
            KeepError::TooMany(max) => Problem::new(
                StatusCode::CONFLICT,
                "storage.quota_exceeded",
                format!("at most {max} files can be kept"),
            ),
            KeepError::Nobody => Problem::unauthorized(),
            KeepError::Store(e) => problem(e),
            KeepError::Failed(e) => Problem::internal(&e),
        })
}
