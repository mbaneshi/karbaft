//! The `messenger` capability: send a text to a chat and read incoming
//! updates (Bale today; Eitaa or another later behind the same trait).

use super::sms::CapabilityError;
use async_trait::async_trait;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// One incoming update. Updates that carry no text message keep their
/// `update_id` (so a poller can move its offset past them) with an empty
/// `text`, and an empty `chat_id` when there is no chat.
///
/// `from_id` is the sender's identity (the only identity to trust; never use
/// `chat_id` for that, a group's chat id is not a person). `message_id` is the
/// provider's id of the message and `chat_type` is e.g. "private" or "group".
/// Each is an empty string when the provider did not send it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Update {
    pub update_id: i64,
    pub chat_id: String,
    pub text: String,
    pub from_id: String,
    pub message_id: String,
    pub chat_type: String,
}

/// A message to a chat. A template or media is for networks that need or allow them; a provider
/// that cannot send one refuses the whole message and sends nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Message {
    pub text: String,
    pub template: Option<Template>,
    pub media: Option<Media>,
    /// The provider's id of the message this answers.
    pub reply_to: Option<String>,
}

impl Message {
    pub fn text(text: &str) -> Message {
        Message {
            text: text.to_owned(),
            ..Message::default()
        }
    }
}

/// A message the network approved in advance, with its fill-ins in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    pub name: String,
    pub params: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Image,
    Document,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Media {
    pub kind: MediaKind,
    /// An address or the provider's file id.
    pub reference: String,
    pub caption: String,
}

#[async_trait]
pub trait MessengerProvider: Send + Sync {
    /// "fake", "bale".
    fn id(&self) -> &str;
    /// Returns the provider's message id.
    async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError>;
    /// Updates with `update_id >= offset`, oldest first.
    async fn updates(&self, offset: i64) -> Result<Vec<Update>, CapabilityError>;

    /// Sends `m`. The default sends plain text and refuses a template or media.
    async fn send_message(&self, to: &str, m: &Message) -> Result<String, CapabilityError> {
        if m.template.is_some() || m.media.is_some() {
            return Err(CapabilityError::Other(anyhow::anyhow!(
                "{}: this messenger sends plain text only",
                self.id()
            )));
        }
        self.send(to, &m.text).await
    }

    /// True where a bot may write only to someone who has written to it (or agreed) first.
    fn requires_opt_in(&self) -> bool {
        false
    }

    /// `Some(hours)` where free text is allowed only that long after the person's last message,
    /// and a template is needed after.
    fn reply_window_hours(&self) -> Option<u32> {
        None
    }
}

/// Tries providers in order with failover.
#[derive(Clone)]
pub struct MessengerSender {
    providers: Vec<Arc<dyn MessengerProvider>>,
}

impl MessengerSender {
    pub fn new(providers: Vec<Arc<dyn MessengerProvider>>) -> MessengerSender {
        MessengerSender { providers }
    }

    /// The provider with this id, for a send that must go to that one and no other.
    pub fn provider(&self, id: &str) -> Option<Arc<dyn MessengerProvider>> {
        self.providers.iter().find(|p| p.id() == id).cloned()
    }

    /// Whether any provider is set up.
    pub fn configured(&self) -> bool {
        !self.providers.is_empty()
    }

    /// `Unavailable`, `Quota` and `Auth` (provider-wide faults) fall through
    /// to the next provider; `InvalidRecipient` and `Other` stop; the first
    /// Ok id wins.
    pub async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError> {
        let mut last = CapabilityError::Unavailable("no messenger provider configured".into());
        for p in &self.providers {
            match p.send(chat_id, text).await {
                Ok(id) => return Ok(id),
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

    /// Updates from the first provider only: update ids are per provider, so
    /// they don't fail over.
    pub async fn updates(&self, offset: i64) -> Result<Vec<Update>, CapabilityError> {
        match self.providers.first() {
            Some(p) => p.updates(offset).await,
            None => Err(CapabilityError::Unavailable(
                "no messenger provider configured".into(),
            )),
        }
    }
}

/// Test double. Chat ids must be non-zero integers (`"0"` never exists);
/// `down` makes every call `Unavailable` (with `fail_message`, if set).
#[derive(Default)]
pub struct FakeMessenger {
    pub sent: Mutex<Vec<(String, String)>>,
    /// Returned by `updates`, filtered by offset.
    pub inbox: Mutex<Vec<Update>>,
    pub down: AtomicBool,
    pub fail_message: Mutex<Option<String>>,
    n: AtomicUsize,
}

impl FakeMessenger {
    fn check_up(&self) -> Result<(), CapabilityError> {
        if self.down.load(Ordering::SeqCst) {
            let m = self
                .fail_message
                .lock()
                .expect("fake messenger lock")
                .clone();
            return Err(CapabilityError::Unavailable(
                m.unwrap_or_else(|| "fake messenger down".into()),
            ));
        }
        Ok(())
    }
}

#[async_trait]
impl MessengerProvider for FakeMessenger {
    fn id(&self) -> &str {
        "fake"
    }

    async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError> {
        self.check_up()?;
        if !matches!(chat_id.parse::<i64>(), Ok(n) if n != 0) {
            return Err(CapabilityError::InvalidRecipient);
        }
        self.sent
            .lock()
            .expect("fake messenger lock")
            .push((chat_id.to_owned(), text.to_owned()));
        Ok(format!(
            "fake-{}",
            self.n.fetch_add(1, Ordering::Relaxed) + 1
        ))
    }

    async fn updates(&self, offset: i64) -> Result<Vec<Update>, CapabilityError> {
        self.check_up()?;
        Ok(self
            .inbox
            .lock()
            .expect("fake messenger lock")
            .iter()
            .filter(|u| u.update_id >= offset)
            .cloned()
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::{Capabilities, contract::messenger_suite};

    struct Down;
    #[async_trait]
    impl MessengerProvider for Down {
        fn id(&self) -> &str {
            "down"
        }
        async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
            Err(CapabilityError::Unavailable("down".into()))
        }
        async fn updates(&self, _: i64) -> Result<Vec<Update>, CapabilityError> {
            Err(CapabilityError::Unavailable("down".into()))
        }
    }

    struct BadToken;
    #[async_trait]
    impl MessengerProvider for BadToken {
        fn id(&self) -> &str {
            "bad-token"
        }
        async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
            Err(CapabilityError::Other(anyhow::anyhow!("rejected token")))
        }
        async fn updates(&self, _: i64) -> Result<Vec<Update>, CapabilityError> {
            Ok(Vec::new())
        }
    }

    #[tokio::test]
    async fn fake_passes_contract() {
        let fake = FakeMessenger::default();
        for update_id in [3, 4] {
            fake.inbox.lock().unwrap().push(Update {
                update_id,
                chat_id: "777".into(),
                text: "hi".into(),
                ..Default::default()
            });
        }
        messenger_suite(&fake, "777").await;
    }

    #[tokio::test]
    async fn sender_falls_through_unavailable() {
        let fake = Arc::new(FakeMessenger::default());
        let caps = Capabilities::default()
            .with_messenger(Arc::new(Down))
            .with_messenger(fake.clone());
        assert!(caps.has("messenger"));
        assert_eq!(caps.messenger().send("777", "hi").await.unwrap(), "fake-1");
        assert_eq!(
            *fake.sent.lock().unwrap(),
            vec![("777".to_owned(), "hi".to_owned())]
        );
        // updates come from the first provider only
        assert!(matches!(
            caps.messenger().updates(0).await,
            Err(CapabilityError::Unavailable(_))
        ));
    }

    #[tokio::test]
    async fn sender_stops_on_other_and_invalid_recipient() {
        let fake = Arc::new(FakeMessenger::default());
        let caps = Capabilities::default()
            .with_messenger(Arc::new(BadToken))
            .with_messenger(fake.clone());
        let r = caps.messenger().send("777", "hi").await;
        assert!(matches!(r, Err(CapabilityError::Other(_))));
        let caps = Capabilities::default().with_messenger(fake.clone());
        let r = caps.messenger().send("0", "hi").await;
        assert!(matches!(r, Err(CapabilityError::InvalidRecipient)));
        assert!(fake.sent.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn no_provider_is_unavailable() {
        let caps = Capabilities::new(["messenger"]);
        assert!(!caps.has("messenger"));
        let r = caps.messenger().send("777", "hi").await;
        assert!(matches!(r, Err(CapabilityError::Unavailable(_))));
    }
}
