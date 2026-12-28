//! What waits for the owner here (new purchase requests, for the brief) and
//! what the shop still lacks before its pages open.

use karb_core::sdk::{Db, OwnerWork, Setup, Waiting, anyhow, async_trait};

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
            noun: "shop.owner.new_requests",
            short: "shop.owner.requests",
            late_word: "",
            optional: false,
            href: "admin/e/shop_request?status=new",
            read: "shop_request:read",
        }])
    }

    async fn first_missing(&self) -> anyhow::Result<Setup> {
        let mut read = self.db.read().await?;
        Ok(crate::facts::first_missing_step(read.conn())
            .await?
            .map_or(Setup::Ready, Setup::Step))
    }
}

/// The brief's words for these lines, by key; the brief says them in Persian
/// today, English is here for when it speaks more.
pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[
    (
        "shop.owner.new_requests",
        &[
            ("fa", "درخواست خرید تازه"),
            ("en", "new purchase requests"),
            ("pt", "novos pedidos de compra"),
        ],
    ),
    (
        "shop.owner.requests",
        &[
            ("fa", "درخواست خرید"),
            ("en", "purchase requests"),
            ("pt", "pedidos de compra"),
        ],
    ),
];
