//! What waits for the owner here (new purchase requests, for the brief) and
//! what the shop still lacks before its pages open.

use karb_core::sdk::{Db, OwnerWork, Waiting, anyhow, async_trait};

pub(crate) struct Shop {
    pub(crate) db: Db,
}

#[async_trait]
impl OwnerWork for Shop {
    async fn waiting(&self, _day: &str) -> anyhow::Result<Vec<Waiting>> {
        let mut read = self.db.read().await?;
        let (count, oldest) = crate::facts::new_requests(read.conn()).await?;
        Ok(vec![Waiting {
            count,
            late: 0,
            oldest,
            noun: "درخواست خرید تازه",
            short: "درخواست خرید",
            late_word: "",
            optional: false,
            href: "admin/e/shop_request?status=new",
            read: "shop_request:read",
        }])
    }

    async fn first_missing(&self) -> anyhow::Result<Option<Option<&'static str>>> {
        let mut read = self.db.read().await?;
        Ok(crate::facts::first_missing_step(read.conn())
            .await?
            .map(Some))
    }
}
