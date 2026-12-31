//! What waits for the owner here: the open tickets, for the brief.

use karb_core::sdk::{Db, Find, WaitingCount, WaitingCounts, anyhow, async_trait};

pub(crate) struct Open {
    pub(crate) db: Db,
}

#[async_trait]
impl WaitingCounts for Open {
    fn rights(&self) -> &[&'static str] {
        &["ticket:read"]
    }

    async fn counts(&self, _day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        let mut read = self.db.read().await?;
        let mut tickets = read.records();
        let open = Find::all().eq("status", "open");
        let count = tickets.count("ticket", &open).await?;
        let first = tickets.find("ticket", &open.limit(1)).await?;
        let oldest = first.first().and_then(|t| t["created_at"].as_str());
        Ok(vec![WaitingCount {
            count,
            late: 0,
            oldest: oldest.map(str::to_owned),
            noun: "tickets.owner.open",
            short: "tickets.owner.open",
            late_word: "",
            optional: false,
            href: "admin/e/ticket?status=open",
            read: "ticket:read",
        }])
    }
}

pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[
    ("fa", &[("tickets.owner.open", "تیکت باز")]),
    ("en", &[("tickets.owner.open", "open tickets")]),
    ("pt", &[("tickets.owner.open", "pedidos de apoio abertos")]),
];
