//! ifthenpay (Portugal): MB WAY and Multibanco, euro only.
//!
//! What fits the payment contract is implemented on [`PaymentProvider`]: the
//! status read (`verify`, `inquire`, `verify_money`), `refund`, and
//! `parse_event` for the provider's callback. What does not fit is not faked:
//! MB WAY needs the payer's phone number and Multibanco answers with an
//! entity and a reference to show, not a redirect. Those two starts are
//! inherent methods ([`Ifthenpay::start_mbway`], [`Ifthenpay::start_multibanco`])
//! and `request_money` answers `Unsupported` until the contract can carry them.
//!
//! **Unconfirmed.** The endpoint paths and response field names below are from
//! the provider's public pages as we could read them; the provider's Postman
//! collection and a test account settle them (see the adapter facts spec). They
//! are constants in one place, and the tests pin the shapes assumed here.
//!
//! Track ids look like `mbway:<requestId>:<cents>` or `mb:<requestId>:<cents>`: the
//! status read carries no amount, so the amount we asked for travels in the id. No key ever
//! appears in an error or in `Debug`, and a response body is never copied into
//! an error.

use async_trait::async_trait;
use karb_core::capability::{
    Inquiry, PaymentError, PaymentEvent, PaymentProvider, PaymentStart, Refund, Settlement,
    Verified,
};
use karb_core::money::{Currency, Money};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

const MBWAY_START: &str = "spg/payment/mbway";
const MBWAY_STATUS: &str = "spg/payment/mbway/status";
const MULTIBANCO_INIT: &str = "multibanco/reference/init";
const REFUND_PATH: &str = "api/endpoint/payments/refund";

pub fn default_api_base() -> url::Url {
    url::Url::parse("https://api.ifthenpay.com/").expect("static url")
}

/// The refund call lives on another host.
pub fn default_refund_base() -> url::Url {
    url::Url::parse("https://ifthenpay.com/").expect("static url")
}

/// The keys a site holds. Each comes from its own key file, never from config text.
#[derive(Clone, Default)]
pub struct Keys {
    pub mbway: Option<String>,
    pub multibanco: Option<String>,
    pub backoffice: Option<String>,
    /// The shared "anti-phishing" key the provider appends to every callback.
    pub callback: Option<String>,
}

pub struct Ifthenpay {
    keys: Keys,
    api_base: url::Url,
    refund_base: url::Url,
    client: reqwest::Client,
    refunds: Mutex<HashMap<String, (String, Money)>>,
}

impl std::fmt::Debug for Ifthenpay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ifthenpay")
            .field("keys", &"[redacted]")
            .field("api_base", &self.api_base.as_str())
            .finish()
    }
}

/// What a Multibanco start gives the payer: pay at an ATM or in a banking app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultibancoReference {
    pub track_id: String,
    pub entity: String,
    pub reference: String,
    pub expiry: Option<String>,
}

impl Ifthenpay {
    pub fn new(
        keys: Keys,
        api_base: url::Url,
        refund_base: url::Url,
        timeout: Duration,
    ) -> anyhow::Result<Ifthenpay> {
        for k in [
            &keys.mbway,
            &keys.multibanco,
            &keys.backoffice,
            &keys.callback,
        ]
        .into_iter()
        .flatten()
        {
            anyhow::ensure!(!k.trim().is_empty(), "an ifthenpay key is empty");
        }
        anyhow::ensure!(
            !api_base.cannot_be_a_base() && !refund_base.cannot_be_a_base(),
            "ifthenpay base addresses must be http(s) base urls"
        );
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(Ifthenpay {
            keys,
            api_base,
            refund_base,
            client,
            refunds: Mutex::new(HashMap::new()),
        })
    }

    fn url(base: &url::Url, path: &str) -> url::Url {
        let mut u = base.clone();
        {
            let mut p = u.path_segments_mut().expect("checked in new");
            p.pop_if_empty();
            for s in path.split('/') {
                p.push(s);
            }
        }
        u
    }

    fn key<'a>(k: &'a Option<String>, what: &str) -> Result<&'a str, PaymentError> {
        k.as_deref()
            .ok_or_else(|| PaymentError::Unsupported(format!("no {what} key is configured")))
    }

    async fn send(&self, req: reqwest::RequestBuilder) -> Result<Value, PaymentError> {
        let resp = req.send().await.map_err(transport)?;
        let status = resp.status();
        if !status.is_success() {
            return Err(match status.as_u16() {
                401 | 403 => PaymentError::Auth,
                429 => PaymentError::Unavailable("ifthenpay: rate limited".into()),
                c @ 500..=599 => PaymentError::Unavailable(format!("ifthenpay: HTTP {c}")),
                c => PaymentError::Rejected(format!("ifthenpay: HTTP {c}")),
            });
        }
        resp.json().await.map_err(transport)
    }

    /// Starts an MB WAY request. `phone` is digits with the country code,
    /// for example `351912345678`; `order_id` is at most 15 characters. The
    /// payer has about four minutes to approve in the app.
    pub async fn start_mbway(
        &self,
        amount: &Money,
        order_id: &str,
        phone: &str,
    ) -> Result<String, PaymentError> {
        let key = Self::key(&self.keys.mbway, "MB WAY")?;
        euro(amount)?;
        if order_id.is_empty() || order_id.chars().count() > 15 {
            return Err(PaymentError::Rejected(
                "order id must be 1 to 15 characters".into(),
            ));
        }
        let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.len() > 13 {
            return Err(PaymentError::Rejected("phone number is not valid".into()));
        }
        if digits.len() < 10 {
            return Err(PaymentError::Rejected(
                "phone number needs its country code".into(),
            ));
        }
        let (cc, rest) = digits.split_at(digits.len() - 9);
        let body = json!({
            "mbWayKey": key,
            "orderId": order_id,
            "amount": decimal(amount.minor_units),
            "mobileNumber": format!("{cc}#{rest}"),
        });
        let v = self
            .send(
                self.client
                    .post(Self::url(&self.api_base, MBWAY_START))
                    .json(&body),
            )
            .await?;
        if !status_ok(&v) {
            return Err(PaymentError::Rejected(
                "ifthenpay refused the MB WAY request".into(),
            ));
        }
        let id = v["RequestId"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                PaymentError::Other(anyhow::anyhow!("ifthenpay: response has no request id"))
            })?;
        Ok(format!("mbway:{id}:{}", amount.minor_units))
    }

    /// Asks for a Multibanco reference. `expiry_days` of `None` means it never expires.
    pub async fn start_multibanco(
        &self,
        amount: &Money,
        order_id: &str,
        expiry_days: Option<u32>,
    ) -> Result<MultibancoReference, PaymentError> {
        let key = Self::key(&self.keys.multibanco, "Multibanco")?;
        euro(amount)?;
        if order_id.is_empty() || order_id.chars().count() > 25 {
            return Err(PaymentError::Rejected(
                "order id must be 1 to 25 characters".into(),
            ));
        }
        let mut body = json!({
            "mbKey": key,
            "orderId": order_id,
            "amount": decimal(amount.minor_units),
        });
        if let Some(d) = expiry_days {
            body["expiryDays"] = json!(d.to_string());
        }
        let v = self
            .send(
                self.client
                    .post(Self::url(&self.api_base, MULTIBANCO_INIT))
                    .json(&body),
            )
            .await?;
        if !status_ok(&v) {
            return Err(PaymentError::Rejected(
                "ifthenpay refused the Multibanco request".into(),
            ));
        }
        let text = |k: &str| v[k].as_str().filter(|s| !s.is_empty()).map(str::to_owned);
        let (Some(entity), Some(reference), Some(id)) =
            (text("Entity"), text("Reference"), text("RequestId"))
        else {
            return Err(PaymentError::Other(anyhow::anyhow!(
                "ifthenpay: Multibanco response is incomplete"
            )));
        };
        Ok(MultibancoReference {
            track_id: format!("mb:{id}:{}", amount.minor_units),
            entity,
            reference,
            expiry: text("ExpiryDate"),
        })
    }

    async fn mbway_status(&self, request_id: &str) -> Result<String, PaymentError> {
        let key = Self::key(&self.keys.mbway, "MB WAY")?;
        let v = self
            .send(
                self.client
                    .get(Self::url(&self.api_base, MBWAY_STATUS))
                    .query(&[("mbWayKey", key), ("requestId", request_id)]),
            )
            .await?;
        v["Status"].as_str().map(str::to_owned).ok_or_else(|| {
            PaymentError::Other(anyhow::anyhow!("ifthenpay: response has no status"))
        })
    }
}

fn transport(e: reqwest::Error) -> PaymentError {
    if e.is_decode() {
        return PaymentError::Other(anyhow::anyhow!("ifthenpay: unreadable response"));
    }
    let why = if e.is_timeout() {
        "timeout"
    } else if e.is_connect() {
        "connection failed"
    } else {
        "transport error"
    };
    PaymentError::Unavailable(format!("ifthenpay: {why}"))
}

fn euro(m: &Money) -> Result<(), PaymentError> {
    if m.currency != Currency::EUR {
        return Err(PaymentError::Unsupported(format!(
            "currency {}",
            m.currency
        )));
    }
    if !m.is_positive() {
        return Err(PaymentError::Rejected("amount must be positive".into()));
    }
    Ok(())
}

/// `12345` cents is `"123.45"`.
fn decimal(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

/// `"123.45"` or `"123"` is 12345 cents; anything else is not an amount.
fn cents(s: &str) -> Option<i64> {
    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
    if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) || frac.len() > 2 {
        return None;
    }
    if !frac.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let f = format!("{frac:0<2}");
    whole
        .parse::<i64>()
        .ok()?
        .checked_mul(100)?
        .checked_add(f.parse().ok()?)
}

fn code_of(v: &Value, k: &str) -> Option<i64> {
    match &v[k] {
        Value::String(s) => s.trim().parse().ok(),
        Value::Number(n) => n.as_i64(),
        _ => None,
    }
}

/// The provider answers HTTP 200 with a `Status` of `"0"` for a good start.
fn status_ok(v: &Value) -> bool {
    matches!(code_of(v, "Status"), Some(0))
}

/// Splits `mbway:123:1250` into method, request id and cents.
fn split_track(track_id: &str) -> Result<(&str, &str, i64), PaymentError> {
    let mut it = track_id.split(':');
    match (it.next(), it.next(), it.next(), it.next()) {
        (Some(m @ ("mbway" | "mb")), Some(id), Some(c), None)
            if !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') =>
        {
            match c.parse::<i64>() {
                Ok(c) if c > 0 => Ok((m, id, c)),
                _ => Err(PaymentError::UnknownTrack),
            }
        }
        _ => Err(PaymentError::UnknownTrack),
    }
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

#[async_trait]
impl PaymentProvider for Ifthenpay {
    fn id(&self) -> &'static str {
        "ifthenpay"
    }

    fn currencies(&self) -> &'static [Currency] {
        &[Currency::EUR]
    }

    async fn request(&self, _: i64, _: &url::Url, _: &str) -> Result<PaymentStart, PaymentError> {
        Err(PaymentError::Unsupported("rial".into()))
    }

    async fn request_money(
        &self,
        _: &Money,
        _: &url::Url,
        _: &str,
    ) -> Result<PaymentStart, PaymentError> {
        Err(PaymentError::Unsupported(
            "start with start_mbway or start_multibanco: they need details the contract does not carry"
                .into(),
        ))
    }

    /// Paid only for an MB WAY request whose status is `000`. A Multibanco
    /// reference has no status read: its payment arrives by callback.
    async fn verify(&self, track_id: &str) -> Result<Verified, PaymentError> {
        Err(match self.inquire(track_id).await? {
            Inquiry::Paid(v) | Inquiry::Verified(v) => return Ok(v),
            Inquiry::Pending => PaymentError::NotPaid,
            Inquiry::Failed(_) => PaymentError::NotPaid,
        })
    }

    async fn verify_money(&self, track_id: &str) -> Result<Settlement, PaymentError> {
        let v = self.verify(track_id).await?;
        Ok(Settlement {
            amount: Money::new(v.amount_rial, Currency::EUR),
            ref_number: v.ref_number,
            card_mask: None,
            order_id: v.order_id,
        })
    }

    async fn inquire(&self, track_id: &str) -> Result<Inquiry, PaymentError> {
        let (method, id, paid) = split_track(track_id)?;
        if method != "mbway" {
            return Err(PaymentError::Unsupported(
                "a Multibanco payment is known only by its callback".into(),
            ));
        }
        Ok(match self.mbway_status(id).await?.as_str() {
            "000" => Inquiry::Verified(Verified {
                amount_rial: paid,
                ref_number: id.to_owned(),
                card_mask: None,
                order_id: None,
            }),
            "020" => Inquiry::Failed(20),
            "101" => Inquiry::Failed(101),
            "122" => Inquiry::Failed(122),
            _ => Inquiry::Pending,
        })
    }

    /// The provider has no idempotency key, so repeats are remembered here for
    /// the life of the process only. The caller must also keep its own record.
    async fn refund(
        &self,
        track_id: &str,
        amount: &Money,
        idempotency_key: &str,
    ) -> Result<Refund, PaymentError> {
        let key = Self::key(&self.keys.backoffice, "backoffice")?;
        let (method, id, _) = split_track(track_id)?;
        if method != "mbway" {
            return Err(PaymentError::Unsupported(
                "refund for a Multibanco payment".into(),
            ));
        }
        euro(amount)?;
        if idempotency_key.is_empty() {
            return Err(PaymentError::Rejected("idempotency key is empty".into()));
        }
        let ask = (track_id.to_owned(), *amount);
        {
            let done = self.refunds.lock().expect("refund memory");
            if let Some(prev) = done.get(idempotency_key) {
                return if *prev == ask {
                    Ok(Refund {
                        refund_id: idempotency_key.to_owned(),
                        amount: *amount,
                    })
                } else {
                    Err(PaymentError::Rejected(
                        "idempotency key reused for a different refund".into(),
                    ))
                };
            }
        }
        let body = json!({
            "backofficekey": key,
            "requestId": id,
            "amount": decimal(amount.minor_units),
        });
        let v = self
            .send(
                self.client
                    .post(Self::url(&self.refund_base, REFUND_PATH))
                    .json(&body),
            )
            .await?;
        match code_of(&v, "Code").or_else(|| code_of(&v, "code")) {
            Some(1) => {}
            Some(-1) => {
                return Err(PaymentError::Rejected(
                    "insufficient funds for the refund".into(),
                ));
            }
            _ => {
                return Err(PaymentError::Rejected(
                    "ifthenpay refused the refund".into(),
                ));
            }
        }
        self.refunds
            .lock()
            .expect("refund memory")
            .insert(idempotency_key.to_owned(), ask);
        Ok(Refund {
            refund_id: idempotency_key.to_owned(),
            amount: *amount,
        })
    }

    /// The callback is a GET; `body` is its query string, for example
    /// `key=...&orderId=...&amount=12.50&requestId=...`. The shared key is
    /// compared in constant time; a wrong or missing key is refused, so an
    /// address guess cannot mark anything paid. The caller should still
    /// re-read an MB WAY payment with [`PaymentProvider::inquire`] first.
    fn parse_event(
        &self,
        _headers: &[(String, String)],
        body: &[u8],
    ) -> Result<PaymentEvent, PaymentError> {
        let expected = Self::key(&self.keys.callback, "callback")?;
        let q: HashMap<String, String> = url::form_urlencoded::parse(body)
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        if !q.get("key").is_some_and(|k| same(k, expected)) {
            return Err(PaymentError::Auth);
        }
        let bad = |why: &str| PaymentError::Rejected(format!("unreadable callback: {why}"));
        let id = q
            .get("requestId")
            .filter(|s| !s.is_empty())
            .ok_or_else(|| bad("requestId"))?;
        let minor = q
            .get("amount")
            .and_then(|a| cents(a))
            .ok_or_else(|| bad("amount"))?;
        let method = if q.contains_key("reference") || q.contains_key("entity") {
            "mb"
        } else {
            "mbway"
        };
        Ok(PaymentEvent::Paid {
            track_id: format!("{method}:{id}:{minor}"),
            amount: Money::new(minor, Currency::EUR),
            order_id: q.get("orderId").filter(|s| !s.is_empty()).cloned(),
        })
    }
}
