//! What the host keeps of `/v1/storage`: who is calling, and the upload whose
//! bytes pass through here. Its size limit is the site's config, and cutting
//! off a slow body is the work of who listens.

use super::storage::file_kind;
use crate::{
    api::auth::CurrentUser,
    app::AppState,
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
use karb_core::{auth::Actor, ctx::Ctx, policy::Decision};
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

/// Who is calling, as [`Caller`] knows them, and what the server asks of them.
pub struct StorageCaller(pub(super) Caller);

impl StorageCaller {
    /// The subject of a new file; see [`Caller::subject_for`].
    pub(super) fn subject_for(&self, requested: Option<&str>) -> Result<String, Problem> {
        self.0.subject_for(requested).map_err(|e| match e {
            SubjectRefused::NotTheirs => Problem::forbidden(),
            SubjectRefused::Invalid => {
                Problem::invalid_field("/subject_id", "storage.invalid", "invalid subject")
            }
        })
    }

    pub(super) async fn subject_of(&self, state: &AppState, id: &str) -> Result<String, Problem> {
        let storage = &state.files.storage;
        self.0.subject_of(storage, id).await.map_err(problem)
    }

    /// Refuses a caller under [`karb_files::MemberLimits`].
    pub(super) fn unrestricted(&self) -> Result<(), Problem> {
        match self.0.limits() {
            Some(_) => Err(Problem::forbidden()),
            None => Ok(()),
        }
    }

    /// The store, under this caller's quota.
    pub(super) fn storage(&self, state: &AppState) -> Storage {
        match self.0.limits() {
            Some(l) => state.files.with_default_quota(l.quota_bytes),
            None => state.files.storage.clone(),
        }
    }

    pub(super) fn require(&self, state: &AppState, perm: &str) -> Result<(), Problem> {
        if self.0.is_end_user() {
            return Ok(());
        }
        match state.policy.check(&self.0.ctx.actor, perm) {
            Decision::Allow => Ok(()),
            Decision::Deny { .. } => Err(Problem::forbidden()),
        }
    }
}

impl FromRequestParts<AppState> for StorageCaller {
    type Rejection = Problem;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Problem> {
        let ctx = |actor: Actor| Ctx {
            lang: None,
            actor,
            clock: state.clock.clone(),
            ids: state.ids.clone(),
            cause: None,
        };
        let as_member = parts
            .headers
            .get("x-karb-as")
            .is_some_and(|v| v == "member");
        let refused = if as_member {
            Problem::unauthorized()
        } else {
            match CurrentUser::from_request_parts(parts, state).await {
                Ok(CurrentUser(user)) => {
                    let holds = |right| state.policy.check(&user, right) == Decision::Allow;
                    let sees = Sees {
                        site_only: !holds("storage:members"),
                        every_chat: holds("data:read"),
                    };
                    return Ok(StorageCaller(Caller::person(ctx(user), sees)));
                }
                Err(e) => e,
            }
        };
        let resolver = state.files.subjects();
        match resolver.subject(parts).await {
            // A member also needs an app that may be served right now.
            Some(subject)
                if valid_subject(&subject)
                    && (resolver.limits().is_none()
                        || crate::app_mounts::member_storage_open(state)) =>
            {
                let ctx = ctx(karb_core::end_user::actor(&subject, Vec::new()));
                let limits = resolver.limits();
                Ok(StorageCaller(Caller::end_user(ctx, subject, limits)))
            }
            _ => Err(refused),
        }
    }
}

#[derive(Deserialize)]
struct SmallQuery {
    filename: String,
    #[serde(default = "file_kind")]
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
    caller.require(&state, "storage:write")?;
    if q.kind == Kind::Media {
        caller.unrestricted()?;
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
