use async_trait::async_trait;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, thiserror::Error)]
pub enum CapabilityError {
    #[error("invalid recipient")]
    InvalidRecipient,
    #[error("provider unavailable: {0}")]
    Unavailable(String),
    #[error("provider quota exhausted")]
    Quota,
    /// The provider rejected our credentials (bad or revoked token): a
    /// site-wide fault, not one message's.
    #[error("provider rejected the credentials")]
    Auth,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

#[async_trait]
pub trait SmsProvider: Send + Sync {
    /// "fake", "kavenegar", "smsgate".
    fn id(&self) -> &'static str;
    /// Returns the provider's message id. `to` is a normalized `09xxxxxxxxx`.
    async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError>;
}

/// `+98912…`, `0098912…`, `912…`, `0912…` (Persian/Arabic digits ok) to `0912xxxxxxx`.
pub fn normalize_ir_mobile(s: &str) -> Option<String> {
    let mut d = String::new();
    let mut plus = false;
    for (i, c) in s.trim().chars().enumerate() {
        match c {
            '۰'..='۹' => d.push(char::from(b'0' + (c as u32 - '۰' as u32) as u8)),
            '٠'..='٩' => d.push(char::from(b'0' + (c as u32 - '٠' as u32) as u8)),
            '0'..='9' => d.push(c),
            '+' if i == 0 => plus = true,
            ' ' | '-' | '\u{a0}' => {}
            _ => return None,
        }
    }
    let _ = plus;
    let rest = if let Some(r) = d.strip_prefix("0098") {
        r
    } else if let Some(r) = d.strip_prefix("98") {
        r
    } else if let Some(r) = d.strip_prefix('0') {
        r
    } else {
        &d
    };
    (rest.len() == 10 && rest.starts_with('9')).then(|| format!("0{rest}"))
}

/// Tries providers in order with failover.
#[derive(Clone)]
pub struct SmsSender {
    providers: Vec<Arc<dyn SmsProvider>>,
}

impl SmsSender {
    pub fn new(providers: Vec<Arc<dyn SmsProvider>>) -> SmsSender {
        SmsSender { providers }
    }

    /// Normalizes first. `Unavailable`, `Quota` and `Auth` fall through to the
    /// next provider; `InvalidRecipient` stops; the first Ok id wins.
    pub async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError> {
        let to = normalize_ir_mobile(to).ok_or(CapabilityError::InvalidRecipient)?;
        let mut last = CapabilityError::Unavailable("no sms provider configured".into());
        for p in &self.providers {
            match p.send(&to, text).await {
                Ok(id) => return Ok(id),
                Err(CapabilityError::InvalidRecipient) => {
                    return Err(CapabilityError::InvalidRecipient);
                }
                Err(
                    e @ (CapabilityError::Unavailable(_)
                    | CapabilityError::Quota
                    | CapabilityError::Auth),
                ) => last = e,
                Err(e) => return Err(e),
            }
        }
        Err(last)
    }
}

/// Test double: records what it was asked to send.
#[derive(Default)]
pub struct FakeSms {
    pub sent: Mutex<Vec<(String, String)>>,
    n: AtomicUsize,
}

#[async_trait]
impl SmsProvider for FakeSms {
    fn id(&self) -> &'static str {
        "fake"
    }

    async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError> {
        let ok = to.len() == 11 && to.starts_with("09") && to.bytes().all(|b| b.is_ascii_digit());
        if !ok {
            return Err(CapabilityError::InvalidRecipient);
        }
        self.sent
            .lock()
            .expect("fake sms lock")
            .push((to.to_owned(), text.to_owned()));
        Ok(format!(
            "fake-{}",
            self.n.fetch_add(1, Ordering::Relaxed) + 1
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::{Capabilities, contract::sms_contract};

    struct Down;
    #[async_trait]
    impl SmsProvider for Down {
        fn id(&self) -> &'static str {
            "down"
        }
        async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
            Err(CapabilityError::Unavailable("down".into()))
        }
    }

    struct Rejects;
    #[async_trait]
    impl SmsProvider for Rejects {
        fn id(&self) -> &'static str {
            "rejects"
        }
        async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
            Err(CapabilityError::InvalidRecipient)
        }
    }

    struct Full;
    #[async_trait]
    impl SmsProvider for Full {
        fn id(&self) -> &'static str {
            "full"
        }
        async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
            Err(CapabilityError::Quota)
        }
    }

    #[test]
    fn normalize_ir_mobile_cases() {
        for (i, o) in [
            ("+989121234567", Some("09121234567")),
            ("00989121234567", Some("09121234567")),
            ("9121234567", Some("09121234567")),
            ("09121234567", Some("09121234567")),
            ("۰۹۱۲۱۲۳۴۵۶۷", Some("09121234567")),
            ("٠٩١٢١٢٣٤٥٦٧", Some("09121234567")),
            ("0912 123-4567", Some("09121234567")),
            ("0212345678", None),
            ("0912", None),
            ("abc", None),
        ] {
            assert_eq!(normalize_ir_mobile(i).as_deref(), o, "{i}");
        }
    }

    #[tokio::test]
    async fn fake_passes_contract() {
        sms_contract(|| Arc::new(FakeSms::default())).await;
    }

    #[tokio::test]
    async fn sender_falls_through_unavailable() {
        let fake = Arc::new(FakeSms::default());
        let caps = Capabilities::default()
            .with_sms(Arc::new(Down))
            .with_sms(Arc::new(Full))
            .with_sms(fake.clone());
        assert!(caps.has("sms"));
        let id = caps.sms().send("+989121234567", "hi").await.unwrap();
        assert_eq!(id, "fake-1");
        assert_eq!(
            *fake.sent.lock().unwrap(),
            vec![("09121234567".to_owned(), "hi".to_owned())]
        );
    }

    #[tokio::test]
    async fn sender_stops_on_invalid_recipient() {
        let fake = Arc::new(FakeSms::default());
        let caps = Capabilities::default()
            .with_sms(Arc::new(Rejects))
            .with_sms(fake.clone());
        let r = caps.sms().send("09121234567", "hi").await;
        assert!(matches!(r, Err(CapabilityError::InvalidRecipient)));
        assert!(fake.sent.lock().unwrap().is_empty());
        // un-normalizable numbers never reach a provider
        let r = caps.sms().send("123", "hi").await;
        assert!(matches!(r, Err(CapabilityError::InvalidRecipient)));
    }

    #[tokio::test]
    async fn all_unavailable_returns_last() {
        let caps = Capabilities::default()
            .with_sms(Arc::new(Full))
            .with_sms(Arc::new(Down));
        let r = caps.sms().send("09121234567", "hi").await;
        assert!(matches!(r, Err(CapabilityError::Unavailable(m)) if m == "down"));
        assert!(!Capabilities::new(["sms"]).has("sms"));
    }
}
