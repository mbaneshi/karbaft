//! What waits for the owner here: the unanswered requests, for the brief.

use karb_core::sdk::{Db, Find, WaitingCount, WaitingCounts, anyhow, async_trait};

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
        let mut leads = read.records();
        let new = Find::all().eq("status", "new");
        let mut count = leads.count("lead", &new).await?;
        let mut waiting = leads.find("lead", &new.limit(1)).await?;
        // A lead without a status is new too. `ne` finds it, beside any with
        // a status nobody knows here; the statuses it names keep that list short.
        let other = ["new", "contacted", "won", "lost"]
            .into_iter()
            .fold(Find::all(), |find, status| find.ne("status", status));
        let mut bare = leads.find("lead", &other).await?;
        bare.retain(|lead| lead["data"]["status"].is_null());
        count += bare.len() as i64;
        waiting.append(&mut bare);
        let created = waiting.iter().filter_map(|l| l["created_at"].as_str());
        let oldest = created.min().map(str::to_owned);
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
