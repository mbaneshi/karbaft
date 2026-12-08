//! Payments: a gateway takes the money, we verify it server-side.
//!
//! Unlike sms or ai there is no failover: a payment intent is bound to the
//! one provider that issued its track id, so `Capabilities` holds at most one
//! payment provider.

use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// What `request` returns: the gateway's handle for the payment and the
/// page the payer is sent to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentStart {
    pub track_id: String,
    pub redirect_url: url::Url,
}

/// A payment the gateway confirms as paid and settled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    pub amount_rial: i64,
    /// The bank's reference number for the payment.
    pub ref_number: String,
    /// The payer's card number, masked by the gateway (e.g. `62741****44`).
    pub card_mask: Option<String>,
    /// The order id the gateway holds for this payment (our `reference`),
    /// when it reports one: a payment whose order differs from the intent's
    /// is never credited.
    pub order_id: Option<String>,
}

/// The gateway's view of a payment, without settling it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inquiry {
    /// Not paid yet (the payer may still be on the gateway page).
    Pending,
    /// Paid but not yet verified by us: `verify` settles it.
    Paid(Verified),
    /// Paid and verified.
    Verified(Verified),
    /// Cancelled, refused or reversed; the provider's status code.
    Failed(i64),
}

#[derive(Debug, thiserror::Error)]
pub enum PaymentError {
    /// The gateway says the payment was not made (or failed).
    #[error("payment not paid")]
    NotPaid,
    /// The gateway does not know this track id.
    #[error("unknown track id")]
    UnknownTrack,
    /// The gateway refused our merchant id (or our address).
    #[error("gateway rejected the merchant credentials")]
    Auth,
    /// The gateway refused the request itself (amount out of range, bad
    /// callback url); the text is ours, never the gateway's body.
    #[error("gateway refused the request: {0}")]
    Rejected(String),
    /// Timeout, connection failure or 5xx: worth retrying later.
    #[error("gateway unavailable: {0}")]
    Unavailable(String),
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

#[async_trait]
pub trait PaymentProvider: Send + Sync {
    /// "fake", "zibal".
    fn id(&self) -> &'static str;
    /// Opens a payment of `amount_rial`; the gateway sends the payer back to
    /// `callback_url`. `reference` is our idempotent order id.
    async fn request(
        &self,
        amount_rial: i64,
        callback_url: &url::Url,
        reference: &str,
    ) -> Result<PaymentStart, PaymentError>;
    /// Settles a paid payment. Verifying one that is already verified
    /// succeeds again with the same result (idempotent).
    async fn verify(&self, track_id: &str) -> Result<Verified, PaymentError>;
    /// The payment's state, without settling it.
    async fn inquire(&self, track_id: &str) -> Result<Inquiry, PaymentError>;
}

#[derive(Debug, Clone)]
struct FakePayment {
    amount_rial: i64,
    /// What the payer actually paid (tests force a mismatch with it).
    paid_rial: Option<i64>,
    verified: bool,
    failed: bool,
    /// The order id the gateway reports back (the request's `reference`).
    order_id: String,
}

/// Test double: an in-memory gateway. `pay` marks a payment as paid;
/// nothing is paid until a test says so.
#[derive(Default)]
pub struct FakePayments {
    payments: Mutex<HashMap<String, FakePayment>>,
    next: AtomicU64,
    /// How many times `verify` was called.
    pub verifies: AtomicUsize,
    /// When set, every call fails with `Unavailable`.
    pub down: std::sync::atomic::AtomicBool,
}

impl FakePayments {
    /// The payer pays the requested amount.
    pub fn pay(&self, track_id: &str) {
        let mut m = self.payments.lock().expect("fake payments lock");
        if let Some(p) = m.get_mut(track_id) {
            p.paid_rial = Some(p.amount_rial);
        }
    }

    /// The gateway reports `amount_rial` as paid (to test a mismatch).
    pub fn pay_amount(&self, track_id: &str, amount_rial: i64) {
        let mut m = self.payments.lock().expect("fake payments lock");
        if let Some(p) = m.get_mut(track_id) {
            p.paid_rial = Some(amount_rial);
        }
    }

    /// The gateway reports a different order id for the payment (to test
    /// an order mismatch).
    pub fn set_order(&self, track_id: &str, order_id: &str) {
        let mut m = self.payments.lock().expect("fake payments lock");
        if let Some(p) = m.get_mut(track_id) {
            p.order_id = order_id.to_owned();
        }
    }

    /// The payer cancels on the gateway page.
    pub fn cancel(&self, track_id: &str) {
        let mut m = self.payments.lock().expect("fake payments lock");
        if let Some(p) = m.get_mut(track_id) {
            p.failed = true;
        }
    }

    fn check_up(&self) -> Result<(), PaymentError> {
        if self.down.load(Ordering::SeqCst) {
            return Err(PaymentError::Unavailable("fake is down".into()));
        }
        Ok(())
    }

    fn verified_of(track_id: &str, p: &FakePayment, paid: i64) -> Verified {
        Verified {
            amount_rial: paid,
            ref_number: format!("ref-{track_id}"),
            card_mask: Some("6037****1234".into()),
            order_id: Some(p.order_id.clone()),
        }
    }
}

#[async_trait]
impl PaymentProvider for FakePayments {
    fn id(&self) -> &'static str {
        "fake"
    }

    async fn request(
        &self,
        amount_rial: i64,
        callback_url: &url::Url,
        reference: &str,
    ) -> Result<PaymentStart, PaymentError> {
        self.check_up()?;
        if amount_rial <= 0 {
            return Err(PaymentError::Rejected("amount must be positive".into()));
        }
        if reference.is_empty() {
            return Err(PaymentError::Rejected("reference is empty".into()));
        }
        let track_id = (1_000 + self.next.fetch_add(1, Ordering::SeqCst)).to_string();
        self.payments.lock().expect("fake payments lock").insert(
            track_id.clone(),
            FakePayment {
                amount_rial,
                paid_rial: None,
                verified: false,
                failed: false,
                order_id: reference.to_owned(),
            },
        );
        let mut redirect_url = url::Url::parse("https://pay.invalid/start/").expect("static");
        redirect_url.set_path(&format!("/start/{track_id}"));
        redirect_url
            .query_pairs_mut()
            .append_pair("callback", callback_url.as_str());
        Ok(PaymentStart {
            track_id,
            redirect_url,
        })
    }

    async fn verify(&self, track_id: &str) -> Result<Verified, PaymentError> {
        self.verifies.fetch_add(1, Ordering::SeqCst);
        self.check_up()?;
        let mut m = self.payments.lock().expect("fake payments lock");
        let p = m.get_mut(track_id).ok_or(PaymentError::UnknownTrack)?;
        match p.paid_rial {
            Some(paid) if !p.failed => {
                p.verified = true;
                Ok(FakePayments::verified_of(track_id, p, paid))
            }
            _ => Err(PaymentError::NotPaid),
        }
    }

    async fn inquire(&self, track_id: &str) -> Result<Inquiry, PaymentError> {
        self.check_up()?;
        let m = self.payments.lock().expect("fake payments lock");
        let p = m.get(track_id).ok_or(PaymentError::UnknownTrack)?;
        Ok(match (p.failed, p.paid_rial, p.verified) {
            (true, _, _) => Inquiry::Failed(3),
            (false, None, _) => Inquiry::Pending,
            (false, Some(paid), false) => {
                Inquiry::Paid(FakePayments::verified_of(track_id, p, paid))
            }
            (false, Some(paid), true) => {
                Inquiry::Verified(FakePayments::verified_of(track_id, p, paid))
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::{Capabilities, contract::payments_suite};
    use std::sync::Arc;

    #[tokio::test]
    async fn fake_passes_contract() {
        let fake = FakePayments::default();
        let cb: url::Url = "https://site.example/pay/callback".parse().unwrap();
        let paid = fake.request(50_000, &cb, "topup:a").await.unwrap();
        fake.pay(&paid.track_id);
        let unpaid = fake.request(50_000, &cb, "topup:b").await.unwrap();
        payments_suite(&fake, &paid.track_id, &unpaid.track_id).await;
    }

    #[tokio::test]
    async fn fake_reports_cancel_and_mismatch() {
        let fake = FakePayments::default();
        let cb: url::Url = "https://site.example/pay/callback".parse().unwrap();
        let a = fake.request(50_000, &cb, "topup:a").await.unwrap();
        fake.cancel(&a.track_id);
        assert!(matches!(
            fake.inquire(&a.track_id).await,
            Ok(Inquiry::Failed(_))
        ));
        assert!(matches!(
            fake.verify(&a.track_id).await,
            Err(PaymentError::NotPaid)
        ));
        let b = fake.request(50_000, &cb, "topup:b").await.unwrap();
        fake.pay_amount(&b.track_id, 10_000);
        assert_eq!(fake.verify(&b.track_id).await.unwrap().amount_rial, 10_000);
    }

    #[test]
    fn capabilities_hold_one_payment_provider() {
        assert!(!Capabilities::new(["payments"]).has("payments"));
        let caps = Capabilities::default().with_payments(Arc::new(FakePayments::default()));
        assert!(caps.has("payments"));
        assert_eq!(caps.payments().unwrap().id(), "fake");
        assert!(format!("{caps:?}").contains("fake"));
    }
}
