//! ZarinPal payment gateway, API v4: `POST /pg/v4/payment/request.json`, the
//! payer's page `GET /pg/StartPay/{authority}`, `verify.json`, `inquiry.json`
//! and `unVerified.json`.
//!
//! Amounts: the engine speaks rial. Every request names `"currency": "IRR"`
//! explicitly (the docs do not state the default unit), and `verify` takes the
//! amount in rial, so no conversion is done anywhere; a test pins this.
//!
//! The amount problem: ZarinPal's verify needs the amount, `verify(track_id)`
//! has none. The adapter keeps `authority -> (amount, reference)` from
//! `request`; after a restart it asks `unVerified.json` (the merchant's list
//! of paid-but-unverified authorities, with amounts). The amount sent to
//! verify is always OUR amount, so a gateway that holds another amount
//! answers an error and nothing is granted. The track id is the authority.
//!
//! The merchant id stays out of every error and `Debug` output, and gateway
//! bodies are never copied into errors.

use async_trait::async_trait;
use karb_core::capability::{Inquiry, PaymentError, PaymentProvider, PaymentStart, Verified};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

pub fn default_api_base() -> url::Url {
    url::Url::parse("https://payment.zarinpal.com/").expect("static url")
}

/// ZarinPal's sandbox host (no money moves; any 36-character merchant id).
pub fn sandbox_api_base() -> url::Url {
    url::Url::parse("https://sandbox.zarinpal.com/").expect("static url")
}

const CACHE_CAP: usize = 5_000;

#[derive(Clone)]
struct Known {
    amount_rial: i64,
    reference: String,
    seq: u64,
}

#[derive(Default)]
struct Cache {
    map: HashMap<String, Known>,
    seq: u64,
}

pub struct Zarinpal {
    merchant: String,
    api_base: url::Url,
    client: reqwest::Client,
    /// What the payer reads on the gateway page.
    description: String,
    known: Mutex<Cache>,
}

impl std::fmt::Debug for Zarinpal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Zarinpal")
            .field("merchant", &"[redacted]")
            .field("api_base", &self.api_base.as_str())
            .finish()
    }
}

impl Zarinpal {
    /// The name on the gateway page: `<name> payment`.
    pub fn named(mut self, name: &str) -> Zarinpal {
        self.description = format!("{name} payment").trim().to_owned();
        self
    }

    pub fn new(
        merchant: String,
        api_base: url::Url,
        timeout: Duration,
    ) -> anyhow::Result<Zarinpal> {
        anyhow::ensure!(!merchant.trim().is_empty(), "zarinpal merchant is empty");
        anyhow::ensure!(
            !api_base.cannot_be_a_base(),
            "zarinpal api_base must be an http(s) base url"
        );
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(Zarinpal {
            description: "payment".to_owned(),
            merchant,
            api_base,
            client,
            known: Mutex::new(Cache::default()),
        })
    }

    fn url(&self, segments: &[&str]) -> url::Url {
        let mut u = self.api_base.clone();
        {
            let mut p = u.path_segments_mut().expect("checked in new");
            p.pop_if_empty();
            for s in segments {
                p.push(s);
            }
        }
        u
    }

    fn api(&self, name: &str) -> url::Url {
        self.url(&["pg", "v4", "payment", name])
    }

    async fn post(&self, name: &str, mut body: Value) -> Result<Value, PaymentError> {
        body["merchant_id"] = json!(self.merchant);
        let resp = self
            .client
            .post(self.api(name))
            .header("Accept", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(transport)?;
        let status = resp.status();
        // ZarinPal answers failures with an HTTP 4xx and a JSON `errors`
        // object, so a readable body is parsed whatever the status.
        let parsed: Result<Value, _> = resp.json().await;
        match (parsed, status.as_u16()) {
            (_, c @ 500..=599) => Err(PaymentError::Unavailable(format!("zarinpal: HTTP {c}"))),
            (Ok(v), _) => Ok(v),
            (Err(_), 401 | 403) => Err(PaymentError::Auth),
            (Err(_), c) => Err(PaymentError::Other(anyhow::anyhow!(
                "zarinpal: HTTP {c}, unreadable response"
            ))),
        }
    }

    fn remember(&self, authority: &str, amount_rial: i64, reference: &str) {
        let mut c = self.known.lock().expect("zarinpal cache lock");
        c.seq += 1;
        let seq = c.seq;
        if c.map.len() >= CACHE_CAP
            && let Some(oldest) = c
                .map
                .iter()
                .min_by_key(|(_, k)| k.seq)
                .map(|(a, _)| a.clone())
        {
            c.map.remove(&oldest);
        }
        c.map.insert(
            authority.to_owned(),
            Known {
                amount_rial,
                reference: reference.to_owned(),
                seq,
            },
        );
    }

    /// The amount (and our order id when known) for an authority: from memory,
    /// else from the merchant's unverified list.
    async fn known(&self, authority: &str) -> Result<(i64, Option<String>), PaymentError> {
        if let Some(k) = self
            .known
            .lock()
            .expect("zarinpal cache lock")
            .map
            .get(authority)
        {
            return Ok((k.amount_rial, Some(k.reference.clone())));
        }
        let body = self.post("unVerified.json", json!({})).await?;
        let (code, _) = codes(&body);
        if code != Some(100) {
            return Err(common(code));
        }
        body["data"]["authorities"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|a| a["authority"].as_str() == Some(authority))
            .and_then(|a| a["amount"].as_i64())
            .map(|amount| (amount, None))
            .ok_or_else(|| {
                PaymentError::Other(anyhow::anyhow!(
                    "zarinpal: amount of this authority is unknown to the adapter"
                ))
            })
    }
}

fn transport(e: reqwest::Error) -> PaymentError {
    if e.is_decode() {
        return PaymentError::Other(anyhow::anyhow!("zarinpal: unreadable response"));
    }
    let why = if e.is_timeout() {
        "timeout"
    } else if e.is_connect() {
        "connection failed"
    } else {
        "transport error"
    };
    PaymentError::Unavailable(format!("zarinpal: {why}"))
}

/// An authority is `A` + 35 digits; anything else cannot be one.
fn authority(track_id: &str) -> Result<&str, PaymentError> {
    let ok = !track_id.is_empty()
        && track_id.len() <= 64
        && track_id.chars().all(|c| c.is_ascii_alphanumeric());
    ok.then_some(track_id).ok_or(PaymentError::UnknownTrack)
}

/// `(data.code, errors.code)`: success carries `data.code`, a refusal carries
/// `errors.code` and an empty `data`.
fn codes(body: &Value) -> (Option<i64>, Option<i64>) {
    (
        body["data"]["code"].as_i64(),
        body["errors"]["code"].as_i64(),
    )
}

/// Codes shared by every endpoint: -10 ip/merchant invalid, -11 merchant not
/// active, -15 suspended, -16 level too low (all credentials); -12 too many
/// attempts (try later).
fn common(code: Option<i64>) -> PaymentError {
    match code {
        Some(-10 | -11 | -15 | -16) => PaymentError::Auth,
        Some(-12) => PaymentError::Unavailable("zarinpal: too many attempts".into()),
        Some(c) => PaymentError::Other(anyhow::anyhow!("zarinpal: code {c}")),
        None => PaymentError::Other(anyhow::anyhow!("zarinpal: response has no code")),
    }
}

#[async_trait]
impl PaymentProvider for Zarinpal {
    fn id(&self) -> &'static str {
        "zarinpal"
    }

    async fn request(
        &self,
        amount_rial: i64,
        callback_url: &url::Url,
        reference: &str,
    ) -> Result<PaymentStart, PaymentError> {
        let body = self
            .post(
                "request.json",
                json!({
                    "amount": amount_rial,
                    "currency": "IRR",
                    "callback_url": callback_url.as_str(),
                    "description": self.description,
                    "metadata": {"order_id": reference},
                }),
            )
            .await?;
        let (data, err) = codes(&body);
        match (data, err) {
            (Some(100), _) => {
                let a = body["data"]["authority"]
                    .as_str()
                    .map(str::to_owned)
                    .filter(|a| authority(a).is_ok())
                    .ok_or_else(|| {
                        PaymentError::Other(anyhow::anyhow!("zarinpal: response has no authority"))
                    })?;
                self.remember(&a, amount_rial, reference);
                Ok(PaymentStart {
                    redirect_url: self.url(&["pg", "StartPay", &a]),
                    track_id: a,
                })
            }
            (_, Some(-9)) => Err(PaymentError::Rejected(
                "gateway refused the amount or callback url".into(),
            )),
            (d, e) => Err(common(e.or(d))),
        }
    }

    /// 100 settles; 101 (already verified) is the same success again. The
    /// amount sent is ours, so a different amount at the gateway is an error
    /// (never a grant).
    async fn verify(&self, track_id: &str) -> Result<Verified, PaymentError> {
        let a = authority(track_id)?;
        let (amount_rial, order_id) = self.known(a).await?;
        let body = self
            .post(
                "verify.json",
                json!({"amount": amount_rial, "authority": a}),
            )
            .await?;
        let (data, err) = codes(&body);
        match (data, err) {
            (Some(100 | 101), _) => {
                let ref_number = match &body["data"]["ref_id"] {
                    Value::Number(n) => n.to_string(),
                    Value::String(s) => s.clone(),
                    _ => String::new(),
                };
                let card_mask = body["data"]["card_pan"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned);
                Ok(Verified {
                    amount_rial,
                    ref_number,
                    card_mask,
                    order_id,
                })
            }
            // -51 payment failed or cancelled.
            (_, Some(-51)) => Err(PaymentError::NotPaid),
            // -50 amount differs from what was paid: never credited.
            (_, Some(-50)) => Err(PaymentError::Rejected(
                "amount differs at the gateway".into(),
            )),
            // -53 authority not this merchant's, -54 invalid, -55 not found.
            (_, Some(-55..=-53)) => Err(PaymentError::UnknownTrack),
            (d, e) => Err(common(e.or(d))),
        }
    }

    async fn inquire(&self, track_id: &str) -> Result<Inquiry, PaymentError> {
        let a = authority(track_id)?;
        let body = self.post("inquiry.json", json!({"authority": a})).await?;
        let (data, err) = codes(&body);
        match (data, err) {
            (Some(100), _) => {}
            (_, Some(-55..=-53)) => return Err(PaymentError::UnknownTrack),
            (d, e) => return Err(common(e.or(d))),
        }
        let status = body["data"]["status"].as_str().unwrap_or("");
        Ok(match status {
            "PAID" => {
                let (amount_rial, order_id) = self.known(a).await?;
                Inquiry::Paid(Verified {
                    amount_rial,
                    ref_number: String::new(),
                    card_mask: None,
                    order_id,
                })
            }
            "VERIFIED" => {
                let (amount_rial, order_id) = self.known(a).await?;
                Inquiry::Verified(Verified {
                    amount_rial,
                    ref_number: String::new(),
                    card_mask: None,
                    order_id,
                })
            }
            // Not paid yet: the payer may still be on the gateway page.
            "" | "ACTIVE" | "IN_BANK" => Inquiry::Pending,
            // FAILED, REVERSED, TRASH and anything else: cancelled or refused.
            _ => Inquiry::Failed(-51),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn z(base: &str) -> Zarinpal {
        Zarinpal::new(
            "m-SECRET".into(),
            base.parse().unwrap(),
            Duration::from_secs(1),
        )
        .unwrap()
    }

    #[test]
    fn urls_keep_base_path() {
        assert_eq!(
            z("https://payment.zarinpal.com/")
                .api("verify.json")
                .as_str(),
            "https://payment.zarinpal.com/pg/v4/payment/verify.json"
        );
        assert_eq!(
            z("http://127.0.0.1:9/zp")
                .url(&["pg", "StartPay", "A1"])
                .as_str(),
            "http://127.0.0.1:9/zp/pg/StartPay/A1"
        );
    }

    #[test]
    fn debug_hides_merchant() {
        assert!(!format!("{:?}", z("https://payment.zarinpal.com/")).contains("SECRET"));
    }

    #[test]
    fn rejects_empty_merchant() {
        assert!(Zarinpal::new(" ".into(), default_api_base(), Duration::from_secs(1)).is_err());
    }

    #[test]
    fn authorities_are_alphanumeric() {
        assert!(authority("A00000000000000000000000000000000001").is_ok());
        assert!(matches!(authority("../x"), Err(PaymentError::UnknownTrack)));
        assert!(matches!(authority(""), Err(PaymentError::UnknownTrack)));
    }

    #[test]
    fn the_cache_is_bounded() {
        let zp = z("https://payment.zarinpal.com/");
        for i in 0..CACHE_CAP + 10 {
            zp.remember(&format!("A{i}"), 1, "r");
        }
        assert_eq!(zp.known.lock().unwrap().map.len(), CACHE_CAP);
    }
}
