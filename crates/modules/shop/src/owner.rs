//! What waits for the owner here (new purchase requests, for the brief) and
//! what the shop still lacks before its pages open.

use karb_core::sdk::{
    Db, Missing, Readiness, SetupStep, WaitingCount, WaitingCounts, anyhow, async_trait,
};

pub(crate) struct Shop {
    pub(crate) db: Db,
}

#[async_trait]
impl WaitingCounts for Shop {
    fn rights(&self) -> &[&'static str] {
        &["shop_request:read"]
    }

    async fn counts(&self, _day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        let mut read = self.db.read().await?;
        let (count, oldest) = crate::facts::new_requests(read.conn()).await?;
        Ok(vec![WaitingCount {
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
}

#[async_trait]
impl Readiness for Shop {
    async fn missing(&self) -> anyhow::Result<Missing> {
        let mut read = self.db.read().await?;
        Ok(crate::facts::first_missing_step(read.conn())
            .await?
            .map_or(Missing::Nothing, Missing::Step))
    }

    /// A product of the owner's own, and, after the facts, a way to deliver
    /// and a way to pay: the step leads to the one still missing.
    async fn setup_steps(&self) -> anyhow::Result<Vec<SetupStep>> {
        let mut read = self.db.read().await?;
        let has_product = crate::facts::has_own_product(read.conn()).await?;
        let (delivers, paid) = crate::facts::delivery_and_payment(read.conn()).await?;
        // Done, or with nothing to deliver by: the delivery methods.
        let delivery = if delivers && !paid {
            "/shop/settings"
        } else {
            "/shop/delivery"
        };
        Ok(vec![
            SetupStep {
                key: "first_product",
                done: has_product,
                href: "/shop/products/new",
                skippable: true,
                after_facts: false,
            },
            SetupStep {
                key: "delivery",
                done: delivers && paid,
                href: delivery,
                skippable: true,
                after_facts: true,
            },
        ])
    }

    async fn sample_rows(&self) -> anyhow::Result<Vec<(&'static str, String)>> {
        let mut read = self.db.read().await?;
        Ok(crate::facts::sample_rows(read.conn()).await?)
    }
}

/// The brief's words for these lines, by key; the brief says them in Persian
/// today, English is here for when it speaks more.
pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[
    (
        "fa",
        &[
            ("shop.owner.new_requests", "درخواست خرید تازه"),
            ("shop.owner.requests", "درخواست خرید"),
        ],
    ),
    (
        "en",
        &[
            ("shop.owner.new_requests", "new purchase requests"),
            ("shop.owner.requests", "purchase requests"),
        ],
    ),
    (
        "pt",
        &[
            ("shop.owner.new_requests", "novos pedidos de compra"),
            ("shop.owner.requests", "pedidos de compra"),
        ],
    ),
];
