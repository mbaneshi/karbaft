//! Fleet: the sites we build and keep for customers (which host, which
//! domain, which brand) and the latest status each host agent reported.
//! The entity is plain business data; no personal data lives here. The
//! report table is module-owned SQL written by the control room's poller
//! through [`FleetStore`].

mod store;

pub use store::{FleetStore, HostRow, SETUP, SqliteFleetStore};

use karb_core::sdk::{Entity, Module, ModuleBuilder};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Which brand the customer bought through.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["کاربافت", "هوشکار", "ای‌آی‌اتوبیز"]))]
pub enum Brand {
    #[default]
    Karbaft,
    Houshkar,
    Aiautobiz,
}

/// A site we run for a customer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["site_id", "host_id", "business_id", "brand", "domain", "notes"],
    "x-icon" = "database",
    "x-section" = "audience",
    "x-description" = "سایت‌هایی که برای مشتری‌ها می‌سازیم و نگه می‌داریم، با سرور و دامنهٔ هر کدام."
))]
pub struct CustomerSite {
    #[schemars(
        length(min = 1, max = 100),
        extend("x-label" = "شناسهٔ سایت", "x-widget" = "text", "x-hint" = "همان شناسهٔ karb-ctl")
    )]
    pub site_id: String,
    #[schemars(length(min = 1, max = 100), extend("x-label" = "سرور", "x-widget" = "text"))]
    pub host_id: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "کسب‌وکار", "x-ref" = "crm_business"))]
    pub business_id: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "برند"))]
    pub brand: Brand,
    #[schemars(length(min = 1, max = 253), extend("x-label" = "دامنه", "x-widget" = "text"))]
    pub domain: String,
    #[serde(default)]
    #[schemars(length(max = 4000), extend("x-label" = "یادداشت", "x-widget" = "textarea"))]
    pub notes: Option<String>,
}

impl Entity for CustomerSite {
    const TYPE: &'static str = "fleet_customer_site";
    const LABEL: &'static str = "سایت مشتری";
    const LABEL_PLURAL: &'static str = "سایت‌های مشتری";
    const TITLE_FIELD: &'static str = "domain";
    const AUDIT_VALUES: &'static [&'static str] = &[
        "site_id",
        "host_id",
        "business_id",
        "brand",
        "domain",
        "notes",
    ];
}

pub struct Fleet;

impl Module for Fleet {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<CustomerSite>();
        m.setup(store::SETUP);
    }
}

#[cfg(test)]
mod tests;
