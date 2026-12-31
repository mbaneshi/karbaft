//! The drafts that wait for a person, for the kernel's inbox.
//!
//! Why SQL: a draft without a `state` is a draft too, and "this value or none"
//! `Find` can't say; with it every draft ever written was read to pick these.
//!
//! A row that is not JSON: the database refuses to store such a draft (the
//! table's index reads into it). Where one got in without it, both are an
//! error, never a shorter list. One that is JSON but no record is left out by
//! the caller, which logs its id.

use karb_core::sdk::{Read, anyhow, sqlx};

/// The oldest ?1 drafts that wait: id, data, version, when each was written.
const OLDEST: &str = "
SELECT id, data, version, created_at FROM crm_crm_outreach_draft
WHERE COALESCE(json_extract(data, '$.state'), 'draft') = 'draft'
ORDER BY created_at, id LIMIT ?1";

const COUNT: &str = "
SELECT COUNT(*) FROM crm_crm_outreach_draft
WHERE COALESCE(json_extract(data, '$.state'), 'draft') = 'draft'";

pub(crate) async fn oldest(
    read: &mut Read,
    limit: u32,
) -> anyhow::Result<Vec<(String, String, i64, String)>> {
    let rows = sqlx::query_as(OLDEST).bind(i64::from(limit));
    Ok(rows.fetch_all(read.conn()).await?)
}

pub(crate) async fn count(read: &mut Read) -> anyhow::Result<i64> {
    Ok(sqlx::query_scalar(COUNT).fetch_one(read.conn()).await?)
}
