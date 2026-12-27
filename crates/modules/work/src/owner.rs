//! What waits for the owner here: open tasks due today, and late ones.

use karb_core::sdk::{Db, OwnerWork, Waiting, anyhow, async_trait, sqlx};

pub(crate) struct Tasks {
    pub(crate) db: Db,
}

#[async_trait]
impl OwnerWork for Tasks {
    async fn waiting(&self, day: &str) -> anyhow::Result<Vec<Waiting>> {
        let mut read = self.db.read().await?;
        let (count, late): (i64, i64) = sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE json_extract(data, '$.due') = ?1),
                    COUNT(*) FILTER (WHERE json_extract(data, '$.due') < ?1)
             FROM work_work_task WHERE json_extract(data, '$.state') = 'open'",
        )
        .bind(day)
        .fetch_one(read.conn())
        .await?;
        Ok(vec![Waiting {
            count,
            late,
            oldest: None,
            noun: "کار امروز",
            short: "کار",
            late_word: "عقب‌افتاده",
            optional: true,
            href: "admin/e/work_task",
            read: "work_task:read",
        }])
    }
}
