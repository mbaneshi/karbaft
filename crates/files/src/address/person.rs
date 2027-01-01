//! The files for a person signed in to the dashboard, who may act for any
//! subject they see (default `site`).
//!
//! | Address | |
//! |---|---|
//! | `GET /storage/files?subject=&kind=&before=&limit=` | `{items, next}`, newest first |
//! | `POST /storage/uploads` | start: quota checked, presigned part URLs back |
//! | `POST /storage/uploads/{id}/complete` | `{parts: [{part_number, etag}]}` |
//! | `DELETE /storage/uploads/{id}` | abort |
//! | `GET /storage/files/{id}/download` | `{url, expires_at}`, short-lived |
//! | `GET /storage/files/{id}/preview?w=320` | led to a short-lived preview of an image (any kind); 404 when there is none |
//! | `DELETE /storage/files/{id}` | |
//! | `GET /storage/files/{id}/shares` · `POST` `{expires_in_hours, max_downloads?}` | `POST` answers the link once |
//! | `DELETE /storage/shares/{id}` | revoke |
//! | `GET /storage/quota?subject=` · `PUT {subject_id, max_bytes}` | |
//!
//! A file of an assistant chat (`chat:<user id>`, uploaded with subject
//! `chat`) is seen by that person and by who may read every chat
//! (`data:read`).

use super::{Answered, At, Files, PICTURE_SECONDS, addresses, asked, not_of, person_of, refused};
use crate::{Caller, CompletedPart, Kind, Scope, StartUpload};
use karb_core::sdk::{Answer, Method, ModuleBuilder, Refuse, Request, Takes, Value, Who, json};
use serde::Deserialize;
use std::sync::Arc;

/// The largest body: ten thousand parts of an upload, named one by one.
const BODY: Takes = Takes::Json(2 * 1024 * 1024);
const READ: Who = Who::Person(&["storage:read"]);
const WRITE: Who = Who::Person(&["storage:write"]);
const SHARE: Who = Who::Person(&["storage:share"]);
const QUOTA: Who = Who::Person(&[crate::QUOTA_PERMISSION]);

pub(super) fn register(m: &mut ModuleBuilder, files: &Arc<Files>) {
    addresses!(m, files:
        Get "/v1/storage/files" READ, Takes::Nothing, false => list;
        Post "/v1/storage/uploads" WRITE, BODY, false => start;
        Post "/v1/storage/uploads/{id}/complete" WRITE, BODY, false => complete;
        Delete "/v1/storage/uploads/{id}" WRITE, Takes::Nothing, false => abort;
        Get "/v1/storage/files/{id}/download" READ, Takes::Nothing, false => download;
        Get "/v1/storage/files/{id}/preview" READ, Takes::Nothing, true => preview;
        Delete "/v1/storage/files/{id}" WRITE, Takes::Nothing, false => remove;
        Get "/v1/storage/files/{id}/shares" READ, Takes::Nothing, false => shares;
        Post "/v1/storage/files/{id}/shares" SHARE, BODY, false => share;
        Delete "/v1/storage/shares/{id}" SHARE, Takes::Nothing, false => unshare;
        Get "/v1/storage/quota" READ, Takes::Nothing, false => quota;
        Put "/v1/storage/quota" QUOTA, BODY, false => set_quota;
    );
}

pub(super) fn done() -> Answer {
    data(204, Value::Null)
}

pub(super) fn data(status: u16, body: Value) -> Answer {
    Answer::Data { status, body }
}

async fn list(files: Arc<Files>, req: Request) -> Answered {
    list_of(&files, &req, &person_of(&req)).await
}

/// A page of the files this caller sees.
pub(super) async fn list_of(files: &Files, req: &Request, caller: &Caller) -> Answered {
    let subject = req.query.get("subject").map(String::as_str);
    let before = req.query.get("before").cloned();
    let (kind, limit) = (asked::<Kind>(req, "kind")?, asked(req, "limit")?);
    let page = caller.list(&files.storage, subject, kind, before, limit);
    let (items, next) = page.await.map_err(refused)?;
    Ok(data(200, json!({ "items": items, "next": next })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StartBody {
    subject_id: Option<String>,
    #[serde(default)]
    kind: Kind,
    filename: String,
    content_type: String,
    size_bytes: u64,
    expires_in_hours: Option<u32>,
}

async fn start(files: Arc<Files>, req: Request) -> Answered {
    let (b, caller): (StartBody, _) = (req.body()?, person_of(&req));
    let subject_id = caller
        .subject_for(b.subject_id.as_deref())
        .map_err(not_of)?;
    let room = files.storage.ask_room(files.cap, b.size_bytes, req.now());
    room.await.map_err(|e| Refuse::Said {
        status: e.status,
        code: e.code,
        text: e.text,
    })?;
    let asked = StartUpload {
        subject_id,
        kind: b.kind,
        filename: b.filename,
        content_type: b.content_type,
        size_bytes: b.size_bytes,
        expires_in_hours: b.expires_in_hours,
    };
    let plan = files.storage.start_upload(&caller.ctx, asked).await;
    Ok(data(201, json!(plan.map_err(refused)?)))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CompleteBody {
    parts: Vec<CompletedPart>,
}

async fn complete(files: Arc<Files>, req: Request) -> Answered {
    let (b, caller): (CompleteBody, _) = (req.body()?, person_of(&req));
    let (storage, id) = (&files.storage, req.param("id"));
    let subject = caller.subject_of(storage, id).await.map_err(refused)?;
    let scope = Scope::Subject(&subject);
    let file = storage.complete_upload(&caller.ctx, id, scope, &b.parts);
    Ok(data(200, json!(file.await.map_err(refused)?)))
}

async fn abort(files: Arc<Files>, req: Request) -> Answered {
    let (caller, storage, id) = (person_of(&req), &files.storage, req.param("id"));
    let subject = caller.subject_of(storage, id).await.map_err(refused)?;
    let gone = storage.abort_upload(&caller.ctx, id, Scope::Subject(&subject));
    gone.await.map_err(refused)?;
    Ok(done())
}

async fn download(files: Arc<Files>, req: Request) -> Answered {
    download_of(&files, &req, &person_of(&req)).await
}

pub(super) async fn download_of(files: &Files, req: &Request, caller: &Caller) -> Answered {
    let (storage, id) = (&files.storage, req.param("id"));
    let subject = caller.subject_of(storage, id).await.map_err(refused)?;
    let url = storage.download(id, Scope::Subject(&subject), req.now());
    let url = url.await.map_err(refused)?;
    let body = json!({ "url": url.url, "expires_at": url.expires_at });
    Ok(data(200, body))
}

async fn preview(files: Arc<Files>, req: Request) -> Answered {
    preview_of(&files, &req, &person_of(&req)).await
}

/// An image's preview for the Files screen: an `<img>` can point here, signed
/// in by cookie. Kept by that browser alone.
pub(super) async fn preview_of(files: &Files, req: &Request, caller: &Caller) -> Answered {
    let (storage, id) = (&files.storage, req.param("id"));
    let width = asked(req, "w")?.unwrap_or(320).min(4096);
    let subject = caller.subject_of(storage, id).await.map_err(refused)?;
    let url = storage.preview_url(id, Scope::Subject(&subject), width, req.now());
    Ok(Answer::Leave {
        to: url.await.map_err(refused)?.url,
        keep: Some(PICTURE_SECONDS),
    })
}

async fn remove(files: Arc<Files>, req: Request) -> Answered {
    remove_of(&files, &req, &person_of(&req)).await
}

pub(super) async fn remove_of(files: &Files, req: &Request, caller: &Caller) -> Answered {
    let (storage, id) = (&files.storage, req.param("id"));
    let subject = caller.subject_of(storage, id).await.map_err(refused)?;
    let gone = storage.delete(&caller.ctx, id, Scope::Subject(&subject));
    gone.await.map_err(refused)?;
    Ok(done())
}

async fn shares(files: Arc<Files>, req: Request) -> Answered {
    let (caller, storage, id) = (person_of(&req), &files.storage, req.param("id"));
    let subject = caller.subject_of(storage, id).await.map_err(refused)?;
    let items = storage.shares(id, Scope::Subject(&subject)).await;
    Ok(data(200, json!({ "items": items.map_err(refused)? })))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShareBody {
    expires_in_hours: u32,
    max_downloads: Option<u32>,
}

async fn share(files: Arc<Files>, req: Request) -> Answered {
    let (b, caller): (ShareBody, _) = (req.body()?, person_of(&req));
    let (storage, id) = (&files.storage, req.param("id"));
    let subject = caller.subject_of(storage, id).await.map_err(refused)?;
    let (ctx, scope) = (&caller.ctx, Scope::Subject(&subject));
    let made = storage.create_share(ctx, id, scope, b.expires_in_hours, b.max_downloads);
    let (share, token) = made.await.map_err(refused)?;
    let url = format!("{}{token}", files.links);
    Ok(data(201, json!({ "share": share, "url": url })))
}

async fn unshare(files: Arc<Files>, req: Request) -> Answered {
    let (caller, id) = (person_of(&req), req.param("id"));
    let gone = files.storage.revoke_share(&caller.ctx, id, caller.scope());
    gone.await.map_err(refused)?;
    Ok(done())
}

async fn quota(files: Arc<Files>, req: Request) -> Answered {
    let limits = files.storage.limits();
    quota_of(
        &files.storage,
        &req,
        &person_of(&req),
        limits.max_file_bytes,
    )
    .await
}

/// The quota of the subject this caller asks of; `largest`: the largest file
/// they may send.
pub(super) async fn quota_of(
    storage: &crate::Storage,
    req: &Request,
    caller: &Caller,
    largest: u64,
) -> Answered {
    let subject = req.query.get("subject").map(String::as_str);
    let subject = caller.subject_for(subject).map_err(not_of)?;
    let quota = storage.quota(&subject, req.now()).await.map_err(refused)?;
    let body = json!({
        "subject_id": subject,
        "max_bytes": quota.max_bytes,
        "used_bytes": quota.used_bytes,
        "reserved_bytes": quota.reserved_bytes,
        "available_bytes": quota.available(),
        "max_file_bytes": largest,
        "max_small_bytes": storage.limits().max_small_bytes,
        "backend": storage.blob().id(),
    });
    Ok(data(200, body))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuotaBody {
    subject_id: String,
    max_bytes: u64,
}

async fn set_quota(files: Arc<Files>, req: Request) -> Answered {
    let (b, caller): (QuotaBody, _) = (req.body()?, person_of(&req));
    let (ctx, storage) = (&caller.ctx, &files.storage);
    let set = storage.set_quota(ctx, &b.subject_id, b.max_bytes);
    set.await.map_err(refused)?;
    Ok(done())
}
