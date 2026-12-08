//! Zibal internet payment gateway (IPG), from Zibal's published OpenAPI
//! spec: `POST /v1/request`, the payer's page `GET /start/{trackId}`,
//! `POST /v1/verify` and `POST /v1/inquiry`. Amounts are rials.
//!
//! The merchant id stays out of every error and `Debug` output, and gateway
//! response bodies are never copied into errors. Zibal answers HTTP 200 with
//! a `result` code; the codes are mapped to [`PaymentError`]s here.
//!
//! For tests, Zibal's shared sandbox merchant is `zibal`.

use async_trait::async_trait;
use ground_core::capability::{Inquiry, PaymentError, PaymentProvider, PaymentStart, Verified};
use serde_json::{Value, json};
use std::time::Duration;

/// Zibal's sandbox merchant: requests succeed, no money moves.
pub const SANDBOX_MERCHANT: &str = "zibal";

pub fn default_api_base() -> url::Url {
    url::Url::parse("https://gateway.zibal.ir/").expect("static url")
}

pub struct Zibal {
    merchant: String,
    api_base: url::Url,
    client: reqwest::Client,
}

impl std::fmt::Debug for Zibal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Zibal")
            .field("merchant", &"[redacted]")
            .field("api_base", &self.api_base.as_str())
            .finish()
    }
}

impl Zibal {
    pub fn new(merchant: String, api_base: url::Url, timeout: Duration) -> anyhow::Result<Zibal> {
        anyhow::ensure!(!merchant.trim().is_empty(), "zibal merchant is empty");
        anyhow::ensure!(
            !api_base.cannot_be_a_base(),
            "zibal api_base must be an http(s) base url"
        );
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(Zibal {
            merchant,
            api_base,
            client,
        })
    }

    /// `{api_base}/{segments...}`, keeping any base path.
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

    async fn post(&self, segments: &[&str], body: Value) -> Result<Value, PaymentError> {
        let resp = self
            .client
            .post(self.url(segments))
            .json(&body)
            .send()
            .await
            .map_err(transport)?;
        let status = resp.status();
        if !status.is_success() {
            return Err(match status.as_u16() {
                401 | 403 => PaymentError::Auth,
                c @ 500..=599 => PaymentError::Unavailable(format!("zibal: HTTP {c}")),
                c => PaymentError::Other(anyhow::anyhow!("zibal: HTTP {c}")),
            });
        }
        resp.json().await.map_err(transport)
    }
}

fn transport(e: reqwest::Error) -> PaymentError {
    if e.is_decode() {
        return PaymentError::Other(anyhow::anyhow!("zibal: unreadable response"));
    }
    let why = if e.is_timeout() {
        "timeout"
    } else if e.is_connect() {
        "connection failed"
    } else {
        "transport error"
    };
    PaymentError::Unavailable(format!("zibal: {why}"))
}

/// Track ids are int64 in Zibal's API; anything else cannot be one.
fn track(track_id: &str) -> Result<i64, PaymentError> {
    track_id
        .parse::<i64>()
        .ok()
        .filter(|n| *n > 0)
        .ok_or(PaymentError::UnknownTrack)
}

fn result_code(body: &Value) -> Result<i64, PaymentError> {
    body["result"]
        .as_i64()
        .ok_or_else(|| PaymentError::Other(anyhow::anyhow!("zibal: response has no result")))
}

/// Codes shared by every endpoint: the merchant was refused (102 not found,
/// 103 inactive, 104 invalid) or our address is not registered (115).
fn common(code: i64) -> PaymentError {
    match code {
        102..=104 | 115 => PaymentError::Auth,
        c => PaymentError::Other(anyhow::anyhow!("zibal: result {c}")),
    }
}

/// `amount`, `refNumber`, `cardNumber`, `orderId` of a verify or inquiry
/// answer.
fn verified_of(body: &Value) -> Result<Verified, PaymentError> {
    let amount_rial = body["amount"]
        .as_i64()
        .ok_or_else(|| PaymentError::Other(anyhow::anyhow!("zibal: response has no amount")))?;
    let ref_number = match &body["refNumber"] {
        Value::Number(n) => n.to_string(),
        Value::String(s) if !s.is_empty() => s.clone(),
        _ => String::new(),
    };
    let card_mask = body["cardNumber"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let order_id = match &body["orderId"] {
        Value::String(s) if !s.is_empty() => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    Ok(Verified {
        amount_rial,
        ref_number,
        card_mask,
        order_id,
    })
}

#[async_trait]
impl PaymentProvider for Zibal {
    fn id(&self) -> &'static str {
        "zibal"
    }

    async fn request(
        &self,
        amount_rial: i64,
        callback_url: &url::Url,
        reference: &str,
    ) -> Result<PaymentStart, PaymentError> {
        let body = self
            .post(
                &["v1", "request"],
                json!({
                    "merchant": self.merchant,
                    "amount": amount_rial,
                    "callbackUrl": callback_url.as_str(),
                    "orderId": reference,
                }),
            )
            .await?;
        match result_code(&body)? {
            100 => {
                let id = body["trackId"].as_i64().filter(|n| *n > 0).ok_or_else(|| {
                    PaymentError::Other(anyhow::anyhow!("zibal: response has no trackId"))
                })?;
                Ok(PaymentStart {
                    track_id: id.to_string(),
                    redirect_url: self.url(&["start", &id.to_string()]),
                })
            }
            105 => Err(PaymentError::Rejected(
                "amount must be more than 1,000 rial".into(),
            )),
            106 => Err(PaymentError::Rejected("invalid callback url".into())),
            113 => Err(PaymentError::Rejected(
                "amount is above the gateway's limit".into(),
            )),
            c => Err(common(c)),
        }
    }

    /// 100 settles; 201 (already verified) is the same success again. A 201
    /// answer without the amount is completed by an inquiry.
    async fn verify(&self, track_id: &str) -> Result<Verified, PaymentError> {
        let id = track(track_id)?;
        let body = self
            .post(
                &["v1", "verify"],
                json!({"merchant": self.merchant, "trackId": id}),
            )
            .await?;
        match result_code(&body)? {
            100 => verified_of(&body),
            201 if body["amount"].is_i64() => verified_of(&body),
            201 => match self.inquire(track_id).await? {
                Inquiry::Verified(v) | Inquiry::Paid(v) => Ok(v),
                _ => Err(PaymentError::NotPaid),
            },
            202 => Err(PaymentError::NotPaid),
            203 => Err(PaymentError::UnknownTrack),
            c => Err(common(c)),
        }
    }

    async fn inquire(&self, track_id: &str) -> Result<Inquiry, PaymentError> {
        let id = track(track_id)?;
        let body = self
            .post(
                &["v1", "inquiry"],
                json!({"merchant": self.merchant, "trackId": id}),
            )
            .await?;
        match result_code(&body)? {
            100 => {}
            203 => return Err(PaymentError::UnknownTrack),
            c => return Err(common(c)),
        }
        // Status table: -1 waiting, 1 paid and verified, 2 paid not verified,
        // anything else cancelled, refused, refunded or reversed.
        Ok(match body["status"].as_i64() {
            Some(-1) => Inquiry::Pending,
            Some(1) => Inquiry::Verified(verified_of(&body)?),
            Some(2) => Inquiry::Paid(verified_of(&body)?),
            Some(s) => Inquiry::Failed(s),
            None => {
                return Err(PaymentError::Other(anyhow::anyhow!(
                    "zibal: inquiry has no status"
                )));
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn z(base: &str) -> Zibal {
        Zibal::new(
            "m-SECRET".into(),
            base.parse().unwrap(),
            Duration::from_secs(1),
        )
        .unwrap()
    }

    #[test]
    fn urls_keep_base_path() {
        assert_eq!(
            z("https://gateway.zibal.ir/")
                .url(&["v1", "verify"])
                .as_str(),
            "https://gateway.zibal.ir/v1/verify"
        );
        assert_eq!(
            z("http://127.0.0.1:9/zibal").url(&["start", "42"]).as_str(),
            "http://127.0.0.1:9/zibal/start/42"
        );
    }

    #[test]
    fn debug_hides_merchant() {
        let shown = format!("{:?}", z("https://gateway.zibal.ir/"));
        assert!(!shown.contains("SECRET"), "{shown}");
    }

    #[test]
    fn rejects_empty_merchant() {
        assert!(Zibal::new(" ".into(), default_api_base(), Duration::from_secs(1)).is_err());
    }

    #[test]
    fn track_ids_must_be_positive_integers() {
        assert!(matches!(track("abc"), Err(PaymentError::UnknownTrack)));
        assert!(matches!(track("-1"), Err(PaymentError::UnknownTrack)));
        assert_eq!(track("15966442233311").unwrap(), 15966442233311);
    }
}
