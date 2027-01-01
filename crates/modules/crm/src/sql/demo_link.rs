//! The deal a demo link `/d/<tag>` belongs to.
//!
//! Why SQL: the unique index on the tag holds only rows where it is `!= ''`,
//! which `Find` can't say (its `ne` is `IS NOT`), so it reads every deal while
//! a visitor waits: 7.2 ms with it, 0.05 so, at 5,000 deals.
//!
//! A row that is not JSON: the database refuses to store such a deal (the
//! table's indexes read into it). Where one got in without them, every link is
//! an error, never "not found".

use karb_core::sdk::{CommandError, Read, Value, anyhow, sqlx};

/// The deal with the tag `?1`; the second condition is what lets the index
/// serve.
const DEAL: &str = "
SELECT id, data FROM crm_crm_opportunity
WHERE json_extract(data, '$.demo_tag') = ?1
  AND json_extract(data, '$.demo_tag') != ''";

/// The id and the data of the deal with this tag.
pub(crate) async fn deal_of(
    read: &mut Read,
    tag: &str,
) -> Result<Option<(String, Value)>, CommandError> {
    let found: Option<(String, String)> = sqlx::query_as(DEAL)
        .bind(tag)
        .fetch_optional(read.conn())
        .await
        .map_err(anyhow::Error::from)?;
    let Some((id, data)) = found else {
        return Ok(None);
    };
    let data = serde_json::from_str(&data).map_err(anyhow::Error::from)?;
    Ok(Some((id, data)))
}
