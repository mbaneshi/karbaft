//! Plans a site sells to its own end users (#92): the catalogue, checkout
//! through a payment intent, the entitlement a verified payment grants,
//! receipts, refunds recorded by hand, and the query other capabilities
//! call ([`entitlements_for`]).
//!
//! **Subjects.** An end user is an opaque `subject_id` (issued by end-user
//! sign-in, #91). Nothing here owns a user table or a foreign key to one.
//!
//! **One transaction.** Checkout writes the purchase, its payment intent
//! and their events together. When the gateway confirms the payment,
//! [`karb_core::payment::Payments`] marks the intent verified and calls
//! [`grant_tx`] in the same transaction: the purchase gets its receipt
//! number and the subject its entitlement, or nothing happens. Replayed
//! callbacks and double verifies grant once: the intent leaves its open
//! state at most once, and the grant is idempotent on the purchase.
//!
//! **Expiry** needs no background job: an entitlement is active while
//! `starts_at <= now < expires_at` and it is not revoked. Buying a plan the
//! subject still holds extends it: the new entitlement starts when the
//! latest one of that plan ends.
//!
//! **Refunds** move money outside the engine (the gateway's panel or a card
//! transfer); the owner records them here, which revokes the entitlement.
//!
//! **E-invoice (Moodian).** Every paid purchase logs `plan_purchase.paid`
//! with its receipt number and amount, and keeps `einvoice_ref` empty until
//! a national e-invoice adapter files it: [`einvoice_pending`] is the queue
//! that adapter will read. No adapter exists yet.
//!
//! **Money** is integer rials (K11); prices are whole toman (a multiple of
//! 10 rials) and shown as toman.
//!
//! A library beside the kernel: its SQL stands in `store/`, on three tables of
//! its own (`plan`, `plan_purchase`, `entitlement`), whose migrations stay
//! where they were.

pub mod pages;
mod store;

use karb_core::command::{CommandError, FieldErrors};
use karb_core::payment::{MAX_TOPUP_RIAL, MIN_TOPUP_RIAL};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
pub use store::{
    PlanGrants, RefundInput, RefundPurchase, SavePlan, active_plan, checkout, einvoice_pending,
    entitlements_for, grant_tx, list_plans, purchase, purchase_for_intent, purchases,
    purchases_for,
};

/// The cheapest plan: 1,000 toman.
pub const MIN_PRICE_RIAL: i64 = MIN_TOPUP_RIAL;
/// The dearest plan: one gateway payment's usual ceiling.
pub const MAX_PRICE_RIAL: i64 = MAX_TOPUP_RIAL;
/// The longest plan: about ten years.
pub const MAX_DURATION_DAYS: i64 = 3660;
/// At most this many quota keys per plan.
pub const MAX_QUOTAS: usize = 16;

/// Well-known quota keys. Any snake_case key is allowed; these are the ones
/// the engine's own capabilities read.
pub mod quota {
    /// Total bytes a subject may keep in file storage (#90).
    pub const STORAGE_BYTES: &str = "storage_bytes";
    /// The largest single file, in bytes (#90).
    pub const MAX_FILE_BYTES: &str = "max_file_bytes";
    /// Share links a subject may keep open at once (#90).
    pub const SHARE_LINKS: &str = "share_links";
}

/// A plan's limits: snake_case keys to non-negative integers (bytes,
/// counts). A key that is absent means the plan grants nothing of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Quotas(pub BTreeMap<String, i64>);

impl Quotas {
    pub fn get(&self, key: &str) -> Option<i64> {
        self.0.get(key).copied()
    }

    fn validate(&self, e: &mut FieldErrors) {
        if self.0.len() > MAX_QUOTAS {
            e.insert(
                "/quotas".into(),
                "maxProperties".into(),
                format!("at most {MAX_QUOTAS} quotas"),
            );
        }
        for (k, v) in &self.0 {
            if !key_ok(k) {
                e.insert(
                    format!("/quotas/{k}"),
                    "pattern".into(),
                    "a quota name is snake_case, at most 40 characters".into(),
                );
            } else if *v < 0 {
                e.insert(
                    format!("/quotas/{k}"),
                    "minimum".into(),
                    "a quota is 0 or more".into(),
                );
            }
        }
    }

    fn parse(s: &str) -> Quotas {
        serde_json::from_str(s).unwrap_or_default()
    }

    fn to_db(&self) -> String {
        serde_json::to_string(self).expect("quotas serialize")
    }
}

fn key_ok(k: &str) -> bool {
    let b = k.as_bytes();
    !b.is_empty()
        && b.len() <= 40
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

fn slug_ok(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 40
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Plan {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub price_rial: i64,
    pub duration_days: i64,
    pub quotas: Quotas,
    pub active: bool,
    pub position: i64,
    pub version: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// A purchase's state, derived from its payment and refund.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PurchaseStatus {
    /// Waiting for the payer or the gateway.
    Pending,
    Paid,
    /// The payment failed, was cancelled, or did not match.
    Failed,
    /// Nobody paid in time.
    Expired,
    Refunded,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Purchase {
    pub id: String,
    pub at: String,
    pub subject_id: String,
    pub plan_id: String,
    pub plan_name: String,
    pub amount_rial: i64,
    pub duration_days: i64,
    pub quotas: Quotas,
    pub status: PurchaseStatus,
    pub receipt_no: Option<i64>,
    pub paid_at: Option<String>,
    pub ref_number: Option<String>,
    pub refund_rial: Option<i64>,
    pub refunded_at: Option<String>,
    pub refund_note: Option<String>,
    pub einvoice_ref: Option<String>,
    /// The entitlement's window, once paid.
    pub starts_at: Option<String>,
    pub expires_at: Option<String>,
}

/// One active entitlement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entitlement {
    pub id: String,
    pub plan_id: String,
    pub purchase_id: String,
    pub quotas: Quotas,
    pub starts_at: String,
    pub expires_at: String,
}

/// What a subject holds right now.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Entitlements {
    pub items: Vec<Entitlement>,
}

impl Entitlements {
    /// The largest grant of `key` among the active entitlements (plans are
    /// tiers, not top-ups: two plans give the bigger limit, not the sum).
    /// `None` when no active entitlement grants it.
    pub fn quota(&self, key: &str) -> Option<i64> {
        self.items.iter().filter_map(|e| e.quotas.get(key)).max()
    }

    /// Whether any active entitlement comes from `plan_id`.
    pub fn has_plan(&self, plan_id: &str) -> bool {
        self.items.iter().any(|e| e.plan_id == plan_id)
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// What checkout gives the payer's browser.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CheckoutStart {
    pub purchase_id: String,
    pub redirect_url: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SavePlanInput {
    /// Absent to create a plan.
    #[serde(default)]
    pub id: Option<String>,
    /// The version read, when editing.
    #[serde(default)]
    pub version: Option<i64>,
    /// URL name: lowercase latin letters, digits and dashes.
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Whole rials, a multiple of 10 (whole toman).
    pub price_rial: i64,
    pub duration_days: i64,
    #[serde(default)]
    pub quotas: Quotas,
    /// False archives the plan: it is no longer sold.
    #[serde(default = "yes")]
    pub active: bool,
    #[serde(default)]
    pub position: i64,
}

fn yes() -> bool {
    true
}

impl SavePlanInput {
    fn validate(&self) -> Result<(), CommandError> {
        let mut e = FieldErrors::default();
        if !slug_ok(&self.slug) {
            e.insert(
                "/slug".into(),
                "pattern".into(),
                "lowercase latin letters, digits and dashes, at most 40".into(),
            );
        }
        let name = self.name.trim().chars().count();
        if name == 0 || name > 80 {
            e.insert(
                "/name".into(),
                "maxLength".into(),
                "1 to 80 characters".into(),
            );
        }
        if self.description.chars().count() > 500 {
            e.insert(
                "/description".into(),
                "maxLength".into(),
                "at most 500 characters".into(),
            );
        }
        if self.price_rial < MIN_PRICE_RIAL {
            e.insert(
                "/price_rial".into(),
                "minimum".into(),
                format!("at least {MIN_PRICE_RIAL} rial"),
            );
        } else if self.price_rial > MAX_PRICE_RIAL {
            e.insert(
                "/price_rial".into(),
                "maximum".into(),
                format!("at most {MAX_PRICE_RIAL} rial"),
            );
        } else if self.price_rial % 10 != 0 {
            e.insert(
                "/price_rial".into(),
                "multipleOf".into(),
                "whole toman (a multiple of 10 rial)".into(),
            );
        }
        if !(1..=MAX_DURATION_DAYS).contains(&self.duration_days) {
            e.insert(
                "/duration_days".into(),
                "maximum".into(),
                format!("1 to {MAX_DURATION_DAYS} days"),
            );
        }
        self.quotas.validate(&mut e);
        if e.messages.is_empty() {
            Ok(())
        } else {
            Err(CommandError::Invalid(e))
        }
    }
}

fn plan_payload(p: &SavePlanInput) -> serde_json::Value {
    json!({
        "slug": p.slug,
        "name": p.name.trim(),
        "price_rial": p.price_rial,
        "duration_days": p.duration_days,
        "quotas": p.quotas,
        "active": p.active,
        "position": p.position,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quota_keys_and_slugs() {
        assert!(key_ok("storage_bytes"));
        assert!(!key_ok("Storage"));
        assert!(!key_ok("1x"));
        assert!(!key_ok(""));
        assert!(slug_ok("pro-1"));
        assert!(!slug_ok("-pro"));
        assert!(!slug_ok("پرو"));
    }

    #[test]
    fn quota_takes_the_largest_grant() {
        let q = |v: i64| Quotas([(quota::STORAGE_BYTES.to_owned(), v)].into());
        let e = |id: &str, v| Entitlement {
            id: id.into(),
            plan_id: id.into(),
            purchase_id: id.into(),
            quotas: q(v),
            starts_at: String::new(),
            expires_at: String::new(),
        };
        let set = Entitlements {
            items: vec![e("a", 10), e("b", 30)],
        };
        assert_eq!(set.quota(quota::STORAGE_BYTES), Some(30));
        assert_eq!(set.quota(quota::SHARE_LINKS), None);
        assert!(set.has_plan("a"));
        assert_eq!(Entitlements::default().quota(quota::STORAGE_BYTES), None);
    }

    #[test]
    fn quotas_serialize_as_a_plain_object() {
        let q = Quotas([("storage_bytes".to_owned(), 5)].into());
        assert_eq!(serde_json::to_string(&q).unwrap(), r#"{"storage_bytes":5}"#);
    }
}
