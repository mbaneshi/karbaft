//! What waits for the owner here (new purchase requests, for the brief) and
//! what the shop still lacks before its pages open.

use karb_core::sdk::{
    Db, Missing, OwnerStep, Readiness, WaitingCount, WaitingCounts, anyhow, async_trait,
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

    /// A shop takes orders only with a delivery method and a way to pay (none
    /// is on until the owner turns one on); a pack's sample product is not the
    /// owner's own.
    async fn owner_steps(&self) -> anyhow::Result<Vec<OwnerStep>> {
        let mut read = self.db.read().await?;
        let (delivers, paid) = crate::facts::delivery_and_payment(read.conn()).await?;
        let own = crate::facts::has_own_product(read.conn()).await?;
        let step = |key, done: bool, href, order| {
            let said = if done {
                OwnerStep::done(key, href)
            } else {
                OwnerStep::open(key, href)
            };
            said.skippable().at(order)
        };
        // Done, or with nothing to deliver by: the delivery methods.
        let missing = if delivers && !paid {
            "/shop/settings"
        } else {
            "/shop/delivery"
        };
        Ok(vec![
            step("first_product", own, "/shop/products/new", 90),
            step("delivery", delivers && paid, missing, 110),
        ])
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
