//! What the licences module lacks before its pages open: licences of its own,
//! not only a demo's samples. No panel screen loads them: the operator does.

use karb_core::sdk::{Db, OwnerWork, SqliteConnection, anyhow, async_trait, sqlx};

/// A demo's made-up licences have ids starting `nemooneh-`; they do not count.
pub async fn loaded(conn: &mut SqliteConnection) -> anyhow::Result<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM licenses_license WHERE id NOT LIKE 'nemooneh-%')",
    )
    .fetch_one(conn)
    .await?)
}

pub(crate) struct Licences {
    pub(crate) db: Db,
}

#[async_trait]
impl OwnerWork for Licences {
    async fn first_missing(&self) -> anyhow::Result<Option<Option<&'static str>>> {
        let mut read = self.db.read().await?;
        Ok((!loaded(read.conn()).await?).then_some(None))
    }
}
