//! What waits for the owner here: the unanswered requests, for the brief.

use karb_core::sdk::{Db, WaitingCount, WaitingCounts, anyhow, async_trait, sqlx};

pub(crate) struct Requests {
    pub(crate) db: Db,
}

#[async_trait]
impl WaitingCounts for Requests {
    fn rights(&self) -> &[&'static str] {
        &["lead:read"]
    }

    async fn counts(&self, _day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        let mut read = self.db.read().await?;
        let (count, oldest): (i64, Option<String>) = sqlx::query_as(
            "SELECT COUNT(*), MIN(created_at) FROM leads_lead
             WHERE COALESCE(json_extract(data, '$.status'), 'new') = 'new'",
        )
        .fetch_one(read.conn())
        .await?;
        Ok(vec![WaitingCount {
            count,
            late: 0,
            oldest,
            noun: "leads.owner.unanswered",
            short: "leads.owner.unanswered",
            late_word: "",
            optional: false,
            href: "admin/e/lead?status=new",
            read: "lead:read",
        }])
    }
}

/// The brief's words for these lines, by key; the brief says them in Persian
/// today, English is here for when it speaks more.
pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[
    ("fa", &[("leads.owner.unanswered", "درخواست بی‌پاسخ")]),
    ("en", &[("leads.owner.unanswered", "unanswered requests")]),
    ("pt", &[("leads.owner.unanswered", "pedidos sem resposta")]),
];
