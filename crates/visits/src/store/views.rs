//! `pageview_daily`: the views of a day, by path and referrer.

use crate::analytics::Key;
use crate::bazdid::write::Begins;
use sqlx::SqlitePool;
use std::collections::HashMap;

pub(crate) async fn write(
    begins: Begins,
    pool: &SqlitePool,
    batch: &HashMap<Key, u64>,
) -> anyhow::Result<()> {
    let mut tx = begins(pool).await?;
    for ((day, path, referrer), views) in batch {
        // Why direct (`pageview_daily`): adds the views to the stored count in one statement; the
        // kernel sets a column and can't add to it.
        sqlx::query(
            "INSERT INTO pageview_daily (day, path, referrer_host, views) VALUES (?, ?, ?, ?) \
             ON CONFLICT(day, path, referrer_host) DO UPDATE SET views = views + excluded.views",
        )
        .bind(day)
        .bind(path)
        .bind(referrer)
        .bind(*views as i64)
        .execute(tx.conn())
        .await?;
    }
    tx.commit().await?;
    Ok(())
}
