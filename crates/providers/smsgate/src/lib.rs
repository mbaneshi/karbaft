//! SMSGate provider: the "SMS Gateway for Android" app in **Local server**
//! mode, on a phone with its own SIM, reached over a private network.
//!
//! `POST {api_base}/message` with HTTP Basic auth sends; the reply carries
//! the message id, and `GET {api_base}/message/{id}` gives its delivery
//! state. A phone can stop answering silently (battery optimisation, lost
//! network), so the provider guards itself the way the earlier production
//! client did:
//!
//! - a short timeout per call (default 2 s);
//! - a daily cap on sent messages (default 20, Tehran calendar day): past it,
//!   `Quota`, so failover moves on;
//! - a cooldown after a failure (default 10 min): the phone is skipped with
//!   `Unavailable` and no call, so failover goes straight to the next
//!   provider.
//!
//! The counters and the time the gateway started failing
//! ([`SmsGate::failing_since`]) live in memory: a restart resets them.
//! The password never appears in an error or in `Debug`.

use async_trait::async_trait;
use karb_core::capability::{CapabilityError, SmsProvider};
use serde_json::{Value, json};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The gateway's safeguards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub timeout: Duration,
    /// Messages per Tehran calendar day; at least 1.
    pub daily_cap: u32,
    /// How long the phone is skipped after a failure; zero: never skipped.
    pub cooldown: Duration,
}

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            timeout: Duration::from_secs(2),
            daily_cap: 20,
            cooldown: Duration::from_secs(600),
        }
    }
}

#[derive(Default)]
struct Health {
    /// Tehran day number of `sent`.
    day: i64,
    sent: u32,
    cooldown_until: Option<Instant>,
    failing_since: Option<SystemTime>,
    last_ok: Option<SystemTime>,
}

pub struct SmsGate {
    api_base: url::Url,
    user: String,
    password: String,
    limits: Limits,
    client: reqwest::Client,
    health: Mutex<Health>,
}

impl std::fmt::Debug for SmsGate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SmsGate")
            .field("api_base", &self.api_base.as_str())
            .field("user", &self.user)
            .field("password", &"[redacted]")
            .field("limits", &self.limits)
            .finish()
    }
}

/// Iran keeps UTC+03:30 all year (no daylight saving since 2022).
const TEHRAN_OFFSET_SECS: u64 = 3 * 3600 + 30 * 60;

fn tehran_day(now: SystemTime) -> i64 {
    let secs = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    ((secs + TEHRAN_OFFSET_SECS) / 86_400) as i64
}

/// `09xxxxxxxxx` to `+989xxxxxxxxx`; anything else is not a number we send to.
fn international(to: &str) -> Option<String> {
    let ok = to.len() == 11 && to.starts_with("09") && to.bytes().all(|b| b.is_ascii_digit());
    ok.then(|| format!("+98{}", &to[1..]))
}

impl SmsGate {
    pub fn new(
        api_base: url::Url,
        user: impl Into<String>,
        password: impl Into<String>,
        limits: Limits,
    ) -> anyhow::Result<SmsGate> {
        let user = user.into().trim().to_owned();
        let password = password.into().trim().to_owned();
        anyhow::ensure!(!user.is_empty(), "smsgate user is empty");
        anyhow::ensure!(!password.is_empty(), "smsgate password is empty");
        anyhow::ensure!(limits.daily_cap > 0, "smsgate daily cap must be at least 1");
        anyhow::ensure!(
            !api_base.cannot_be_a_base(),
            "smsgate api_base must be an http(s) base url"
        );
        let client = reqwest::Client::builder()
            .timeout(limits.timeout)
            .build()
            .map_err(|e| anyhow::anyhow!("building http client: {}", e.without_url()))?;
        Ok(SmsGate {
            api_base,
            user,
            password,
            limits,
            client,
            health: Mutex::new(Health::default()),
        })
    }

    /// When the gateway's current run of failures began; `None` once a
    /// send succeeds. A cap or a bad number is not a gateway failure.
    pub fn failing_since(&self) -> Option<SystemTime> {
        self.health().failing_since
    }

    /// When a send last succeeded (since start).
    pub fn last_ok(&self) -> Option<SystemTime> {
        self.health().last_ok
    }

    fn health(&self) -> std::sync::MutexGuard<'_, Health> {
        self.health.lock().expect("smsgate health lock")
    }

    fn url(&self, segments: &[&str]) -> url::Url {
        let mut u = self.api_base.clone();
        {
            let mut segs = u.path_segments_mut().expect("checked in new");
            segs.pop_if_empty();
            for s in segments {
                segs.push(s);
            }
        }
        u
    }

    fn transport(e: reqwest::Error) -> CapabilityError {
        let e = e.without_url();
        if e.is_timeout() {
            CapabilityError::Unavailable("smsgate: timed out".into())
        } else {
            CapabilityError::Unavailable(format!("smsgate: {e}"))
        }
    }

    fn failed(&self) {
        let mut h = self.health();
        if !self.limits.cooldown.is_zero() {
            h.cooldown_until = Some(Instant::now() + self.limits.cooldown);
        }
        h.failing_since.get_or_insert_with(SystemTime::now);
    }

    async fn post(&self, phone: &str, text: &str) -> Result<String, CapabilityError> {
        let resp = self
            .client
            .post(self.url(&["message"]))
            .basic_auth(&self.user, Some(&self.password))
            .json(&json!({"textMessage": {"text": text}, "phoneNumbers": [phone]}))
            .send()
            .await
            .map_err(Self::transport)?;
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        if status.is_success() {
            return serde_json::from_str::<Value>(&body)
                .ok()
                .and_then(|v| {
                    v["id"]
                        .as_str()
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                })
                .ok_or_else(|| {
                    CapabilityError::Other(anyhow::anyhow!("smsgate: reply has no message id"))
                });
        }
        Err(match status.as_u16() {
            401 | 403 => CapabilityError::Auth,
            400 | 422 if body.to_ascii_lowercase().contains("phone") => {
                CapabilityError::InvalidRecipient
            }
            s => CapabilityError::Unavailable(format!("smsgate: status {s}")),
        })
    }

    /// The delivery state of a sent message (`Pending`, `Sent`, `Delivered`,
    /// `Failed`, ...), as the phone reports it.
    pub async fn delivery_state(&self, id: &str) -> Result<String, CapabilityError> {
        let resp = self
            .client
            .get(self.url(&["message", id]))
            .basic_auth(&self.user, Some(&self.password))
            .send()
            .await
            .map_err(Self::transport)?;
        match resp.status().as_u16() {
            200 => {}
            401 | 403 => return Err(CapabilityError::Auth),
            s => return Err(CapabilityError::Unavailable(format!("smsgate: status {s}"))),
        }
        let v: Value = resp.json().await.map_err(Self::transport)?;
        v["state"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| CapabilityError::Other(anyhow::anyhow!("smsgate: reply has no state")))
    }
}

#[async_trait]
impl SmsProvider for SmsGate {
    fn id(&self) -> &'static str {
        "smsgate"
    }

    async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError> {
        let phone = international(to).ok_or(CapabilityError::InvalidRecipient)?;
        {
            let mut h = self.health();
            if h.cooldown_until.is_some_and(|t| Instant::now() < t) {
                return Err(CapabilityError::Unavailable(
                    "smsgate: skipped, cooling down after a failure".into(),
                ));
            }
            let today = tehran_day(SystemTime::now());
            if h.day != today {
                h.day = today;
                h.sent = 0;
            }
            if h.sent >= self.limits.daily_cap {
                return Err(CapabilityError::Quota);
            }
        }
        let r = self.post(&phone, text).await;
        match &r {
            Ok(_) => {
                let mut h = self.health();
                h.sent += 1;
                h.cooldown_until = None;
                h.failing_since = None;
                h.last_ok = Some(SystemTime::now());
            }
            Err(CapabilityError::Unavailable(_) | CapabilityError::Auth) => self.failed(),
            Err(_) => {}
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_go_international() {
        assert_eq!(
            international("09121234567").as_deref(),
            Some("+989121234567")
        );
        assert!(international("9121234567").is_none());
        assert!(international("0912123456x").is_none());
    }

    #[test]
    fn the_day_turns_at_tehran_midnight() {
        // 2026-12-14 20:29:59 UTC is 23:59:59 in Tehran; a second later, the next day.
        let before = UNIX_EPOCH + Duration::from_secs(1_797_280_199);
        let after = before + Duration::from_secs(1);
        assert_eq!(tehran_day(after), tehran_day(before) + 1);
    }
}
