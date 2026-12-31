//! File storage over HTTP (#90), under `/v1/storage`.
//!
//! | Route | |
//! |---|---|
//! | `GET /storage/files?subject=&kind=&before=&limit=` | `{items, next}`, newest first |
//! | `POST /storage/uploads` | start: quota checked, presigned part URLs back |
//! | `POST /storage/uploads/{id}/complete` | `{parts: [{part_number, etag}]}` |
//! | `DELETE /storage/uploads/{id}` | abort |
//! | `POST /storage/small?filename=&kind=&subject=` | raw body: the server-side path |
//! | `GET /storage/files/{id}/download` | `{url}`, short-lived |
//! | `GET /storage/files/{id}/preview?w=320` | `302` to a short-lived preview of an image (any kind); `404` when there is none |
//! | `DELETE /storage/files/{id}` | |
//! | `GET /storage/files/{id}/shares` · `POST` `{expires_in_hours, max_downloads?}` | `POST` answers the link once |
//! | `DELETE /storage/shares/{id}` | revoke |
//! | `GET /storage/quota?subject=` · `PUT {subject_id, max_bytes}` | |
//!
//! A file of an assistant chat (`chat:<user id>`, uploaded with subject
//! `chat`) is seen by that person and by who may read every chat
//! (`data:read`).
//!
//! **Who:** a signed-in site user needs `storage:read` / `storage:write`
//! (`storage:quota` to set quotas) and may act for any subject (default
//! `site`). An end user, resolved by [`crate::storage::SubjectResolver`],
//! acts only for their own subject and may not set quotas. With
//! `X-Karb-As: member` the dashboard session is not looked at: the caller is
//! the end user or nobody.
//!
//! An end user under `MemberLimits` has private small files only: list,
//! `small`, download, preview, delete and their own quota. `kind=media`,
//! multipart uploads, shares and setting quotas are refused; an empty file,
//! a file over their count and an upload over their hourly cap too. They
//! upload one file at a time (a second gets 429; a body that stalls 20 s or
//! takes over 2 minutes ends with 408 and frees the turn), and their storage is shut
//! while no configured app may be served. A new route
//! here must say which side it is on ([`StorageCaller::unrestricted`]).

use crate::{
    api::auth::CurrentUser,
    app::AppState,
    problem::Problem,
    storage::{MemberTurn, body_problem, problem},
};
use axum::{
    Json, Router,
    body::Body,
    extract::{FromRequestParts, Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use karb_core::{auth::Actor, ctx::Ctx, policy::Decision};
use karb_files::{
    Caller, CompletedPart, FileView, KeepError, Kind, Scope, StartUpload, Storage, StorageError,
    SubjectRefused, valid_subject,
};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/storage/files", get(list))
        .route("/storage/uploads", post(start))
        .route("/storage/uploads/{id}/complete", post(complete))
        .route("/storage/uploads/{id}", delete(abort))
        .route(
            "/storage/small",
            post(small).layer(axum::extract::DefaultBodyLimit::disable()),
        )
        .route("/storage/files/{id}/download", get(download))
        .route("/storage/files/{id}/preview", get(preview))
        .route("/storage/files/{id}", delete(remove))
        .route("/storage/files/{id}/shares", get(shares).post(share))
        .route("/storage/shares/{id}", delete(unshare))
        .route("/storage/quota", get(quota).put(set_quota))
}

/// Who is calling, as [`Caller`] knows them, and what the server asks of them.
pub struct StorageCaller(Caller);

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

    async fn subject_of(&self, state: &AppState, id: &str) -> Result<String, Problem> {
        let storage = &state.files.storage;
        self.0.subject_of(storage, id).await.map_err(problem)
    }

    /// Refuses a caller under [`karb_files::MemberLimits`].
    fn unrestricted(&self) -> Result<(), Problem> {
        match self.0.limits() {
            Some(_) => Err(Problem::forbidden()),
            None => Ok(()),
        }
    }

    /// The store, under this caller's quota.
    fn storage(&self, state: &AppState) -> Storage {
        match self.0.limits() {
            Some(l) => state.files.with_default_quota(l.quota_bytes),
            None => state.files.storage.clone(),
        }
    }

    fn require(&self, state: &AppState, perm: &str) -> Result<(), Problem> {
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
                    let site_only = !matches!(
                        state.policy.check(&user, "storage:members"),
                        Decision::Allow
                    );
                    let every_chat =
                        matches!(state.policy.check(&user, "data:read"), Decision::Allow);
                    return Ok(StorageCaller(Caller::person(
                        ctx(user),
                        site_only,
                        every_chat,
                    )));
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
struct ListQuery {
    subject: Option<String>,
    kind: Option<Kind>,
    before: Option<String>,
    limit: Option<u32>,
}

async fn list(
    State(state): State<AppState>,
    caller: StorageCaller,
    Query(q): Query<ListQuery>,
) -> Result<Json<Value>, Problem> {
    caller.require(&state, "storage:read")?;
    let storage = &state.files.storage;
    let (items, next) = caller
        .0
        .list(storage, q.subject.as_deref(), q.kind, q.before, q.limit)
        .await
        .map_err(problem)?;
    Ok(Json(json!({ "items": items, "next": next })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StartBody {
    subject_id: Option<String>,
    #[serde(default = "file_kind")]
    kind: Kind,
    filename: String,
    content_type: String,
    size_bytes: u64,
    expires_in_hours: Option<u32>,
}

fn file_kind() -> Kind {
    Kind::File
}

async fn start(
    State(state): State<AppState>,
    caller: StorageCaller,
    Json(b): Json<StartBody>,
) -> Result<(StatusCode, Json<Value>), Problem> {
    caller.require(&state, "storage:write")?;
    caller.unrestricted()?;
    let subject_id = caller.subject_for(b.subject_id.as_deref())?;
    let now = karb_core::clock::Clock::now(state.clock.as_ref());
    state
        .files
        .check_site_cap(state.config.storage.site_cap_bytes, b.size_bytes, now)
        .await?;
    let plan = state
        .files
        .storage
        .start_upload(
            &caller.0.ctx,
            StartUpload {
                subject_id,
                kind: b.kind,
                filename: b.filename,
                content_type: b.content_type,
                size_bytes: b.size_bytes,
                expires_in_hours: b.expires_in_hours,
            },
        )
        .await
        .map_err(problem)?;
    Ok((StatusCode::CREATED, Json(json!(plan))))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CompleteBody {
    parts: Vec<CompletedPart>,
}

async fn complete(
    State(state): State<AppState>,
    caller: StorageCaller,
    Path(id): Path<String>,
    Json(b): Json<CompleteBody>,
) -> Result<Json<Value>, Problem> {
    caller.require(&state, "storage:write")?;
    caller.unrestricted()?;
    let subject = caller.subject_of(&state, &id).await?;
    let f = state
        .files
        .storage
        .complete_upload(&caller.0.ctx, &id, Scope::Subject(&subject), &b.parts)
        .await
        .map_err(problem)?;
    Ok(Json(json!(f)))
}

async fn abort(
    State(state): State<AppState>,
    caller: StorageCaller,
    Path(id): Path<String>,
) -> Result<StatusCode, Problem> {
    caller.require(&state, "storage:write")?;
    caller.unrestricted()?;
    let subject = caller.subject_of(&state, &id).await?;
    state
        .files
        .storage
        .abort_upload(&caller.0.ctx, &id, Scope::Subject(&subject))
        .await
        .map_err(problem)?;
    Ok(StatusCode::NO_CONTENT)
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

async fn download(
    State(state): State<AppState>,
    caller: StorageCaller,
    Path(id): Path<String>,
) -> Result<Json<Value>, Problem> {
    caller.require(&state, "storage:read")?;
    let subject = caller.subject_of(&state, &id).await?;
    let r = state
        .files
        .storage
        .download(
            &id,
            Scope::Subject(&subject),
            karb_core::clock::Clock::now(state.clock.as_ref()),
        )
        .await
        .map_err(problem)?;
    Ok(Json(json!({ "url": r.url, "expires_at": r.expires_at })))
}

#[derive(Deserialize)]
struct PreviewQuery {
    w: Option<u32>,
}

/// An image's preview for the Files screen: a redirect, so an `<img>` can
/// point here (signed in by cookie). Private: never cached by a proxy.
async fn preview(
    State(state): State<AppState>,
    caller: StorageCaller,
    Path(id): Path<String>,
    Query(q): Query<PreviewQuery>,
) -> Result<Response, Problem> {
    caller.require(&state, "storage:read")?;
    let subject = caller.subject_of(&state, &id).await?;
    let r = state
        .files
        .storage
        .preview_url(
            &id,
            Scope::Subject(&subject),
            q.w.unwrap_or(320).min(4096),
            karb_core::clock::Clock::now(state.clock.as_ref()),
        )
        .await
        .map_err(problem)?;
    let mut res = StatusCode::FOUND.into_response();
    let h = res.headers_mut();
    h.insert(
        header::LOCATION,
        HeaderValue::from_str(&r.url).map_err(|e| Problem::internal(&e.into()))?,
    );
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=300"),
    );
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    Ok(res)
}

async fn remove(
    State(state): State<AppState>,
    caller: StorageCaller,
    Path(id): Path<String>,
) -> Result<StatusCode, Problem> {
    caller.require(&state, "storage:write")?;
    let subject = caller.subject_of(&state, &id).await?;
    state
        .files
        .storage
        .delete(&caller.0.ctx, &id, Scope::Subject(&subject))
        .await
        .map_err(problem)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn shares(
    State(state): State<AppState>,
    caller: StorageCaller,
    Path(id): Path<String>,
) -> Result<Json<Value>, Problem> {
    caller.require(&state, "storage:read")?;
    caller.unrestricted()?;
    let subject = caller.subject_of(&state, &id).await?;
    let items = state
        .files
        .storage
        .shares(&id, Scope::Subject(&subject))
        .await
        .map_err(problem)?;
    Ok(Json(json!({ "items": items })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShareBody {
    expires_in_hours: u32,
    max_downloads: Option<u32>,
}

async fn share(
    State(state): State<AppState>,
    caller: StorageCaller,
    Path(id): Path<String>,
    Json(b): Json<ShareBody>,
) -> Result<(StatusCode, Json<Value>), Problem> {
    caller.require(&state, "storage:share")?;
    caller.unrestricted()?;
    let subject = caller.subject_of(&state, &id).await?;
    let (share, token) = state
        .files
        .storage
        .create_share(
            &caller.0.ctx,
            &id,
            Scope::Subject(&subject),
            b.expires_in_hours,
            b.max_downloads,
        )
        .await
        .map_err(problem)?;
    let url = state
        .config
        .base_url
        .join(&format!("s/{token}"))
        .map_err(|e| Problem::internal(&e.into()))?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "share": share, "url": url.as_str() })),
    ))
}

async fn unshare(
    State(state): State<AppState>,
    caller: StorageCaller,
    Path(id): Path<String>,
) -> Result<StatusCode, Problem> {
    caller.require(&state, "storage:share")?;
    caller.unrestricted()?;
    state
        .files
        .storage
        .revoke_share(&caller.0.ctx, &id, caller.0.scope())
        .await
        .map_err(problem)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct QuotaQuery {
    subject: Option<String>,
}

async fn quota(
    State(state): State<AppState>,
    caller: StorageCaller,
    Query(q): Query<QuotaQuery>,
) -> Result<Json<Value>, Problem> {
    caller.require(&state, "storage:read")?;
    let subject = caller.subject_for(q.subject.as_deref())?;
    let now = karb_core::clock::Clock::now(state.clock.as_ref());
    let quota = caller
        .storage(&state)
        .quota(&subject, now)
        .await
        .map_err(problem)?;
    let limits = state.files.storage.limits();
    Ok(Json(json!({
        "subject_id": subject,
        "max_bytes": quota.max_bytes,
        "used_bytes": quota.used_bytes,
        "reserved_bytes": quota.reserved_bytes,
        "available_bytes": quota.available(),
        // A member has the small path only.
        "max_file_bytes": match caller.0.limits() {
            Some(_) => limits.max_small_bytes,
            None => limits.max_file_bytes,
        },
        "max_small_bytes": limits.max_small_bytes,
        "backend": state.files.storage.blob().id(),
    })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuotaBody {
    subject_id: String,
    max_bytes: u64,
}

async fn set_quota(
    State(state): State<AppState>,
    caller: StorageCaller,
    Json(b): Json<QuotaBody>,
) -> Result<StatusCode, Problem> {
    // No end user sets quotas, restricted or not.
    if caller.0.is_end_user() {
        return Err(Problem::forbidden());
    }
    caller.require(&state, "storage:quota")?;
    state
        .files
        .storage
        .set_quota(&caller.0.ctx, &b.subject_id, b.max_bytes)
        .await
        .map_err(problem)?;
    Ok(StatusCode::NO_CONTENT)
}
