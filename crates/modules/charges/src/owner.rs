//! What the owner is told in the morning: tenants whose name and phone should
//! be gone and are not. A count and a link, never a name.

use karb_core::sdk::{Db, WaitingCount, WaitingCounts, anyhow, async_trait};

pub(crate) struct LeftBehind {
    pub(crate) db: Db,
}

#[async_trait]
impl WaitingCounts for LeftBehind {
    fn rights(&self) -> &[&'static str] {
        &["charges_tenant:read"]
    }

    async fn counts(&self, day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        let mut read = self.db.read().await?;
        let table = crate::records::left_table();
        let row = read.row(&table, crate::records::TENANTS).await?;
        let count = row.and_then(|r| r["count"].as_i64()).unwrap_or_default();
        let line = WaitingCount::left_behind(
            day,
            count,
            "charges.owner.left_behind",
            "admin/e/charges_tenant",
            "charges_tenant:read",
        );
        Ok(vec![line])
    }
}

pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[
    (
        "fa",
        &[(
            "charges.owner.left_behind",
            "مستأجر قدیمی پاک نشد؛ پرونده را درست یا حذف کنید",
        )],
    ),
    (
        "en",
        &[(
            "charges.owner.left_behind",
            "old tenants not erased; mend or delete their records",
        )],
    ),
    (
        "pt",
        &[(
            "charges.owner.left_behind",
            "inquilinos antigos por apagar; corrija ou elimine os registos",
        )],
    ),
];
