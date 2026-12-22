//! Messenger v2: who may be written to, the reply window, templates, and no fallback to another
//! messenger.

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use karb_core::capability::messenger::{Media, MediaKind, Message, Template};
use karb_core::capability::{CapabilityError, MessengerProvider, MessengerSender, Update};
use karb_core::clock::FixedClock;
use karb_core::conversation::{self, SendError};
use karb_core::{db, retention};
use std::sync::{Arc, Mutex};

fn t0() -> DateTime<Utc> {
    "2026-12-22T12:00:00Z".parse().unwrap()
}

/// A messenger with the two network rules, recording what reaches it.
struct Rules {
    id: &'static str,
    opt_in: bool,
    window: Option<u32>,
    templates: bool,
    down: bool,
    sent: Mutex<Vec<Message>>,
}

fn rules(id: &'static str, opt_in: bool, window: Option<u32>) -> Arc<Rules> {
    Arc::new(Rules {
        id,
        opt_in,
        window,
        templates: window.is_some(),
        down: false,
        sent: Mutex::default(),
    })
}

#[async_trait]
impl MessengerProvider for Rules {
    fn id(&self) -> &str {
        self.id
    }
    async fn send(&self, _: &str, text: &str) -> Result<String, CapabilityError> {
        if self.down {
            return Err(CapabilityError::Unavailable("down".into()));
        }
        self.sent.lock().unwrap().push(Message::text(text));
        Ok("m1".into())
    }
    async fn updates(&self, _: i64) -> Result<Vec<Update>, CapabilityError> {
        Ok(Vec::new())
    }
    async fn send_message(&self, to: &str, m: &Message) -> Result<String, CapabilityError> {
        if m.template.is_some() && !self.templates {
            return Err(CapabilityError::Other(anyhow::anyhow!("no templates here")));
        }
        if m.template.is_none() && m.media.is_none() {
            return self.send(to, &m.text).await;
        }
        self.sent.lock().unwrap().push(m.clone());
        Ok("m2".into())
    }
    fn requires_opt_in(&self) -> bool {
        self.opt_in
    }
    fn reply_window_hours(&self) -> Option<u32> {
        self.window
    }
}

async fn pool() -> (tempfile::TempDir, sqlx::SqlitePool) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    (dir, pool)
}

fn sender(ps: &[&Arc<Rules>]) -> MessengerSender {
    MessengerSender::new(
        ps.iter()
            .map(|p| (*p).clone() as Arc<dyn MessengerProvider>)
            .collect(),
    )
}

async fn heard(pool: &sqlx::SqlitePool, provider: &str, chat: &str, at: DateTime<Utc>) {
    let mut tx = pool.begin().await.unwrap();
    conversation::record_inbound(&mut tx, provider, chat, "u1", "message", at)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

fn hello() -> Message {
    Message::text("hello")
}

fn template() -> Message {
    Message {
        template: Some(Template {
            name: "order_ready".into(),
            params: vec!["A12".into()],
        }),
        ..hello()
    }
}

#[tokio::test]
async fn a_messenger_that_needs_an_opt_in_writes_to_no_stranger() {
    let (_d, pool) = pool().await;
    let tg = rules("tg", true, None);
    let s = sender(&[&tg]);
    let r = conversation::send(&pool, &s, "tg", "42", &hello(), t0()).await;
    assert!(matches!(r, Err(SendError::NotOptedIn)));
    assert!(tg.sent.lock().unwrap().is_empty(), "nothing left");
    heard(&pool, "tg", "42", t0()).await;
    assert!(
        conversation::send(&pool, &s, "tg", "42", &hello(), t0())
            .await
            .is_ok()
    );
    assert_eq!(tg.sent.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn a_withdrawal_stops_sends_and_only_an_explicit_opt_in_undoes_it() {
    let (_d, pool) = pool().await;
    let tg = rules("tg", true, None);
    let s = sender(&[&tg]);
    heard(&pool, "tg", "42", t0()).await;
    assert!(conversation::revoke(&pool, "tg", "42", t0()).await.unwrap());
    assert!(
        !conversation::revoke(&pool, "tg", "nobody", t0())
            .await
            .unwrap()
    );
    assert!(matches!(
        conversation::send(&pool, &s, "tg", "42", &hello(), t0()).await,
        Err(SendError::NotOptedIn)
    ));
    // Another message from the person is not consent to be written to again.
    heard(&pool, "tg", "42", t0() + Duration::hours(1)).await;
    assert!(matches!(
        conversation::send(&pool, &s, "tg", "42", &hello(), t0()).await,
        Err(SendError::NotOptedIn)
    ));
    let mut tx = pool.begin().await.unwrap();
    conversation::opt_in(
        &mut tx,
        "tg",
        "42",
        "u1",
        "start",
        t0() + Duration::hours(2),
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    assert!(
        conversation::send(&pool, &s, "tg", "42", &hello(), t0())
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn a_reply_window_allows_free_text_for_its_hours_and_then_wants_a_template() {
    let (_d, pool) = pool().await;
    let wa = rules("wa", true, Some(24));
    let s = sender(&[&wa]);
    heard(&pool, "wa", "42", t0()).await;
    let inside = t0() + Duration::hours(23);
    assert!(
        conversation::send(&pool, &s, "wa", "42", &hello(), inside)
            .await
            .is_ok()
    );
    let after = t0() + Duration::hours(25);
    assert!(matches!(
        conversation::send(&pool, &s, "wa", "42", &hello(), after).await,
        Err(SendError::NeedsTemplate)
    ));
    assert!(
        conversation::send(&pool, &s, "wa", "42", &template(), after)
            .await
            .is_ok()
    );
    {
        let sent = wa.sent.lock().unwrap();
        assert_eq!(sent.len(), 2);
        assert_eq!(
            sent[1].template.as_ref().unwrap().name,
            "order_ready",
            "the template reached the provider"
        );
    }
    // A new message from the person reopens the window.
    heard(&pool, "wa", "42", after).await;
    assert!(
        conversation::send(&pool, &s, "wa", "42", &hello(), after + Duration::hours(1))
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn a_chat_that_never_wrote_cannot_be_opted_in_by_a_template_where_opt_in_is_required() {
    let (_d, pool) = pool().await;
    let wa = rules("wa", true, Some(24));
    let s = sender(&[&wa]);
    assert!(matches!(
        conversation::send(&pool, &s, "wa", "99", &template(), t0()).await,
        Err(SendError::NotOptedIn)
    ));
    assert!(wa.sent.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_messenger_with_no_rules_sends_freely_and_refuses_what_it_cannot_send() {
    let (_d, pool) = pool().await;
    let plain = rules("bale", false, None);
    let s = sender(&[&plain]);
    assert!(
        conversation::send(&pool, &s, "bale", "7", &hello(), t0())
            .await
            .is_ok()
    );
    let media = Message {
        media: Some(Media {
            kind: MediaKind::Image,
            reference: "r".into(),
            caption: String::new(),
        }),
        ..hello()
    };
    assert!(
        conversation::send(&pool, &s, "bale", "7", &media, t0())
            .await
            .is_ok(),
        "this double takes media"
    );
    // The trait's own default: plain text only, a template is refused and nothing is sent.
    struct Bare;
    #[async_trait]
    impl MessengerProvider for Bare {
        fn id(&self) -> &str {
            "bare"
        }
        async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
            Ok("ok".into())
        }
        async fn updates(&self, _: i64) -> Result<Vec<Update>, CapabilityError> {
            Ok(Vec::new())
        }
    }
    assert!(Bare.send_message("1", &hello()).await.is_ok());
    assert!(Bare.send_message("1", &template()).await.is_err());
}

#[tokio::test]
async fn a_send_goes_to_the_named_messenger_and_never_falls_back_to_another() {
    let (_d, pool) = pool().await;
    let mut first = Rules {
        id: "first",
        opt_in: false,
        window: None,
        templates: false,
        down: true,
        sent: Mutex::default(),
    };
    first.down = true;
    let first = Arc::new(first);
    let second = rules("second", false, None);
    let s = sender(&[&first, &second]);
    let r = conversation::send(&pool, &s, "first", "7", &hello(), t0()).await;
    assert!(matches!(
        r,
        Err(SendError::Provider(CapabilityError::Unavailable(_)))
    ));
    assert!(
        second.sent.lock().unwrap().is_empty(),
        "the other messenger was not tried"
    );
    assert!(matches!(
        conversation::send(&pool, &s, "nosuch", "7", &hello(), t0()).await,
        Err(SendError::NoProvider)
    ));
}

#[tokio::test]
async fn rows_a_year_past_the_last_message_are_swept() {
    let (_d, pool) = pool().await;
    heard(&pool, "tg", "old", t0() - Duration::days(366)).await;
    heard(&pool, "tg", "new", t0() - Duration::days(364)).await;
    let report = retention::sweep(&pool, &[], Arc::new(FixedClock(t0())))
        .await
        .unwrap();
    assert_eq!(report.conversations, 1);
    let left: Vec<String> = sqlx::query_scalar("SELECT chat_id FROM messenger_optin")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(left, ["new"]);
}
