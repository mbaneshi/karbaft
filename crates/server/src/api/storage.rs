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
//! An end user under [`MemberLimits`] has private small files only: list,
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
    end_users::delete_if_there,
    problem::Problem,
    storage::{MemberLimits, MemberTurn, body_problem, problem},
};
use axum::{
    Json, Router,
    body::Body,
    extract::{FromRequestParts, Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use karb_core::{
    auth::{Actor, ActorKind},
    ctx::Ctx,
    end_user,
    policy::Decision,
    storage::{
        CHAT_SUBJECT, CompletedPart, FileView, Kind, SITE_SUBJECT, Scope, StartUpload, Storage,
        StorageError, valid_subject,
    },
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

/// Who is calling: a site user (any subject) or an end user (their own).
pub struct StorageCaller {
    ctx: Ctx,
    /// `Some` for an end user: every call is scoped to this subject.
    own: Option<String>,
    /// `Some` for an end user with a narrowed surface.
    limits: Option<MemberLimits>,
    /// A dashboard user without `storage:members`: the site's own files
    /// and their own chat's only, never another subject's.
    site_only: bool,
    /// A dashboard user with `data:read`, who may read every chat and so
    /// every chat's files.
    every_chat: bool,
}

impl StorageCaller {
    fn scope(&self) -> Scope<'_> {
        match &self.own {
            Some(s) => Scope::Subject(s),
            None if self.site_only => Scope::Subject(SITE_SUBJECT),
            None => Scope::All,
        }
    }

    /// Whether this caller sees the files of `subject`. A chat's files are
    /// its person's, and theirs who may read every chat.
    fn sees(&self, subject: &str) -> bool {
        if let Some(own) = &self.own {
            return own == subject;
        }
        match subject.strip_prefix(CHAT_SUBJECT) {
            Some(person) => self.every_chat || person == self.ctx.actor.sub,
            None => !self.site_only || subject == SITE_SUBJECT,
        }
    }

    /// The subject to look for file `id` under: its own when this caller
    /// sees it, else the file is not there.
    async fn subject_of(&self, state: &AppState, id: &str) -> Result<String, Problem> {
        if let Some(own) = &self.own {
            return Ok(own.clone());
        }
        let file = state
            .files
            .storage
            .get(id, Scope::All)
            .await
            .map_err(problem)?;
        if self.sees(&file.subject_id) {
            Ok(file.subject_id)
        } else {
            Err(problem(StorageError::NotFound))
        }
    }

    /// The subject a new file belongs to: an end user's own, else the
    /// requested one (default `site`). `chat` is the caller's own chat.
    fn subject_for(&self, requested: Option<&str>) -> Result<String, Problem> {
        match (&self.own, requested) {
            (Some(own), _) => Ok(own.clone()),
            (None, Some("chat")) => Ok(format!("{CHAT_SUBJECT}{}", self.ctx.actor.sub)),
            (None, Some(s)) if !self.sees(s) => Err(Problem::forbidden()),
            (None, Some(s)) if valid_subject(s) => Ok(s.to_owned()),
            (None, Some(_)) => Err(Problem::invalid_field(
                "/subject_id",
                "storage.invalid",
                "invalid subject",
            )),
            (None, None) => Ok(SITE_SUBJECT.to_owned()),
        }
    }

    /// Refuses a caller under [`MemberLimits`].
    fn unrestricted(&self) -> Result<(), Problem> {
        match self.limits {
            Some(_) => Err(Problem::forbidden()),
            None => Ok(()),
        }
    }

    /// The store, under this caller's quota.
    fn storage(&self, state: &AppState) -> Storage {
        match self.limits {
            Some(l) => state.files.with_default_quota(l.quota_bytes),
            None => state.files.storage.clone(),
        }
    }

    fn require(&self, state: &AppState, perm: &str) -> Result<(), Problem> {
        if self.own.is_some() {
            return Ok(());
        }
        match state.policy.check(&self.ctx.actor, perm) {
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
                    return Ok(StorageCaller {
                        every_chat,
                        ctx: ctx(user),
                        own: None,
                        limits: None,
                        site_only,
                    });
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
                Ok(StorageCaller {
                    ctx: ctx(Actor {
                        sub: format!("subject:{subject}"),
                        username: "end-user".into(),
                        perms: Vec::new(),
                        kind: ActorKind::Visitor,
                    }),
                    own: Some(subject),
                    limits: resolver.limits(),
                    site_only: false,
                    every_chat: false,
                })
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
    let mut kind = q.kind;
    if caller.limits.is_some() {
        if kind == Some(Kind::Media) {
            return Err(Problem::forbidden());
        }
        kind = Some(Kind::File);
    }
    let scope = match (&caller.own, &q.subject) {
        (Some(_), _) => caller.scope(),
        (None, Some(s)) if !caller.sees(s) => {
            return Err(Problem::forbidden());
        }
        (None, Some(s)) => Scope::Subject(s),
        (None, None) => caller.scope(),
    };
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    // Pages are read until enough files this caller sees are found.
    let mut items: Vec<FileView> = Vec::new();
    let mut before = q.before.clone();
    loop {
        let page = state
            .files
            .storage
            .list(scope, kind, before.as_deref(), limit + 1)
            .await
            .map_err(problem)?;
        let full = page.len() as u32 == limit + 1;
        before = page.last().map(|f| f.id.clone());
        items.extend(page.into_iter().filter(|f| caller.sees(&f.subject_id)));
        if !full || items.len() as u32 > limit {
            break;
        }
    }
    let next = (items.len() as u32 > limit).then(|| {
        items.truncate(limit as usize);
        items.last().map(|f| f.id.clone())
    });
    Ok(Json(json!({ "items": items, "next": next.flatten() })))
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
            &caller.ctx,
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
        .complete_upload(&caller.ctx, &id, Scope::Subject(&subject), &b.parts)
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
        .abort_upload(&caller.ctx, &id, Scope::Subject(&subject))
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
    let turn = match caller.limits {
        Some(_) => Some(
            state
                .files
                .try_member_turn(&subject)
                .ok_or_else(Problem::rate_limited)?,
        ),
        None => None,
    };
    let now = karb_core::clock::Clock::now(state.clock.as_ref());
    if caller.limits.is_some() && !state.files.member_may_upload(&subject, now) {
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
    if caller.limits.is_some() && bytes.is_empty() {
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
    if let Some(l) = caller.limits {
        let kept: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM storage_object WHERE subject_id = ? AND state != 'deleted'",
        )
        .bind(&subject)
        .fetch_one(&state.pool)
        .await
        .map_err(|e| Problem::internal(&e.into()))?;
        if kept as u64 >= l.max_files {
            return Err(Problem::new(
                StatusCode::CONFLICT,
                "storage.quota_exceeded",
                format!("at most {} files can be kept", l.max_files),
            ));
        }
    }
    let f = storage
        .put_small(
            &caller.ctx,
            &subject,
            q.kind,
            &q.filename,
            &content_type,
            bytes,
        )
        .await
        .map_err(problem)?;
    // A member's account may have been erased while the bytes were in
    // flight: nothing is kept for nobody.
    if caller.limits.is_some() {
        let now = karb_core::clock::Clock::now(state.clock.as_ref());
        let account = end_user::get(&state.pool, &subject, now)
            .await
            .map_err(|e| Problem::internal(&e))?;
        if account.is_none() {
            delete_if_there(&storage, &caller.ctx, &f.id, caller.scope())
                .await
                .map_err(problem)?;
            return Err(Problem::unauthorized());
        }
    }
    Ok(f)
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
        .delete(&caller.ctx, &id, Scope::Subject(&subject))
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
            &caller.ctx,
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
        .revoke_share(&caller.ctx, &id, caller.scope())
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
        "max_file_bytes": match caller.limits {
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
    if caller.own.is_some() {
        return Err(Problem::forbidden());
    }
    caller.require(&state, "storage:quota")?;
    state
        .files
        .storage
        .set_quota(&caller.ctx, &b.subject_id, b.max_bytes)
        .await
        .map_err(problem)?;
    Ok(StatusCode::NO_CONTENT)
}
