use crate::command::CommandError;
use crate::types::phone::{normalize_international, normalize_ir_mobile};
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
    /// The request reached the provider and no answer came back in time (or
    /// it was cut off): the message may have arrived. Not given to the next
    /// provider for an ordinary message, so it is not sent twice.
    #[error("no answer from the provider, it may have arrived: {0}")]
    Unknown(String),
    #[error("provider quota exhausted")]
    Quota,
    /// The provider rejected our credentials (bad or revoked token): a
    /// site-wide fault, not one message's.
    #[error("provider rejected the credentials")]
    Auth,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

/// What became of a message a provider took.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Delivery {
    /// On its way, or the provider has not heard yet.
    Awaiting,
    /// The provider cannot say (any more).
    Unknown,
    Undelivered,
    Delivered,
}

impl Delivery {
    pub fn as_str(self) -> &'static str {
        match self {
            Delivery::Awaiting => "awaiting",
            Delivery::Unknown => "unknown",
            Delivery::Undelivered => "undelivered",
            Delivery::Delivered => "delivered",
        }
    }
}

/// A provider's answer about one message it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The id `send` returned.
    pub id: String,
    pub state: Delivery,
    /// The provider's own word for it, e.g. `11` or `Failed`.
    pub code: String,
}

/// A message a provider took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accepted {
    pub provider: String,
    pub id: String,
    /// The provider can be asked what became of it.
    pub tracked: bool,
}

#[async_trait]
pub trait SmsProvider: Send + Sync {
    /// "fake", "kavenegar", "smsgate".
    fn id(&self) -> &'static str;
    /// Returns the provider's message id. `to` is a normalized `09xxxxxxxxx`.
    async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError>;
    /// Delivers a one-time verification `code`. A provider with an approved
    /// OTP-template route (Kavenegar `verify/lookup`; Melli Payamak patterns
    /// later) SHOULD use it and send `code` alone: the template's wording
    /// lives in the provider's panel, not in our code. `fallback_text`
    /// carries the same code as a plain message and is what the default
    /// sends, i.e. whenever no template is configured. Same errors as `send`.
    async fn send_code(
        &self,
        to: &str,
        code: &str,
        fallback_text: &str,
    ) -> Result<String, CapabilityError> {
        let _ = code;
        self.send(to, fallback_text).await
    }
    /// How many ids one call of [`SmsProvider::reports`] takes; 0 when the
    /// provider cannot say what became of a message.
    fn report_batch(&self) -> usize {
        0
    }
    /// What became of the messages with these ids. One the provider says
    /// nothing about is left out; it is asked about again later.
    async fn reports(&self, _ids: &[String]) -> Result<Vec<Report>, CapabilityError> {
        Ok(Vec::new())
    }
}

/// Tries providers in order with failover.
#[derive(Clone)]
pub struct SmsSender {
    providers: Vec<Arc<dyn SmsProvider>>,
    /// The site is not Iranian: a `+` number is a recipient too.
    abroad: bool,
}

impl SmsSender {
    pub fn new(providers: Vec<Arc<dyn SmsProvider>>) -> SmsSender {
        SmsSender {
            providers,
            abroad: false,
        }
    }

    pub fn abroad(mut self, abroad: bool) -> SmsSender {
        self.abroad = abroad;
        self
    }

    /// At least one provider is configured: without one no SMS can go out.
    pub fn configured(&self) -> bool {
        !self.providers.is_empty()
    }

    /// Normalizes first. `Unavailable`, `Quota` and `Auth` fall through to the
    /// next provider; `InvalidRecipient` stops; the first Ok id wins.
    /// `Unknown` (no answer, it may have arrived) stops an ordinary message;
    /// a one-time code goes on to the next provider, since a missing code is
    /// worse than two.
    pub async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError> {
        Ok(self.submit(to, text).await?.id)
    }

    /// Like [`SmsSender::send`], and says which provider took it.
    pub async fn submit(&self, to: &str, text: &str) -> Result<Accepted, CapabilityError> {
        self.deliver(to, None, text).await
    }

    /// The providers that can say what became of a message.
    pub fn reporting(&self) -> impl Iterator<Item = &Arc<dyn SmsProvider>> {
        self.providers.iter().filter(|p| p.report_batch() > 0)
    }

    /// Like [`SmsSender::send`], for a one-time code: each provider may use
    /// its template route for `code` and fall back to `text`.
    pub async fn send_code(
        &self,
        to: &str,
        code: &str,
        text: &str,
    ) -> Result<String, CapabilityError> {
        Ok(self.deliver(to, Some(code), text).await?.id)
    }

    async fn deliver(
        &self,
        to: &str,
        code: Option<&str>,
        text: &str,
    ) -> Result<Accepted, CapabilityError> {
        let to = normalize_ir_mobile(to)
            .or_else(|| self.abroad.then(|| normalize_international(to)).flatten())
            .ok_or(CapabilityError::InvalidRecipient)?;
        let mut last = CapabilityError::Unavailable("no sms provider configured".into());
        for p in &self.providers {
            let r = match code {
                Some(c) => p.send_code(&to, c, text).await,
                None => p.send(&to, text).await,
            };
            match r {
                Ok(id) => {
                    return Ok(Accepted {
                        provider: p.id().to_owned(),
                        id,
                        tracked: p.report_batch() > 0,
                    });
                }
                Err(CapabilityError::InvalidRecipient) => {
                    return Err(CapabilityError::InvalidRecipient);
                }
                Err(e @ CapabilityError::Unknown(_)) if code.is_some() => last = e,
                Err(e @ CapabilityError::Unknown(_)) => return Err(e),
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
    /// The `(to, code)` of each message that came in through `send_code`.
    pub codes: Mutex<Vec<(String, String)>>,
    n: AtomicUsize,
}

#[async_trait]
impl SmsProvider for FakeSms {
    fn id(&self) -> &'static str {
        "fake"
    }

    async fn send_code(&self, to: &str, code: &str, text: &str) -> Result<String, CapabilityError> {
        let id = self.send(to, text).await?;
        self.codes
            .lock()
            .expect("fake sms lock")
            .push((to.to_owned(), code.to_owned()));
        Ok(id)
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

/// [`Db::sms`](crate::module_db::Db::sms)'s handle.
pub struct SmsNow(SmsSender);

impl SmsNow {
    pub(crate) fn new(sender: SmsSender) -> SmsNow {
        SmsNow(sender)
    }

    /// With `code`, by each provider's one-time code route. The error says
    /// only what kind of failure it was: no number, text or code.
    pub async fn send_now(
        &self,
        to: &str,
        text: &str,
        code: Option<&str>,
    ) -> Result<(), CommandError> {
        let sent = match code {
            Some(code) => self.0.send_code(to, code, text).await,
            None => self.0.send(to, text).await,
        };
        sent.map(drop).map_err(|e| {
            let kind = match e {
                CapabilityError::InvalidRecipient => "invalid recipient",
                CapabilityError::Unavailable(_) => "unavailable",
                CapabilityError::Unknown(_) => "no answer",
                CapabilityError::Quota => "quota",
                CapabilityError::Auth => "auth",
                CapabilityError::Other(_) => "failed",
            };
            CommandError::Other(anyhow::anyhow!("sms: {kind}"))
        })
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

    struct NoAnswer;
    #[async_trait]
    impl SmsProvider for NoAnswer {
        fn id(&self) -> &'static str {
            "no-answer"
        }
        async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
            Err(CapabilityError::Unknown("timed out".into()))
        }
    }

    /// No answer: an ordinary message stops there, a code goes on.
    #[tokio::test]
    async fn no_answer_stops_a_message_and_a_code_goes_on() {
        let next = Arc::new(FakeSms::default());
        let s = SmsSender::new(vec![Arc::new(NoAnswer), next.clone()]);
        let e = s.send("09121234567", "hi").await.unwrap_err();
        assert!(matches!(e, CapabilityError::Unknown(_)), "{e:?}");
        assert!(next.sent.lock().unwrap().is_empty());
        let id = s
            .send_code("09121234567", "123456", "code 123456")
            .await
            .unwrap();
        assert_eq!(id, "fake-1");
        assert_eq!(next.codes.lock().unwrap().len(), 1);
        // The last provider not answering a code: the caller hears it.
        let only = SmsSender::new(vec![Arc::new(NoAnswer)]);
        let e = only.send_code("09121234567", "1", "t").await.unwrap_err();
        assert!(matches!(e, CapabilityError::Unknown(_)), "{e:?}");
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

    #[tokio::test]
    async fn send_code_defaults_to_plain_text_and_fails_over_alike() {
        // `Down` has no `send_code` of its own: its default calls `send`.
        let fake = Arc::new(FakeSms::default());
        let s = SmsSender::new(vec![Arc::new(Down), fake.clone()]);
        s.send_code("+989121234567", "123456", "code 123456")
            .await
            .unwrap();
        assert_eq!(
            *fake.sent.lock().unwrap(),
            vec![("09121234567".to_owned(), "code 123456".to_owned())]
        );
        assert_eq!(fake.codes.lock().unwrap().len(), 1);
        let e = s.send_code("12", "1", "t").await.unwrap_err();
        assert!(matches!(e, CapabilityError::InvalidRecipient));
        let rej = SmsSender::new(vec![Arc::new(Rejects), fake.clone()]);
        let e = rej.send_code("09121234567", "1", "t").await.unwrap_err();
        assert!(matches!(e, CapabilityError::InvalidRecipient));
        assert_eq!(fake.codes.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn fake_passes_contract() {
        sms_contract(|| Arc::new(FakeSms::default())).await;
    }

    #[derive(Default)]
    struct Takes(Mutex<Vec<String>>);
    #[async_trait]
    impl SmsProvider for Takes {
        fn id(&self) -> &'static str {
            "takes"
        }
        async fn send(&self, to: &str, _: &str) -> Result<String, CapabilityError> {
            self.0.lock().unwrap().push(to.to_owned());
            Ok("1".into())
        }
    }

    /// A `+` number that is not Iranian is refused at the sender itself on
    /// an Iranian site, whatever let it into the queue.
    #[tokio::test]
    async fn only_a_site_outside_iran_sends_to_a_number_from_abroad() {
        let takes = Arc::new(Takes::default());
        let iran = Capabilities::default().with_sms(takes.clone());
        let e = iran.sms().send("+351912345678", "hi").await.unwrap_err();
        assert!(matches!(e, CapabilityError::InvalidRecipient));
        assert!(takes.0.lock().unwrap().is_empty());
        let abroad = iran.with_abroad(true);
        abroad.sms().send("+351912345678", "hi").await.unwrap();
        assert_eq!(*takes.0.lock().unwrap(), ["+351912345678"]);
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

    #[test]
    fn configured_means_a_provider_is_set() {
        assert!(!Capabilities::default().sms().configured());
        assert!(
            Capabilities::default()
                .with_sms(Arc::new(Down))
                .sms()
                .configured()
        );
    }
}
