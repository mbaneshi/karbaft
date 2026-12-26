//! Stripe Checkout (hosted page), behind the payment port.
//!
//! Foreign lane only, optional per site: a site gets this provider only when its
//! configuration lists it, and whether a given business may open a Stripe account
//! is that business's own eligibility check with Stripe, made with true details
//! about who runs it. The adapter holds no card data (the payer pays on Stripe's
//! page) and never sees a live key unless the site explicitly allows live mode.
//!
//! What it does on [`PaymentProvider`]:
//! - `request_money`: creates a Checkout Session and returns its hosted page as the
//!   redirect. The track id is the session id (`cs_...`). `success_url` is the
//!   callback with `session_id={CHECKOUT_SESSION_ID}` appended.
//! - `inquire`, `verify`, `verify_money`: read the session. Only `payment_status =
//!   paid` is paid; fulfil on nothing else.
//! - `refund`: refunds the session's payment intent, with an `Idempotency-Key`.
//! - `parse_event`: checks the `Stripe-Signature` header (HMAC-SHA256 over
//!   `timestamp.body`, 300 seconds tolerance) and maps the Checkout events.
//!
//! Refund events carry the payment intent, not the session id, and `parse_event`
//! cannot call the API. So every refund we start is marked with `metadata[karb_track]`
//! (the session id), and `refund.created` / `refund.updated` read it back: a refund that
//! succeeded is `Refunded`, a pending one is `Ignored` (its next update decides), a
//! failed or cancelled one is an error, and so is a refund that did NOT start here
//! (for example one made in the dashboard): it has no marker, and a refund that is
//! silently dropped would be a money error. `charge.refunded` repeats the same fact and is `Ignored`.
//!
//! **Unconfirmed until a test account is read:** the pinned API version (the caller
//! supplies it and creates the webhook endpoint with the same one), and the
//! order of events for the asynchronous methods. The tests pin the shapes assumed here.
//!
//! No key appears in an error or in `Debug`, and a response body is never copied
//! into an error; only Stripe's short error `code` is, after cleaning.

use async_trait::async_trait;
use hmac::{Hmac, KeyInit, Mac};
use karb_core::capability::{
    Inquiry, PaymentError, PaymentEvent, PaymentProvider, PaymentStart, Refund, Settlement,
    Verified,
};
use karb_core::money::{Currency, Money};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How far a webhook timestamp may be from our clock.
pub const TOLERANCE_SECS: i64 = 300;
/// Stripe's largest amount: eight digits in the smallest unit.
const MAX_MINOR: i64 = 99_999_999;
const CURRENCIES: &[Currency] = &[Currency::EUR, Currency::AED, Currency::USD];

pub fn default_api_base() -> url::Url {
    url::Url::parse("https://api.stripe.com/").expect("static url")
}

/// What a site holds. Each secret comes from its own key file, never from config text.
#[derive(Clone)]
pub struct Config {
    /// `sk_test_...`, `rk_test_...`, or (only with `allow_live`) `sk_live_...` / `rk_live_...`.
    pub secret_key: String,
    /// The webhook endpoint's signing secret (`whsec_...`). Without it `parse_event` is `Unsupported`.
    pub webhook_secret: Option<String>,
    /// The API version to pin, for example the one the webhook endpoint was created with.
    pub api_version: String,
    /// A live key is refused unless this is true.
    pub allow_live: bool,
}

pub struct Stripe {
    key: String,
    webhook_secret: Option<String>,
    api_version: String,
    live: bool,
    api_base: url::Url,
    client: reqwest::Client,
}

impl std::fmt::Debug for Stripe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stripe")
            .field("key", &"[redacted]")
            .field("live", &self.live)
            .field("api_base", &self.api_base.as_str())
            .finish()
    }
}

impl Stripe {
    pub fn new(cfg: Config, api_base: url::Url, timeout: Duration) -> anyhow::Result<Stripe> {
        let key = cfg.secret_key;
        anyhow::ensure!(
            key.chars().all(|c| c.is_ascii_graphic()),
            "the stripe key has a space or an unprintable character"
        );
        let live = if key.starts_with("sk_test_") || key.starts_with("rk_test_") {
            false
        } else if key.starts_with("sk_live_") || key.starts_with("rk_live_") {
            anyhow::ensure!(
                cfg.allow_live,
                "a live stripe key is refused unless the site allows live mode"
            );
            true
        } else {
            anyhow::bail!(
                "the stripe key must start with sk_test_, rk_test_, sk_live_ or rk_live_"
            );
        };
        if let Some(w) = &cfg.webhook_secret {
            anyhow::ensure!(
                w.starts_with("whsec_") && w.chars().all(|c| c.is_ascii_graphic()),
                "the stripe webhook secret must start with whsec_"
            );
        }
        anyhow::ensure!(
            !cfg.api_version.is_empty() && cfg.api_version.chars().all(|c| c.is_ascii_graphic()),
            "the stripe api version is empty or not printable"
        );
        anyhow::ensure!(
            !api_base.cannot_be_a_base(),
            "the stripe base address must be an http(s) base url"
        );
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(Stripe {
            key,
            webhook_secret: cfg.webhook_secret,
            api_version: cfg.api_version,
            live,
            api_base,
            client,
        })
    }

    fn url(&self, path: &[&str]) -> url::Url {
        let mut u = self.api_base.clone();
        {
            let mut p = u.path_segments_mut().expect("checked in new");
            p.pop_if_empty();
            for s in path {
                p.push(s);
            }
        }
        u
    }

    fn call(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        req.bearer_auth(&self.key)
            .header("Stripe-Version", &self.api_version)
    }

    async fn send(&self, req: reqwest::RequestBuilder) -> Result<Value, PaymentError> {
        let resp = req.send().await.map_err(transport)?;
        let status = resp.status();
        if status.is_success() {
            return resp.json().await.map_err(transport);
        }
        let code = resp
            .json::<Value>()
            .await
            .ok()
            .and_then(|v| v["error"]["code"].as_str().map(clean_code))
            .filter(|c| !c.is_empty());
        Err(match status.as_u16() {
            401 | 403 => PaymentError::Auth,
            404 => PaymentError::UnknownTrack,
            429 => PaymentError::Unavailable("stripe: rate limited".into()),
            c @ 500..=599 => PaymentError::Unavailable(format!("stripe: HTTP {c}")),
            c => PaymentError::Rejected(match code {
                Some(code) => format!("stripe: HTTP {c}, {code}"),
                None => format!("stripe: HTTP {c}"),
            }),
        })
    }

    async fn session(&self, track_id: &str) -> Result<Session, PaymentError> {
        if !valid_session_id(track_id) {
            return Err(PaymentError::UnknownTrack);
        }
        let v = self
            .send(
                self.call(
                    self.client
                        .get(self.url(&["v1", "checkout", "sessions", track_id])),
                ),
            )
            .await?;
        Session::read(&v)
    }

    /// The same as [`PaymentProvider::parse_event`] with the clock given, for tests.
    pub fn parse_event_at(
        &self,
        headers: &[(String, String)],
        body: &[u8],
        now_secs: i64,
    ) -> Result<PaymentEvent, PaymentError> {
        let secret = self
            .webhook_secret
            .as_deref()
            .ok_or_else(|| PaymentError::Unsupported("events: no webhook secret".into()))?;
        let header = headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("stripe-signature"))
            .map(|(_, v)| v.as_str())
            .ok_or(PaymentError::Auth)?;
        check_signature(header, body, secret, now_secs)?;
        let v: Value = serde_json::from_slice(body)
            .map_err(|_| PaymentError::Rejected("stripe: the event is not json".into()))?;
        if v["livemode"].as_bool() != Some(self.live) {
            return Err(PaymentError::Rejected(
                "stripe: the event is from the other mode".into(),
            ));
        }
        let obj = &v["data"]["object"];
        let track = || {
            obj["id"]
                .as_str()
                .filter(|s| valid_session_id(s))
                .map(str::to_owned)
                .ok_or_else(|| PaymentError::Rejected("stripe: the event has no session".into()))
        };
        match v["type"].as_str().unwrap_or_default() {
            "checkout.session.completed" if obj["payment_status"] == "paid" => paid(obj, track()?),
            "checkout.session.async_payment_succeeded" => paid(obj, track()?),
            "checkout.session.async_payment_failed" | "checkout.session.expired" => {
                Ok(PaymentEvent::Failed { track_id: track()? })
            }
            "refund.created" | "refund.updated" => refund_event(obj),
            "refund.failed" => Err(PaymentError::Rejected("stripe: a refund failed".into())),
            _ => Ok(PaymentEvent::Ignored),
        }
    }
}

/// A refund we started carries the session id in `metadata.karb_track`.
fn refund_event(obj: &Value) -> Result<PaymentEvent, PaymentError> {
    match obj["status"].as_str() {
        Some("pending" | "requires_action") => return Ok(PaymentEvent::Ignored),
        Some("succeeded") => {}
        _ => {
            return Err(PaymentError::Rejected(
                "stripe: a refund failed or was cancelled".into(),
            ));
        }
    }
    let track_id = obj["metadata"]["karb_track"]
        .as_str()
        .filter(|s| valid_session_id(s))
        .map(str::to_owned)
        .ok_or_else(|| {
            PaymentError::Rejected("stripe: a refund that was not started here".into())
        })?;
    let amount = obj["amount"]
        .as_i64()
        .filter(|n| *n > 0)
        .zip(obj["currency"].as_str().and_then(|c| c.parse().ok()))
        .map(|(n, c)| Money::new(n, c))
        .ok_or_else(|| PaymentError::Other(anyhow::anyhow!("stripe: refund has no amount")))?;
    Ok(PaymentEvent::Refunded { track_id, amount })
}

fn paid(obj: &Value, track_id: String) -> Result<PaymentEvent, PaymentError> {
    let amount = money(obj)?;
    Ok(PaymentEvent::Paid {
        track_id,
        amount,
        order_id: obj["client_reference_id"].as_str().map(str::to_owned),
    })
}

fn money(v: &Value) -> Result<Money, PaymentError> {
    let minor = v["amount_total"]
        .as_i64()
        .filter(|n| *n > 0)
        .ok_or_else(|| PaymentError::Other(anyhow::anyhow!("stripe: no amount in the session")))?;
    let cur: Currency = v["currency"]
        .as_str()
        .and_then(|c| c.parse().ok())
        .ok_or_else(|| PaymentError::Other(anyhow::anyhow!("stripe: unknown currency")))?;
    Ok(Money::new(minor, cur))
}

struct Session {
    state: State,
    amount: Option<Money>,
    payment_intent: Option<String>,
    reference: Option<String>,
    id: String,
}

enum State {
    Paid,
    Pending,
    Failed(i64),
}

impl Session {
    fn read(v: &Value) -> Result<Session, PaymentError> {
        let state = match (v["status"].as_str(), v["payment_status"].as_str()) {
            (_, Some("paid")) => State::Paid,
            (Some("expired"), _) => State::Failed(1),
            (_, Some("no_payment_required")) => State::Failed(3),
            (Some("open" | "complete"), _) => State::Pending,
            _ => {
                return Err(PaymentError::Other(anyhow::anyhow!(
                    "stripe: the session has an unknown state"
                )));
            }
        };
        Ok(Session {
            state,
            amount: money(v).ok(),
            payment_intent: v["payment_intent"].as_str().map(str::to_owned),
            reference: v["client_reference_id"].as_str().map(str::to_owned),
            id: v["id"].as_str().unwrap_or_default().to_owned(),
        })
    }

    fn verified(&self) -> Result<(Money, Verified), PaymentError> {
        let amount = self.amount.ok_or_else(|| {
            PaymentError::Other(anyhow::anyhow!("stripe: a paid session has no amount"))
        })?;
        Ok((
            amount,
            Verified {
                // Minor units of the session's own currency (cents), not rial.
                amount_rial: amount.minor_units,
                ref_number: self
                    .payment_intent
                    .clone()
                    .unwrap_or_else(|| self.id.clone()),
                card_mask: None,
                order_id: self.reference.clone(),
            },
        ))
    }
}

#[async_trait]
impl PaymentProvider for Stripe {
    fn id(&self) -> &'static str {
        "stripe"
    }

    async fn request(
        &self,
        _amount_rial: i64,
        _callback_url: &url::Url,
        _reference: &str,
    ) -> Result<PaymentStart, PaymentError> {
        Err(PaymentError::Unsupported("rial".into()))
    }

    fn currencies(&self) -> &'static [Currency] {
        CURRENCIES
    }

    async fn request_money(
        &self,
        amount: &Money,
        callback_url: &url::Url,
        reference: &str,
    ) -> Result<PaymentStart, PaymentError> {
        if !CURRENCIES.contains(&amount.currency) {
            return Err(PaymentError::Unsupported(format!(
                "currency {}",
                amount.currency
            )));
        }
        if amount.minor_units <= 0 || amount.minor_units > MAX_MINOR {
            return Err(PaymentError::Rejected(
                "amount must be between 1 and 99999999 in the smallest unit".into(),
            ));
        }
        if reference.is_empty()
            || reference.chars().count() > 200
            || reference.chars().any(char::is_control)
        {
            return Err(PaymentError::Rejected(
                "reference must be 1 to 200 printable characters".into(),
            ));
        }
        if !matches!(callback_url.scheme(), "http" | "https") {
            return Err(PaymentError::Rejected("callback must be http(s)".into()));
        }
        let mut cancel = callback_url.clone();
        cancel.query_pairs_mut().append_pair("cancelled", "1");
        // Stripe fills the literal placeholder; it must not be percent-encoded.
        let success = format!(
            "{}{}session_id={{CHECKOUT_SESSION_ID}}",
            callback_url,
            if callback_url.query().is_some() {
                '&'
            } else {
                '?'
            }
        );
        let currency = amount.currency.code().to_ascii_lowercase();
        let form: Vec<(&str, String)> = vec![
            ("mode", "payment".into()),
            ("success_url", success),
            ("cancel_url", cancel.to_string()),
            ("client_reference_id", reference.to_owned()),
            ("line_items[0][quantity]", "1".into()),
            ("line_items[0][price_data][currency]", currency.clone()),
            (
                "line_items[0][price_data][unit_amount]",
                amount.minor_units.to_string(),
            ),
            (
                "line_items[0][price_data][product_data][name]",
                format!("Order {reference}"),
            ),
            (
                "payment_intent_data[metadata][karb_reference]",
                reference.to_owned(),
            ),
        ];
        // The same request always carries the same key, so a retry cannot make a second session.
        let idem = idempotency(&[
            reference,
            &amount.minor_units.to_string(),
            &currency,
            callback_url.as_str(),
        ]);
        let v = self
            .send(
                self.call(self.client.post(self.url(&["v1", "checkout", "sessions"])))
                    .header("Idempotency-Key", idem)
                    .form(&form),
            )
            .await?;
        let id = v["id"]
            .as_str()
            .filter(|s| valid_session_id(s))
            .ok_or_else(|| {
                PaymentError::Other(anyhow::anyhow!("stripe: response has no session id"))
            })?;
        let page: url::Url = v["url"]
            .as_str()
            .and_then(|u| u.parse().ok())
            .filter(|u: &url::Url| matches!(u.scheme(), "http" | "https"))
            .ok_or_else(|| {
                PaymentError::Other(anyhow::anyhow!("stripe: response has no page url"))
            })?;
        Ok(PaymentStart {
            track_id: id.to_owned(),
            redirect_url: page,
        })
    }

    async fn verify(&self, track_id: &str) -> Result<Verified, PaymentError> {
        let s = self.session(track_id).await?;
        match s.state {
            State::Paid => Ok(s.verified()?.1),
            _ => Err(PaymentError::NotPaid),
        }
    }

    async fn verify_money(&self, track_id: &str) -> Result<Settlement, PaymentError> {
        let s = self.session(track_id).await?;
        match s.state {
            State::Paid => {
                let (amount, v) = s.verified()?;
                Ok(Settlement {
                    amount,
                    ref_number: v.ref_number,
                    card_mask: None,
                    order_id: v.order_id,
                })
            }
            _ => Err(PaymentError::NotPaid),
        }
    }

    async fn inquire(&self, track_id: &str) -> Result<Inquiry, PaymentError> {
        let s = self.session(track_id).await?;
        Ok(match s.state {
            State::Paid => Inquiry::Verified(s.verified()?.1),
            State::Pending => Inquiry::Pending,
            State::Failed(c) => Inquiry::Failed(c),
        })
    }

    async fn refund(
        &self,
        track_id: &str,
        amount: &Money,
        idempotency_key: &str,
    ) -> Result<Refund, PaymentError> {
        if idempotency_key.is_empty() {
            return Err(PaymentError::Rejected("idempotency key is empty".into()));
        }
        let s = self.session(track_id).await?;
        if !matches!(s.state, State::Paid) {
            return Err(PaymentError::NotPaid);
        }
        let (paid, _) = s.verified()?;
        if amount.currency != paid.currency {
            return Err(PaymentError::Rejected(
                "refund currency differs from the payment".into(),
            ));
        }
        if amount.minor_units <= 0 || amount.minor_units > paid.minor_units {
            return Err(PaymentError::Rejected("refund amount is not valid".into()));
        }
        let pi = s.payment_intent.ok_or_else(|| {
            PaymentError::Other(anyhow::anyhow!("stripe: the session has no payment"))
        })?;
        let form = [
            ("payment_intent", pi),
            ("amount", amount.minor_units.to_string()),
            ("metadata[karb_track]", track_id.to_owned()),
        ];
        let v = self
            .send(
                self.call(self.client.post(self.url(&["v1", "refunds"])))
                    .header("Idempotency-Key", idempotency(&["refund", idempotency_key]))
                    .form(&form),
            )
            .await?;
        if matches!(v["status"].as_str(), Some("failed" | "canceled")) {
            return Err(PaymentError::Rejected(
                "stripe: the refund did not go through".into(),
            ));
        }
        let id = v["id"]
            .as_str()
            .filter(|s| s.starts_with("re_") && s.len() <= 255)
            .ok_or_else(|| {
                PaymentError::Other(anyhow::anyhow!("stripe: response has no refund id"))
            })?;
        Ok(Refund {
            refund_id: id.to_owned(),
            amount: *amount,
        })
    }

    fn parse_event(
        &self,
        headers: &[(String, String)],
        body: &[u8],
    ) -> Result<PaymentEvent, PaymentError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        self.parse_event_at(headers, body, now)
    }
}

/// `t=<ts>,v1=<hex>[,v1=<hex>...]`: HMAC-SHA256 over `ts.body`, any `v1` may match,
/// the timestamp must be within [`TOLERANCE_SECS`]. Unknown entries are ignored.
fn check_signature(header: &str, body: &[u8], secret: &str, now: i64) -> Result<(), PaymentError> {
    let mut ts: Option<&str> = None;
    let mut sigs: Vec<Vec<u8>> = Vec::new();
    for part in header.split(',') {
        match part.trim().split_once('=') {
            Some(("t", v)) => ts = Some(v),
            Some(("v1", v)) => {
                if let Some(b) = unhex(v) {
                    sigs.push(b);
                }
            }
            _ => {}
        }
    }
    let ts = ts.ok_or(PaymentError::Auth)?;
    let t: i64 = ts.parse().map_err(|_| PaymentError::Auth)?;
    let Ok(mut mac) = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()) else {
        return Err(PaymentError::Auth);
    };
    mac.update(ts.as_bytes());
    mac.update(b".");
    mac.update(body);
    let want = mac.finalize().into_bytes();
    // Every candidate is compared, so the time taken does not say which one matched.
    let mut ok = false;
    for s in &sigs {
        ok |= constant_time_eq(&want, s);
    }
    if !ok || (now - t).abs() > TOLERANCE_SECS {
        return Err(PaymentError::Auth);
    }
    Ok(())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() != 64 || !s.is_ascii() {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

fn idempotency(parts: &[&str]) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p.len().to_string().as_bytes());
        h.update(b":");
        h.update(p.as_bytes());
    }
    let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    format!("karb-{hex}")
}

fn valid_session_id(s: &str) -> bool {
    s.starts_with("cs_")
        && s.len() <= 255
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn clean_code(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(64)
        .collect()
}

fn transport(e: reqwest::Error) -> PaymentError {
    let e = e.without_url();
    if e.is_timeout() || e.is_connect() {
        PaymentError::Unavailable("stripe: could not be reached".into())
    } else {
        PaymentError::Other(anyhow::anyhow!("stripe: transport error: {e}"))
    }
}
