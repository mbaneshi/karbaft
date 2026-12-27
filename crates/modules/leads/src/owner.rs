//! What waits for the owner here: the unanswered requests, for the brief.

use karb_core::sdk::{Db, OwnerWork, Waiting, anyhow, async_trait, sqlx};

pub(crate) struct Requests {
    pub(crate) db: Db,
}

#[async_trait]
impl OwnerWork for Requests {
    async fn waiting(&self, _day: &str) -> anyhow::Result<Vec<Waiting>> {
        let mut read = self.db.read().await?;
        let (count, oldest): (i64, Option<String>) = sqlx::query_as(
            "SELECT COUNT(*), MIN(created_at) FROM leads_lead
             WHERE COALESCE(json_extract(data, '$.status'), 'new') = 'new'",
        )
        .fetch_one(read.conn())
        .await?;
        Ok(vec![Waiting {
            count,
            late: 0,
            oldest,
            noun: "درخواست بی‌پاسخ",
            short: "درخواست بی‌پاسخ",
            late_word: "",
            optional: false,
            href: "admin/e/lead?status=new",
            read: "lead:read",
        }])
    }
}
