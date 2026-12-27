//! SMSGate provider: the "SMS Gateway for Android" app in **Local server**
//! mode, on a phone with its own SIM, reached over a private network.
//!
//! `POST {api_base}/message` with HTTP Basic auth sends; the reply carries
//! the message id, and `GET {api_base}/message/{id}` gives its delivery
//! state. A phone can stop answering silently (battery optimisation, lost
//! network), so the provider guards itself the way the earlier production
//! client did:
//!
//! - a timeout per call (default 15 s: a sleeping phone needs a few seconds
//!   to wake, and on 2026-12-14 a 2 s timeout lost the owner's setup link,
//!   #355);
//! - one more try, after a short pause, when the phone could not be
//!   connected to at all. A call that was sent and then timed out is not
//!   repeated: the phone may already hold the message, and a second copy
//!   would be a duplicate SMS;
//! - a daily cap on sent messages (default 20, Tehran calendar day): past it,
//!   `Quota`, so failover moves on;
//! - a cooldown after a failure: the phone is skipped with `Unavailable`
//!   and no call, so failover goes straight to the next provider. The first
//!   failure of a run skips it for a minute at most; from the second in a
//!   row, for the full cooldown (default 10 min).
//!
//! The counters and the time the gateway started failing
//! ([`SmsGate::failing_since`]) live in memory: a restart resets them.
//! The password never appears in an error or in `Debug`.

use async_trait::async_trait;
use karb_core::capability::{CapabilityError, Delivery, Report, SmsProvider};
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
            timeout: Duration::from_secs(15),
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
    /// Failures in a row since the last success.
    failures: u32,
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

/// Messages asked about in one go; each is a call of its own.
const STATE_BATCH: usize = 20;

/// The phone's word for a message's state. `Sent` is the carrier's yes, not
/// the recipient's.
fn delivery(state: &str) -> Delivery {
    match state {
        "Delivered" => Delivery::Delivered,
        "Failed" => Delivery::Undelivered,
        _ => Delivery::Awaiting,
    }
}

/// The longest the phone is skipped after the first failure of a run.
const FIRST_FAILURE_COOLDOWN: Duration = Duration::from_secs(60);
/// The wait before the one retry of a call that could not connect.
const RETRY_PAUSE: Duration = Duration::from_millis(500);

/// How long to skip the phone after its `failures`-th failure in a row.
fn cooldown_after(failures: u32, full: Duration) -> Duration {
    if failures <= 1 {
        full.min(FIRST_FAILURE_COOLDOWN)
    } else {
        full
    }
}

/// Iran keeps UTC+03:30 all year (no daylight saving since 2022).
const TEHRAN_OFFSET_SECS: u64 = 3 * 3600 + 30 * 60;

fn tehran_day(now: SystemTime) -> i64 {
    let secs = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    ((secs + TEHRAN_OFFSET_SECS) / 86_400) as i64
}

/// `09xxxxxxxxx` to `+989xxxxxxxxx`; a `+` number (the sender lets one through
/// only on a site outside Iran) as it is; anything else is not a number we
/// send to.
fn international(to: &str) -> Option<String> {
    if let Some(d) = to.strip_prefix('+') {
        let ok = (8..=15).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit());
        return ok.then(|| to.to_owned());
    }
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
        if e.is_connect() || e.is_builder() {
            // Nothing reached the phone: certainly not sent.
            CapabilityError::Unavailable(format!("smsgate: {e}"))
        } else if e.is_timeout() {
            CapabilityError::Unknown("smsgate: timed out".into())
        } else {
            CapabilityError::Unknown(format!("smsgate: {e}"))
        }
    }

    fn failed(&self) {
        let mut h = self.health();
        h.failures = h.failures.saturating_add(1);
        let cooldown = cooldown_after(h.failures, self.limits.cooldown);
        if !cooldown.is_zero() {
            h.cooldown_until = Some(Instant::now() + cooldown);
        }
        h.failing_since.get_or_insert_with(SystemTime::now);
    }

    async fn post(&self, phone: &str, text: &str) -> Result<String, CapabilityError> {
        let call = || {
            self.client
                .post(self.url(&["message"]))
                .basic_auth(&self.user, Some(&self.password))
                .json(&json!({"textMessage": {"text": text}, "phoneNumbers": [phone]}))
                .send()
        };
        let resp = match call().await {
            // Nothing reached the phone, so a second try cannot duplicate.
            Err(e) if e.is_connect() => {
                tokio::time::sleep(RETRY_PAUSE).await;
                call().await
            }
            r => r,
        }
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
    /// `Failed`, ...), as the phone reports it; `None` when it does not know
    /// the message, `Other` when its answer is of no use.
    pub async fn delivery_state(&self, id: &str) -> Result<Option<String>, CapabilityError> {
        let resp = self
            .client
            .get(self.url(&["message", id]))
            .basic_auth(&self.user, Some(&self.password))
            .send()
            .await
            .map_err(Self::transport)?;
        match resp.status().as_u16() {
            200 => {}
            404 => return Ok(None),
            401 | 403 => return Err(CapabilityError::Auth),
            s => return Err(anyhow::anyhow!("smsgate: status {s}").into()),
        }
        let body = resp.text().await.map_err(Self::transport)?;
        let v: Value = serde_json::from_str(&body).unwrap_or_default();
        v["state"]
            .as_str()
            .map(|s| Some(s.to_owned()))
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
                h.failures = 0;
                h.failing_since = None;
                h.last_ok = Some(SystemTime::now());
            }
            Err(
                CapabilityError::Unavailable(_)
                | CapabilityError::Unknown(_)
                | CapabilityError::Auth,
            ) => self.failed(),
            Err(_) => {}
        }
        r
    }

    fn report_batch(&self) -> usize {
        STATE_BATCH
    }

    /// One call per message. One the phone has no usable answer about is left
    /// out and the next is asked about; a phone that does not answer at all,
    /// or refuses us, is not asked twenty times. Not answering here is no
    /// reason to skip the phone for sending, so the safeguards are left
    /// alone; while they skip it, it is not asked either.
    async fn reports(&self, ids: &[String]) -> Result<Vec<Report>, CapabilityError> {
        let cooling = self.health().cooldown_until;
        if cooling.is_some_and(|t| Instant::now() < t) {
            return Err(CapabilityError::Unavailable(
                "smsgate: skipped, cooling down after a failure".into(),
            ));
        }
        let mut out = Vec::new();
        let mut failed = None;
        for id in ids {
            let (state, code) = match self.delivery_state(id).await {
                Ok(Some(s)) => (delivery(&s), s),
                Ok(None) => (Delivery::Unknown, "404".to_owned()),
                Err(e) => {
                    let answered = matches!(e, CapabilityError::Other(_));
                    failed = Some(e);
                    if answered {
                        continue;
                    }
                    break;
                }
            };
            out.push(Report {
                id: id.clone(),
                state,
                code,
            });
        }
        match failed {
            Some(e) if out.is_empty() => Err(e),
            _ => Ok(out),
        }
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
    fn the_first_failure_of_a_run_cools_down_for_a_minute_at_most() {
        let full = Duration::from_secs(600);
        assert_eq!(cooldown_after(1, full), Duration::from_secs(60));
        assert_eq!(cooldown_after(2, full), full);
        assert_eq!(cooldown_after(9, full), full);
        // A shorter configured cooldown is kept, and zero still means never.
        assert_eq!(
            cooldown_after(1, Duration::from_secs(5)),
            Duration::from_secs(5)
        );
        assert_eq!(cooldown_after(1, Duration::ZERO), Duration::ZERO);
    }

    #[test]
    fn the_day_turns_at_tehran_midnight() {
        // 2026-12-14 20:29:59 UTC is 23:59:59 in Tehran; a second later, the next day.
        let before = UNIX_EPOCH + Duration::from_secs(1_797_280_199);
        let after = before + Duration::from_secs(1);
        assert_eq!(tehran_day(after), tehran_day(before) + 1);
    }
}
