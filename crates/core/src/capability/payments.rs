//! Payments: a gateway takes the money, we verify it server-side.
//!
//! Unlike sms or ai there is no failover: a payment intent is bound to the
//! one provider that issued its track id, so `Capabilities` holds at most one
//! payment provider.

use crate::money::{Currency, Money};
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

/// A settled payment in any currency (what `verify_money` returns).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settlement {
    pub amount: Money,
    pub ref_number: String,
    pub card_mask: Option<String>,
    pub order_id: Option<String>,
}

impl From<Verified> for Settlement {
    /// A rial `Verified` is a settlement in rial.
    fn from(v: Verified) -> Settlement {
        Settlement {
            amount: Money::rial(v.amount_rial),
            ref_number: v.ref_number,
            card_mask: v.card_mask,
            order_id: v.order_id,
        }
    }
}

/// A refund the provider accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refund {
    pub refund_id: String,
    pub amount: Money,
}

/// What a provider's signed event says, once the intake has checked its
/// signature (`parse_event` is called by that intake, not by a request path).
/// For a hosted-checkout gateway this, not the payer's return, is the source
/// of truth for "paid".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaymentEvent {
    Paid {
        track_id: String,
        amount: Money,
        order_id: Option<String>,
    },
    Failed {
        track_id: String,
    },
    Refunded {
        track_id: String,
        amount: Money,
    },
    /// A valid event this platform has no use for: acknowledge it, do nothing.
    Ignored,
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
    /// The provider cannot do this: a currency it does not take, a refund,
    /// or events. Never a silent success.
    #[error("not supported by this provider: {0}")]
    Unsupported(String),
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

    // ---- version 2: money in any currency, refunds, events -----------------
    // All defaulted, so a rial gateway needs no change: it takes rial only and
    // refuses the rest with `Unsupported`. A foreign provider implements
    // `request` as `Err(Unsupported)` (it takes no bare rial amount) and
    // overrides the methods below.

    /// The currencies this provider takes.
    fn currencies(&self) -> &'static [Currency] {
        &[Currency::IRR]
    }

    /// Opens a payment of `amount`. For a hosted-checkout gateway the
    /// returned `redirect_url` is the checkout session's address, and the
    /// payer may return later or never: the `PaymentEvent` settles it.
    async fn request_money(
        &self,
        amount: &Money,
        callback_url: &url::Url,
        reference: &str,
    ) -> Result<PaymentStart, PaymentError> {
        if amount.currency == Currency::IRR && self.currencies().contains(&Currency::IRR) {
            return self
                .request(amount.minor_units, callback_url, reference)
                .await;
        }
        Err(PaymentError::Unsupported(format!(
            "currency {}",
            amount.currency
        )))
    }

    /// `verify`, with the amount in its own currency.
    async fn verify_money(&self, track_id: &str) -> Result<Settlement, PaymentError> {
        self.verify(track_id).await.map(Settlement::from)
    }

    /// Refunds `amount` of a settled payment. `idempotency_key` makes a retry
    /// safe: the same key and request return the same refund.
    async fn refund(
        &self,
        _track_id: &str,
        _amount: &Money,
        _idempotency_key: &str,
    ) -> Result<Refund, PaymentError> {
        Err(PaymentError::Unsupported("refund".into()))
    }

    /// Reads a provider event the inbound intake has already authenticated
    /// by its signature (the intake owns the signature, replay and size
    /// checks; see the foreign adapter contracts spec).
    fn parse_event(
        &self,
        _headers: &[(String, String)],
        _body: &[u8],
    ) -> Result<PaymentEvent, PaymentError> {
        Err(PaymentError::Unsupported("events".into()))
    }
}

#[derive(Debug, Clone)]
struct FakePayment {
    /// Minor units of `currency` (rial for the version 1 `request`).
    amount_rial: i64,
    currency: Currency,
    /// Minor units refunded so far.
    refunded: i64,
    /// What the payer actually paid (tests force a mismatch with it).
    paid_rial: Option<i64>,
    verified: bool,
    /// The gateway's failure status, once the payment is cancelled or undone.
    failed: Option<i64>,
    /// The order id the gateway reports back (the request's `reference`).
    order_id: String,
}

/// Test double: an in-memory gateway. `pay` marks a payment as paid;
/// nothing is paid until a test says so.
#[derive(Default)]
pub struct FakePayments {
    payments: Mutex<HashMap<String, FakePayment>>,
    /// Refunds by idempotency key: the payment, the amount asked, the answer.
    refunds: Mutex<HashMap<String, (String, Money, Refund)>>,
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
        self.fail(track_id, 3);
    }

    /// The gateway reports this failure status (e.g. 15, refunded).
    pub fn fail(&self, track_id: &str, status: i64) {
        let mut m = self.payments.lock().expect("fake payments lock");
        if let Some(p) = m.get_mut(track_id) {
            p.failed = Some(status);
        }
    }

    /// Opens a payment in any currency (the version 1 `request` is this, in rial).
    fn open(
        &self,
        amount: Money,
        callback_url: &url::Url,
        reference: &str,
    ) -> Result<PaymentStart, PaymentError> {
        self.check_up()?;
        if !amount.is_positive() {
            return Err(PaymentError::Rejected("amount must be positive".into()));
        }
        if reference.is_empty() {
            return Err(PaymentError::Rejected("reference is empty".into()));
        }
        let track_id = (1_000 + self.next.fetch_add(1, Ordering::SeqCst)).to_string();
        self.payments.lock().expect("fake payments lock").insert(
            track_id.clone(),
            FakePayment {
                amount_rial: amount.minor_units,
                currency: amount.currency,
                refunded: 0,
                paid_rial: None,
                verified: false,
                failed: None,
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
        self.open(Money::rial(amount_rial), callback_url, reference)
    }

    fn currencies(&self) -> &'static [Currency] {
        &Currency::ALL
    }

    async fn request_money(
        &self,
        amount: &Money,
        callback_url: &url::Url,
        reference: &str,
    ) -> Result<PaymentStart, PaymentError> {
        self.open(*amount, callback_url, reference)
    }

    async fn verify_money(&self, track_id: &str) -> Result<Settlement, PaymentError> {
        let v = self.verify(track_id).await?;
        let currency = self
            .payments
            .lock()
            .expect("fake payments lock")
            .get(track_id)
            .map_or(Currency::IRR, |p| p.currency);
        Ok(Settlement {
            amount: Money::new(v.amount_rial, currency),
            ref_number: v.ref_number,
            card_mask: v.card_mask,
            order_id: v.order_id,
        })
    }

    async fn refund(
        &self,
        track_id: &str,
        amount: &Money,
        idempotency_key: &str,
    ) -> Result<Refund, PaymentError> {
        self.check_up()?;
        if idempotency_key.is_empty() {
            return Err(PaymentError::Rejected("idempotency key is empty".into()));
        }
        let mut m = self.payments.lock().expect("fake payments lock");
        let mut done = self.refunds.lock().expect("fake refunds lock");
        if let Some((t, asked, r)) = done.get(idempotency_key) {
            return if t == track_id && asked == amount {
                Ok(r.clone())
            } else {
                Err(PaymentError::Rejected(
                    "idempotency key reused for a different refund".into(),
                ))
            };
        }
        let p = m.get_mut(track_id).ok_or(PaymentError::UnknownTrack)?;
        if !p.verified {
            return Err(PaymentError::NotPaid);
        }
        if amount.currency != p.currency || !amount.is_positive() {
            return Err(PaymentError::Rejected(
                "refund must be a positive amount in the payment's currency".into(),
            ));
        }
        let paid = p.paid_rial.unwrap_or(0);
        if p.refunded.saturating_add(amount.minor_units) > paid {
            return Err(PaymentError::Rejected(
                "refund exceeds the paid amount".into(),
            ));
        }
        p.refunded += amount.minor_units;
        let refund = Refund {
            refund_id: format!("rf-{}", self.next.fetch_add(1, Ordering::SeqCst)),
            amount: *amount,
        };
        done.insert(
            idempotency_key.to_owned(),
            (track_id.to_owned(), *amount, refund.clone()),
        );
        Ok(refund)
    }

    /// Body: `{"type": "paid"|"failed"|"refunded", "track_id", "amount"?,
    /// "currency"?, "order_id"?}`; any other type is `Ignored`.
    fn parse_event(
        &self,
        _headers: &[(String, String)],
        body: &[u8],
    ) -> Result<PaymentEvent, PaymentError> {
        let bad = |why: &str| PaymentError::Rejected(format!("unreadable event: {why}"));
        let v: serde_json::Value = serde_json::from_slice(body).map_err(|_| bad("not JSON"))?;
        let text = |k: &str| v.get(k).and_then(|x| x.as_str()).map(str::to_owned);
        let money = || -> Result<Money, PaymentError> {
            let minor = v
                .get("amount")
                .and_then(|x| x.as_i64())
                .ok_or_else(|| bad("amount"))?;
            let cur = text("currency")
                .ok_or_else(|| bad("currency"))?
                .parse::<Currency>()
                .map_err(|_| bad("currency"))?;
            Ok(Money::new(minor, cur))
        };
        let track = || text("track_id").ok_or_else(|| bad("track_id"));
        Ok(match text("type").as_deref() {
            Some("paid") => PaymentEvent::Paid {
                track_id: track()?,
                amount: money()?,
                order_id: text("order_id"),
            },
            Some("failed") => PaymentEvent::Failed { track_id: track()? },
            Some("refunded") => PaymentEvent::Refunded {
                track_id: track()?,
                amount: money()?,
            },
            _ => PaymentEvent::Ignored,
        })
    }

    async fn verify(&self, track_id: &str) -> Result<Verified, PaymentError> {
        self.verifies.fetch_add(1, Ordering::SeqCst);
        self.check_up()?;
        let mut m = self.payments.lock().expect("fake payments lock");
        let p = m.get_mut(track_id).ok_or(PaymentError::UnknownTrack)?;
        match p.paid_rial {
            Some(paid) if p.failed.is_none() => {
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
            (Some(status), _, _) => Inquiry::Failed(status),
            (None, None, _) => Inquiry::Pending,
            (None, Some(paid), false) => {
                Inquiry::Paid(FakePayments::verified_of(track_id, p, paid))
            }
            (None, Some(paid), true) => {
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

    /// A gateway that implements only version 1: everything else is defaulted.
    struct RialOnly;

    #[async_trait]
    impl PaymentProvider for RialOnly {
        fn id(&self) -> &'static str {
            "rial-only"
        }
        async fn request(
            &self,
            amount_rial: i64,
            _callback_url: &url::Url,
            reference: &str,
        ) -> Result<PaymentStart, PaymentError> {
            Ok(PaymentStart {
                track_id: format!("{amount_rial}:{reference}"),
                redirect_url: "https://pay.invalid/x".parse().unwrap(),
            })
        }
        async fn verify(&self, _track_id: &str) -> Result<Verified, PaymentError> {
            Err(PaymentError::NotPaid)
        }
        async fn inquire(&self, _track_id: &str) -> Result<Inquiry, PaymentError> {
            Ok(Inquiry::Pending)
        }
    }

    fn cb() -> url::Url {
        "https://site.example/pay/callback".parse().unwrap()
    }

    #[tokio::test]
    async fn a_version_1_gateway_is_rial_only_and_refuses_the_rest() {
        crate::capability::contract::payments_rial_only_suite(&RialOnly).await;
        // rial through the new method still reaches the old one, unchanged
        let s = RialOnly
            .request_money(&Money::rial(50_000), &cb(), "o1")
            .await
            .unwrap();
        assert_eq!(s.track_id, "50000:o1");
    }

    #[tokio::test]
    async fn fake_takes_dirhams_and_settles_in_dirhams() {
        let fake = FakePayments::default();
        assert_eq!(fake.currencies(), &Currency::ALL);
        let aed = Money::new(1_050, Currency::AED);
        let s = fake.request_money(&aed, &cb(), "order:aed").await.unwrap();
        // unpaid: refused, like any gateway
        assert!(matches!(
            fake.verify_money(&s.track_id).await,
            Err(PaymentError::NotPaid)
        ));
        fake.pay(&s.track_id);
        let paid = fake.verify_money(&s.track_id).await.unwrap();
        assert_eq!(paid.amount, aed);
        assert_eq!(paid.order_id.as_deref(), Some("order:aed"));
        // a rial payment settles as rial through the same method
        let r = fake.request(50_000, &cb(), "order:irr").await.unwrap();
        fake.pay(&r.track_id);
        assert_eq!(
            fake.verify_money(&r.track_id).await.unwrap().amount,
            Money::rial(50_000)
        );
        // an amount that is not positive is refused, in any currency
        assert!(matches!(
            fake.request_money(&Money::new(0, Currency::USD), &cb(), "o")
                .await,
            Err(PaymentError::Rejected(_))
        ));
    }

    #[tokio::test]
    async fn refunds_are_idempotent_bounded_and_only_for_settled_payments() {
        let fake = FakePayments::default();
        let aed = |n| Money::new(n, Currency::AED);
        let s = fake
            .request_money(&aed(1_000), &cb(), "order:r")
            .await
            .unwrap();
        // not settled yet
        assert!(matches!(
            fake.refund(&s.track_id, &aed(100), "k0").await,
            Err(PaymentError::NotPaid)
        ));
        fake.pay(&s.track_id);
        fake.verify(&s.track_id).await.unwrap();
        // the same key and request give the same refund
        let a = fake.refund(&s.track_id, &aed(400), "k1").await.unwrap();
        let again = fake.refund(&s.track_id, &aed(400), "k1").await.unwrap();
        assert_eq!(a, again);
        // the same key for a different request is refused
        assert!(matches!(
            fake.refund(&s.track_id, &aed(300), "k1").await,
            Err(PaymentError::Rejected(_))
        ));
        // partial refunds add up, never past what was paid
        fake.refund(&s.track_id, &aed(600), "k2").await.unwrap();
        assert!(matches!(
            fake.refund(&s.track_id, &aed(1), "k3").await,
            Err(PaymentError::Rejected(_))
        ));
        // wrong currency, empty key, unknown payment
        assert!(matches!(
            fake.refund(&s.track_id, &Money::new(1, Currency::USD), "k4")
                .await,
            Err(PaymentError::Rejected(_))
        ));
        assert!(matches!(
            fake.refund(&s.track_id, &aed(1), "").await,
            Err(PaymentError::Rejected(_))
        ));
        assert!(matches!(
            fake.refund("nope", &aed(1), "k5").await,
            Err(PaymentError::UnknownTrack)
        ));
    }

    #[test]
    fn fake_reads_events_and_refuses_unreadable_ones() {
        let fake = FakePayments::default();
        let ev = |b: &str| fake.parse_event(&[], b.as_bytes());
        assert_eq!(
            ev(r#"{"type":"paid","track_id":"1000","amount":1050,"currency":"AED","order_id":"o1"}"#)
                .unwrap(),
            PaymentEvent::Paid {
                track_id: "1000".into(),
                amount: Money::new(1_050, Currency::AED),
                order_id: Some("o1".into()),
            }
        );
        assert_eq!(
            ev(r#"{"type":"failed","track_id":"1000"}"#).unwrap(),
            PaymentEvent::Failed {
                track_id: "1000".into()
            }
        );
        assert_eq!(
            ev(r#"{"type":"refunded","track_id":"1000","amount":5,"currency":"usd"}"#).unwrap(),
            PaymentEvent::Refunded {
                track_id: "1000".into(),
                amount: Money::new(5, Currency::USD),
            }
        );
        assert_eq!(ev(r#"{"type":"ping"}"#).unwrap(), PaymentEvent::Ignored);
        for bad in [
            "not json",
            r#"{"type":"paid","track_id":"1"}"#,
            r#"{"type":"paid","track_id":"1","amount":1,"currency":"GBP"}"#,
            r#"{"type":"failed"}"#,
        ] {
            assert!(matches!(ev(bad), Err(PaymentError::Rejected(_))), "{bad}");
        }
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
