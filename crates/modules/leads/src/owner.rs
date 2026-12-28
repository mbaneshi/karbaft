//! What waits for the owner here: the unanswered requests, for the brief.

use crate::Lead;
use karb_core::sdk::{Db, Entity, Find, WaitingCount, WaitingCounts, anyhow, async_trait};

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
        // New: no status stored, or none of the three later ones.
        let new = ["contacted", "won", "lost"]
            .into_iter()
            .fold(Find::all(), |find, status| find.ne("status", status));
        let mut records = read.records();
        let count = records.count(Lead::TYPE, &new).await?;
        let first = records.find(Lead::TYPE, &new.limit(1)).await?;
        let oldest = first
            .first()
            .and_then(|r| r["created_at"].as_str())
            .map(str::to_owned);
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
