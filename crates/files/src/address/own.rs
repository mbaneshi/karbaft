//! The files for a customer signed in to the site: their own, small and
//! private ([`crate::MemberLimits`]). What is not here they may not do, and the
//! host says so: media, an upload in parts, share links, quotas. A new address
//! for them is written here, by somebody who means it.

use super::person::{download_of, list_of, preview_of, quota_of, remove_of};
use super::{Answered, At, Files, addresses, customer_of};
use crate::MEMBER_LIMITS;
use karb_core::sdk::{Method, ModuleBuilder, Request, Takes, Who};
use std::sync::Arc;

const OWNER: Who = Who::Member("storage:own");

pub(super) fn register(m: &mut ModuleBuilder, files: &Arc<Files>) {
    addresses!(m, files:
        Get "/v1/storage/own/files" OWNER, Takes::Nothing, false => list;
        Get "/v1/storage/own/files/{id}/download" OWNER, Takes::Nothing, false => download;
        Get "/v1/storage/own/files/{id}/preview" OWNER, Takes::Nothing, true => preview;
        Delete "/v1/storage/own/files/{id}" OWNER, Takes::Nothing, false => remove;
        Get "/v1/storage/own/quota" OWNER, Takes::Nothing, false => quota;
    );
}

async fn list(files: Arc<Files>, req: Request) -> Answered {
    list_of(&files, &req, &customer_of(&req)?).await
}

async fn download(files: Arc<Files>, req: Request) -> Answered {
    download_of(&files, &req, &customer_of(&req)?).await
}

async fn preview(files: Arc<Files>, req: Request) -> Answered {
    preview_of(&files, &req, &customer_of(&req)?).await
}

async fn remove(files: Arc<Files>, req: Request) -> Answered {
    remove_of(&files, &req, &customer_of(&req)?).await
}

async fn quota(files: Arc<Files>, req: Request) -> Answered {
    let storage = files.storage.with_quota(MEMBER_LIMITS.quota_bytes);
    let largest = storage.limits().max_small_bytes;
    quota_of(&storage, &req, &customer_of(&req)?, largest).await
}
