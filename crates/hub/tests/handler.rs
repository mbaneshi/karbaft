use karb_core::capability::{FakeMessenger, MessengerSender, Update};
use karb_hub::handler::{UserLimiter, Verdict, handle};
use karb_hub::site::{Chat, FakeSite, RedeemCall, Redeemed, SiteError};
use karb_hub::store::{State, Store};
use karb_hub::texts;
use std::io::Write;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const USER: &str = "4242";
const FUTURE: &str = "2999-01-01T00:00:00Z";

struct H {
    _dir: tempfile::TempDir,
    store: Store,
    site: FakeSite,
    fake: Arc<FakeMessenger>,
    out: MessengerSender,
    limiter: UserLimiter,
    sites: Vec<String>,
    allowed: Vec<String>,
}

fn upd(id: i64, from: &str, chat: &str, chat_type: &str, text: &str) -> Update {
    Update {
        update_id: id,
        chat_id: chat.into(),
        text: text.into(),
        from_id: from.into(),
        message_id: format!("m{id}"),
        chat_type: chat_type.into(),
    }
}

impl H {
    async fn new() -> H {
        logs();
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("hub.db")).await.unwrap();
        let fake = Arc::new(FakeMessenger::default());
        let out = MessengerSender::new(vec![fake.clone()]);
        H {
            _dir: dir,
            store,
            site: FakeSite::new(),
            fake,
            out,
            limiter: UserLimiter::new(10),
            sites: vec!["main".into(), "shop".into()],
            allowed: Vec::new(),
        }
    }

    /// Records the update the way the poll loop does, then handles it.
    async fn deliver(&self, u: Update) {
        self.store
            .set_offset_and_record(std::slice::from_ref(&u))
            .await
            .unwrap();
        handle(
            &self.store,
            &self.site,
            &self.out,
            &self.limiter,
            &self.sites,
            &self.allowed,
            u,
        )
        .await
        .unwrap();
    }

    async fn say_as(&self, id: i64, user: &str, text: &str) {
        self.deliver(upd(id, user, user, "private", text)).await;
    }

    async fn say(&self, id: i64, text: &str) {
        self.say_as(id, USER, text).await;
    }

    fn sent(&self) -> Vec<String> {
        self.fake
            .sent
            .lock()
            .unwrap()
            .iter()
            .map(|(_, t)| t.clone())
            .collect()
    }

    fn clear(&self) {
        self.fake.sent.lock().unwrap().clear();
    }

    async fn link(&self, user: &str, site: &str) -> String {
        self.store
            .upsert_link(user, site, &format!("tok-{site}"), FUTURE)
            .await
            .unwrap()
            .id
    }

    async fn state(&self, id: i64) -> State {
        self.store.state(id).await.unwrap().unwrap()
    }
}

fn chat_ok(reply: &str, conv: &str) -> Result<Chat, SiteError> {
    Ok(Chat {
        reply: reply.into(),
        conversation_id: conv.into(),
        changeset_id: None,
        review_url: None,
    })
}

#[tokio::test]
async fn link_pattern_redeems_and_confirms() {
    let h = H::new().await;
    h.say(1, "  main-123456 ").await;
    assert_eq!(
        h.site.redeem_calls(),
        vec![RedeemCall {
            site_id: "main".into(),
            code: "main-123456".into(),
            external_ref: format!("bale:{USER}"),
        }]
    );
    let links = h.store.links_of(USER).await.unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].site_id, "main");
    assert_eq!(links[0].token, "fake-token-1");
    assert_eq!(
        h.store.selected(USER).await.unwrap().unwrap().id,
        links[0].id
    );
    assert_eq!(h.sent(), vec![texts::linked("main")]);
    assert_eq!(h.state(1).await, State::Done);
    assert!(h.site.chat_calls().is_empty());

    // deep-link payload, with a bot-name suffix on the command
    h.clear();
    h.say(2, "/start@SomeBot shop-654321").await;
    assert_eq!(h.site.redeem_calls().len(), 2);
    assert_eq!(h.site.redeem_calls()[1].site_id, "shop");
    assert_eq!(h.site.redeem_calls()[1].code, "shop-654321");
    assert_eq!(h.sent(), vec![texts::linked("shop")]);
    let selected = h.store.selected(USER).await.unwrap().unwrap();
    assert_eq!(selected.site_id, "shop");
    assert!(h.site.chat_calls().is_empty());
}

#[tokio::test]
async fn invalid_code_message_and_no_link() {
    let h = H::new().await;
    h.site.push_redeem(Err(SiteError::InvalidCode));
    h.say(1, "main-000000").await;
    assert_eq!(h.site.redeem_calls().len(), 1);
    assert_eq!(h.sent(), vec![texts::site_error(SiteError::InvalidCode)]);
    assert!(h.store.links_of(USER).await.unwrap().is_empty());
    assert_eq!(h.state(1).await, State::Done);

    // an unconfigured site never reaches any site
    h.clear();
    h.say(2, "nope-123456").await;
    assert_eq!(h.site.redeem_calls().len(), 1);
    assert_eq!(h.sent(), vec![texts::site_error(SiteError::InvalidCode)]);

    // a redeem that answers with a malformed expiry links nothing
    h.clear();
    h.site.push_redeem(Ok(karb_hub::site::Redeemed {
        token: "t".into(),
        link_id: "l".into(),
        expires_at: "tomorrow".into(),
    }));
    h.say(3, "main-111111").await;
    assert!(h.store.links_of(USER).await.unwrap().is_empty());
    assert_eq!(h.sent(), vec![texts::site_error(SiteError::Other)]);
    assert!(h.site.chat_calls().is_empty());
}

#[tokio::test]
async fn plain_text_without_link_asks_to_link() {
    let h = H::new().await;
    h.say(1, "سلام").await;
    assert_eq!(h.sent(), vec![texts::NOT_LINKED.to_string()]);
    assert!(h.site.chat_calls().is_empty());
    assert!(h.site.redeem_calls().is_empty());
    assert_eq!(h.state(1).await, State::Done);
}

#[tokio::test]
async fn two_links_require_use_command() {
    let h = H::new().await;
    h.link(USER, "main").await;
    h.link(USER, "shop").await;
    let ids = ["main".to_string(), "shop".to_string()];

    h.say(1, "hello").await;
    assert_eq!(h.sent(), vec![texts::choose_site(&ids)]);
    assert!(h.site.chat_calls().is_empty());

    h.clear();
    h.say(2, "/sites").await;
    assert_eq!(h.sent(), vec![texts::sites_list(&ids, None)]);

    h.clear();
    h.say(3, "/use 3").await;
    h.say(4, "/use x").await;
    h.say(5, "/use 0").await;
    assert_eq!(h.sent(), vec![texts::USE_BAD_INDEX.to_string(); 3]);
    assert!(h.store.selected(USER).await.unwrap().is_none());
    assert!(h.site.chat_calls().is_empty());

    h.clear();
    h.say(6, "/use 2").await;
    assert_eq!(h.sent(), vec![texts::using("shop")]);
    h.clear();
    h.say(7, "/sites").await;
    assert_eq!(h.sent(), vec![texts::sites_list(&ids, Some(1))]);
    assert!(h.site.chat_calls().is_empty());

    h.clear();
    h.say(8, "hello").await;
    let calls = h.site.chat_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].site_id, "shop");
    assert_eq!(calls[0].token, "tok-shop");
    assert_eq!(h.sent(), vec!["reply".to_string()]);
}

#[tokio::test]
async fn chat_sends_turn_ref_bale_update_id_and_stores_conversation() {
    let h = H::new().await;
    let link = h.link(USER, "main").await;
    h.site.push_chat(chat_ok("answer", "c-1"));
    h.say(41, "hi").await;
    let calls = h.site.chat_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].site_id, "main");
    assert_eq!(calls[0].token, "tok-main");
    assert_eq!(calls[0].turn_ref, "bale:41");
    assert_eq!(calls[0].conversation_id, None);
    assert_eq!(calls[0].text, "hi");
    assert_eq!(h.sent(), vec!["answer".to_string()]);
    assert_eq!(
        h.store.conversation(&link).await.unwrap().as_deref(),
        Some("c-1")
    );
    assert_eq!(h.state(41).await, State::Done);
    let rows = h.store.recover_interrupted().await.unwrap();
    assert!(rows.is_empty());

    h.site.push_chat(chat_ok("again", "c-1"));
    h.say(42, "more").await;
    let calls = h.site.chat_calls();
    assert_eq!(calls[1].turn_ref, "bale:42");
    assert_eq!(calls[1].conversation_id.as_deref(), Some("c-1"));

    // user text is capped at 2000 characters (not bytes)
    let long = "ج".repeat(2500);
    h.say(43, &long).await;
    let calls = h.site.chat_calls();
    assert_eq!(calls[2].text.chars().count(), 2000);
    assert!(long.starts_with(&calls[2].text));
}

#[tokio::test]
async fn reply_with_changeset_mentions_review_url() {
    let h = H::new().await;
    h.link(USER, "main").await;
    let url = "https://example.test/review/cs1";
    h.site.push_chat(Ok(Chat {
        reply: "ok".into(),
        conversation_id: "c".into(),
        changeset_id: Some("cs1".into()),
        review_url: Some(url.into()),
    }));
    h.say(1, "change the title").await;
    let sent = h.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0], "ok");
    assert_eq!(sent[1], texts::changeset_proposed(Some(url)));
    assert!(sent[1].contains(url));

    // no URL, or one that is not http(s): the fixed line only
    for bad in [None, Some("javascript:alert(1)")] {
        h.clear();
        h.site.push_chat(Ok(Chat {
            reply: "ok".into(),
            conversation_id: "c".into(),
            changeset_id: Some("cs2".into()),
            review_url: bad.map(str::to_owned),
        }));
        h.say(2 + bad.is_some() as i64, "again").await;
        assert_eq!(
            h.sent(),
            vec!["ok".to_string(), texts::changeset_proposed(None)]
        );
    }
}

/// #172: the assistant's Markdown reaches Bale as plain text, with no stray
/// `*`; the hub's own lines are not touched.
#[tokio::test]
async fn a_markdown_reply_is_sent_as_plain_text() {
    let h = H::new().await;
    h.link(USER, "main").await;
    h.site.push_chat(chat_ok(
        "**سلام!** این کارها را می‌توانم:\n\n* پیشنهاد *تغییر* صفحه\n* خواندن `متن` سایت",
        "c",
    ));
    h.say(1, "چه کاری می‌توانی؟").await;
    assert_eq!(
        h.sent(),
        vec!["سلام! این کارها را می‌توانم:\n\n• پیشنهاد تغییر صفحه\n• خواندن متن سایت".to_string()]
    );
}

#[tokio::test]
async fn long_reply_is_split_at_4096() {
    let h = H::new().await;
    h.link(USER, "main").await;
    let reply = "ب".repeat(5000);
    h.site.push_chat(chat_ok(&reply, "c"));
    h.say(1, "write a lot").await;
    let sent = h.sent();
    assert_eq!(sent.len(), 2);
    assert!(sent.iter().all(|s| s.chars().count() <= 4096));
    assert_eq!(sent[0].chars().count(), 4096);
    assert_eq!(sent.concat(), reply);

    // a newline inside the window is preferred as the cut
    h.clear();
    let reply = format!("{}\n{}", "a".repeat(3000), "b".repeat(3000));
    h.site.push_chat(chat_ok(&reply, "c"));
    h.say(2, "again").await;
    let sent = h.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0], format!("{}\n", "a".repeat(3000)));
    assert_eq!(sent[1], "b".repeat(3000));
}

#[tokio::test]
async fn group_and_non_text_updates_are_ignored_but_consumed() {
    let h = H::new().await;
    h.link(USER, "main").await;
    let ignored = [
        upd(1, USER, "-100123", "group", "hello"),
        upd(2, USER, "-100456", "channel", "hello"),
        upd(3, USER, USER, "private", ""),
        upd(4, USER, USER, "private", "   "),
        upd(5, "", USER, "private", "hello"),
        upd(6, USER, "-100123", "group", "main-123456"),
        upd(7, USER, "-100123", "supergroup", "/unlink"),
    ];
    for u in ignored {
        h.deliver(u).await;
    }
    for id in 1..=7 {
        assert_eq!(h.state(id).await, State::Ignored, "update {id}");
    }
    assert_eq!(h.store.offset().await.unwrap(), 8);
    assert!(h.sent().is_empty());
    assert!(h.site.chat_calls().is_empty());
    assert!(h.site.redeem_calls().is_empty());
    assert_eq!(h.store.links_of(USER).await.unwrap().len(), 1);
}

#[tokio::test]
async fn message_from_other_sender_in_private_chat_is_ignored() {
    let h = H::new().await;
    h.link(USER, "main").await;
    h.deliver(upd(1, "5555", USER, "private", "hello")).await;
    h.deliver(upd(2, USER, "5555", "private", "hello")).await;
    assert_eq!(h.state(1).await, State::Ignored);
    assert_eq!(h.state(2).await, State::Ignored);
    assert!(h.sent().is_empty());
    assert!(h.site.chat_calls().is_empty());
}

#[tokio::test]
async fn each_site_error_has_its_own_fixed_message() {
    let h = H::new().await;
    let all = [
        SiteError::InvalidCode,
        SiteError::LinkRevoked,
        SiteError::Forbidden,
        SiteError::WalletRequired,
        SiteError::TurnInProgress,
        SiteError::InsufficientFunds,
        SiteError::RateLimited,
        SiteError::Unavailable,
        SiteError::ConversationNotFound,
        SiteError::AiOff,
        SiteError::NoLocalModel,
        SiteError::Paused,
        SiteError::Other,
    ];
    let mut got = Vec::new();
    for (i, e) in all.iter().enumerate() {
        let user = format!("{}", 100 + i);
        h.link(&user, "main").await;
        h.site.push_chat(Err(*e));
        h.clear();
        h.say_as(i as i64 + 1, &user, "hello").await;
        let sent = h.sent();
        assert_eq!(sent, vec![texts::site_error(*e)], "{e:?}");
        assert_eq!(h.state(i as i64 + 1).await, State::Done);
        got.push(sent[0].clone());
    }
    for i in 0..got.len() {
        for j in i + 1..got.len() {
            assert_ne!(got[i], got[j], "{:?} vs {:?}", all[i], all[j]);
        }
    }
    let raw = [
        "error",
        "wallet",
        "site",
        "token",
        "conversation",
        "revoked",
        "unavailable",
        "agent.",
        "401",
        "402",
        "404",
        "409",
        "429",
        "503",
        "{",
    ];
    for (t, e) in got.iter().zip(all) {
        let lower = t.to_lowercase();
        assert!(!lower.contains(&e.to_string()), "{e:?}");
        for w in raw {
            assert!(!lower.contains(w), "{e:?} contains {w}");
        }
    }
}

#[tokio::test]
async fn revoked_link_is_deleted_locally_and_user_told_to_relink() {
    let h = H::new().await;
    let link = h.link(USER, "main").await;
    h.store.select(USER, &link).await.unwrap();
    h.store.set_conversation(&link, "c-1").await.unwrap();
    h.site.push_chat(Err(SiteError::LinkRevoked));
    h.say(1, "hello").await;
    assert_eq!(h.sent(), vec![texts::site_error(SiteError::LinkRevoked)]);
    assert!(h.store.links_of(USER).await.unwrap().is_empty());
    assert!(h.store.selected(USER).await.unwrap().is_none());
    assert_eq!(h.store.conversation(&link).await.unwrap(), None);

    h.clear();
    h.say(2, "hello again").await;
    assert_eq!(h.sent(), vec![texts::NOT_LINKED.to_string()]);
    assert_eq!(h.site.chat_calls().len(), 1);
}

#[tokio::test]
async fn conversation_not_found_clears_stored_conversation() {
    let h = H::new().await;
    let link = h.link(USER, "main").await;
    h.store.set_conversation(&link, "c-old").await.unwrap();
    h.site.push_chat(Err(SiteError::ConversationNotFound));
    h.say(1, "hello").await;
    assert_eq!(
        h.sent(),
        vec![texts::site_error(SiteError::ConversationNotFound)]
    );
    assert_eq!(h.store.conversation(&link).await.unwrap(), None);
    assert_eq!(h.store.links_of(USER).await.unwrap().len(), 1);
    h.say(2, "hello").await;
    assert_eq!(h.site.chat_calls()[1].conversation_id, None);
}

#[tokio::test]
async fn rate_limit_blocks_11th_message_per_minute() {
    let h = H::new().await;
    h.link(USER, "main").await;
    for id in 1..=10 {
        h.say(id, "hello").await;
    }
    assert_eq!(h.site.chat_calls().len(), 10);
    h.clear();
    h.say(11, "hello").await;
    assert_eq!(h.site.chat_calls().len(), 10);
    assert_eq!(h.sent(), vec![texts::RATE_LIMITED_USER.to_string()]);
    assert_eq!(h.state(11).await, State::Done);
    // commands count too and are blocked as well; the notice is sent only
    // for the first rejected message in the window, later ones are silent
    h.clear();
    h.say(12, "/help").await;
    h.say(14, "hello").await;
    assert!(h.sent().is_empty());
    assert_eq!(h.state(12).await, State::Done);
    assert_eq!(h.state(14).await, State::Done);
    assert_eq!(h.site.chat_calls().len(), 10);

    // another user is unaffected
    h.clear();
    h.say_as(13, "777", "/help").await;
    assert_eq!(h.sent(), vec![texts::HELP.to_string()]);

    // the window slides: a minute later the user may send again
    let l = UserLimiter::new(2);
    let t0 = tokio::time::Instant::now();
    let at = |s| l.check_at("u", t0 + Duration::from_secs(s));
    assert_eq!(at(0), Verdict::Allow);
    assert_eq!(at(30), Verdict::Allow);
    assert_eq!(at(59), Verdict::Notify);
    assert_eq!(at(59), Verdict::Silent);
    assert_eq!(at(60), Verdict::Allow);
    // a new limited stretch after an accepted message notifies again
    assert_eq!(at(61), Verdict::Notify);
    assert_eq!(at(62), Verdict::Silent);
    assert_eq!(at(91), Verdict::Allow);
}

#[tokio::test]
async fn unlink_deletes_local_link_only() {
    let h = H::new().await;
    h.link(USER, "main").await;
    h.say(1, "/unlink").await;
    assert_eq!(h.sent(), vec![texts::unlinked("main")]);
    assert!(h.store.links_of(USER).await.unwrap().is_empty());
    assert!(h.site.chat_calls().is_empty());
    assert!(h.site.redeem_calls().is_empty());

    h.clear();
    h.say(2, "/unlink").await;
    assert_eq!(h.sent(), vec![texts::NOT_LINKED.to_string()]);

    // two links, none selected: ask to choose, remove nothing
    h.link(USER, "main").await;
    h.link(USER, "shop").await;
    let ids = ["main".to_string(), "shop".to_string()];
    h.clear();
    h.say(3, "/unlink").await;
    assert_eq!(h.sent(), vec![texts::choose_site(&ids)]);
    assert_eq!(h.store.links_of(USER).await.unwrap().len(), 2);

    h.clear();
    h.say(4, "/use 1").await;
    h.say(5, "/unlink@SomeBot").await;
    assert_eq!(
        h.sent(),
        vec![texts::using("main"), texts::unlinked("main")]
    );
    let left = h.store.links_of(USER).await.unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].site_id, "shop");
    assert!(h.site.chat_calls().is_empty());
    assert!(h.site.redeem_calls().is_empty());
}

#[tokio::test]
async fn help_and_start_are_answered_without_a_site_call() {
    let h = H::new().await;
    h.link(USER, "main").await;
    h.say(1, "/start").await;
    h.say(2, "/help").await;
    h.say(3, "/HELP@SomeBot").await;
    h.say(4, "/whatever").await;
    assert_eq!(
        h.sent(),
        vec![
            texts::WELCOME.to_string(),
            texts::HELP.to_string(),
            texts::HELP.to_string(),
            texts::HELP.to_string(),
        ]
    );
    assert!(h.site.chat_calls().is_empty());
    assert!(h.site.redeem_calls().is_empty());
}

#[tokio::test]
async fn send_failure_does_not_fail_handle() {
    let h = H::new().await;
    h.link(USER, "main").await;
    h.fake.down.store(true, std::sync::atomic::Ordering::SeqCst);
    h.say(1, "hello").await;
    assert_eq!(h.site.chat_calls().len(), 1);
    assert_eq!(h.state(1).await, State::Done);
}

#[derive(Clone, Default)]
struct Buf(Arc<Mutex<Vec<u8>>>);

impl Write for Buf {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// One process-wide TRACE capture, installed before any test touches the
/// handler: a thread-local subscriber races with callsite interest caching
/// when tests run in parallel. Every test's logs land here, so the check
/// below covers them all.
fn logs() -> &'static Buf {
    static LOGS: OnceLock<Buf> = OnceLock::new();
    LOGS.get_or_init(|| {
        let buf = Buf::default();
        let writer = buf.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::set_global_default(subscriber).expect("one global subscriber");
        buf
    })
}

#[tokio::test]
async fn token_shaped_user_text_is_never_echoed_or_logged() {
    let h = H::new().await;
    let secret = "123456:AAbbCCddEEffGGhhIIjjKKllMMnnOOpp";
    let bearer = "Bearer xyz-secret-987";
    // no link yet: the hub must not echo it back
    h.say(1, &format!("my token is {secret} and {bearer}"))
        .await;
    // a command carrying it
    h.say(2, &format!("/use {secret}")).await;
    h.say(3, &format!("/start {secret}")).await;
    // linked: relayed to the site, never echoed by the hub
    h.link(USER, "main").await;
    h.site.push_chat(Err(SiteError::Other));
    h.say(4, &format!("{secret} {bearer}")).await;
    h.say(5, &format!("{secret} {bearer}")).await;
    // the site got the text (that is its job) ...
    assert!(h.site.chat_calls()[0].text.contains(secret));

    // ... but no chat message carries it
    for t in h.sent() {
        assert!(!t.contains("123456:AA"), "echoed: {t}");
        assert!(!t.contains("Bearer xyz"), "echoed: {t}");
    }
    let logs = String::from_utf8(logs().0.lock().unwrap().clone()).unwrap();
    assert!(logs.contains("update_id"), "the capture saw no handler log");
    for needle in [
        "123456:AA",
        "Bearer xyz",
        "xyz-secret",
        "tok-main",
        "my token",
    ] {
        assert!(!logs.contains(needle), "logged: {needle}");
    }
}

#[tokio::test]
async fn handle_acts_only_on_received_state() {
    let h = H::new().await;
    h.link(USER, "main").await;
    let u = upd(1, USER, USER, "private", "hello");
    h.deliver(u.clone()).await;
    assert_eq!(h.site.chat_calls().len(), 1);
    let sent = h.sent().len();
    // A second call for the same (now done) update does nothing.
    handle(
        &h.store, &h.site, &h.out, &h.limiter, &h.sites, &h.allowed, u,
    )
    .await
    .unwrap();
    assert_eq!(h.site.chat_calls().len(), 1);
    assert_eq!(h.sent().len(), sent);
}

#[tokio::test]
async fn redeem_already_expired_is_treated_as_malformed() {
    let h = H::new().await;
    h.site.push_redeem(Ok(Redeemed {
        token: "tok".into(),
        link_id: "l".into(),
        expires_at: "2000-01-01T00:00:00Z".into(),
    }));
    h.say(1, "main-123456").await;
    assert_eq!(h.sent(), vec![texts::site_error(SiteError::Other)]);
    assert!(h.store.links_of(USER).await.unwrap().is_empty());
}

#[tokio::test]
async fn persian_and_arabic_digit_codes_redeem_with_ascii_digits() {
    let h = H::new().await;
    h.say(1, "main-۱۲۳۴۵۶").await;
    h.say(2, "/start shop-٦٥٤٣٢١").await;
    let calls = h.site.redeem_calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(
        (calls[0].site_id.as_str(), calls[0].code.as_str()),
        ("main", "main-123456")
    );
    assert_eq!(
        (calls[1].site_id.as_str(), calls[1].code.as_str()),
        ("shop", "shop-654321")
    );
    assert_eq!(h.sent(), vec![texts::linked("main"), texts::linked("shop")]);
    assert!(h.site.chat_calls().is_empty());
}

#[tokio::test]
async fn code_wrapped_in_bidi_controls_redeems() {
    let h = H::new().await;
    h.say(1, "\u{200F}main-123456\u{200F}").await;
    h.say(2, "\u{2067}\u{200C}shop-۶۵۴۳۲۱\u{200D}\u{2069}")
        .await;
    let calls = h.site.redeem_calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].code, "main-123456");
    assert_eq!(calls[1].site_id, "shop");
    assert_eq!(calls[1].code, "shop-654321");
    assert!(h.site.chat_calls().is_empty());
}

#[tokio::test]
async fn use_accepts_persian_digits_and_relay_keeps_original_text() {
    let h = H::new().await;
    h.link(USER, "main").await;
    h.link(USER, "shop").await;
    h.say(1, "/use ۲").await;
    assert_eq!(h.sent(), vec![texts::using("shop")]);
    h.say(2, "\u{200F}سفارش ۱۲۳ را ببین").await;
    let calls = h.site.chat_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].site_id, "shop");
    assert_eq!(calls[0].text, "\u{200F}سفارش ۱۲۳ را ببین");
}

#[tokio::test]
async fn selection_lost_to_site_revoke_asks_to_choose() {
    let h = H::new().await;
    h.link(USER, "main").await;
    h.link(USER, "shop").await;
    h.say(1, "/use 1").await;
    h.site.push_chat(Err(SiteError::LinkRevoked));
    h.say(2, "hello").await;
    assert_eq!(h.site.chat_calls().len(), 1);
    h.clear();
    h.say(3, "hello again").await;
    assert_eq!(
        h.site.chat_calls().len(),
        1,
        "never routed to the other link"
    );
    assert_eq!(h.sent(), vec![texts::choose_site(&["shop".to_string()])]);
    // choosing again routes
    h.say(4, "/use 1").await;
    h.say(5, "now").await;
    let calls = h.site.chat_calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1].site_id, "shop");
}

/// The site slides a link's expiry on use, so the expiry stored at redeem
/// is stale: the hub still routes to the link and lets the site decide.
#[tokio::test]
async fn link_past_stored_expiry_is_still_used() {
    let h = H::new().await;
    let main = h
        .store
        .upsert_link(USER, "main", "tok-main", "2000-01-01T00:00:00Z")
        .await
        .unwrap()
        .id;
    h.link(USER, "shop").await;
    h.store.select(USER, &main).await.unwrap();
    h.say(1, "hello").await;
    let calls = h.site.chat_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].site_id, "main");
    assert_eq!(calls[0].token, "tok-main");
    assert_eq!(h.sent(), vec!["reply".to_string()]);
}

/// When the site says the link is dead (expired after 30 idle days, or
/// revoked), the hub drops it and tells the user to relink.
#[tokio::test]
async fn link_the_site_reports_dead_is_dropped_and_user_told_to_relink() {
    let h = H::new().await;
    let main = h
        .store
        .upsert_link(USER, "main", "tok-main", "2000-01-01T00:00:00Z")
        .await
        .unwrap()
        .id;
    h.site.push_chat(Err(SiteError::LinkRevoked));
    h.say(1, "hello").await;
    assert_eq!(h.site.chat_calls().len(), 1);
    assert_eq!(h.sent(), vec![texts::site_error(SiteError::LinkRevoked)]);
    assert!(h.store.link_for(USER, "main").await.unwrap().is_none());
    assert_eq!(h.store.conversation(&main).await.unwrap(), None);
}

#[tokio::test]
async fn unlink_of_selected_then_single_remaining_link_routes() {
    let h = H::new().await;
    h.link(USER, "main").await;
    h.link(USER, "shop").await;
    h.say(1, "/use 1").await;
    h.say(2, "/unlink").await;
    assert!(h.store.selection_of(USER).await.unwrap().is_none());
    h.say(3, "hello").await;
    let calls = h.site.chat_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].site_id, "shop");
}

#[tokio::test]
async fn links_to_unconfigured_sites_are_absent() {
    let h = H::new().await;
    h.link(USER, "gone").await;
    h.say(1, "hello").await;
    assert_eq!(h.sent(), vec![texts::NOT_LINKED.to_string()]);
    h.clear();
    h.say(2, "/sites").await;
    assert_eq!(h.sent(), vec![texts::NOT_LINKED.to_string()]);

    // one configured link besides it: the one-link rule ignores "gone"
    h.link(USER, "main").await;
    h.clear();
    h.say(3, "/sites").await;
    assert_eq!(
        h.sent(),
        vec![texts::sites_list(&["main".to_string()], None)]
    );
    h.say(4, "hello").await;
    let calls = h.site.chat_calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].site_id, "main");

    // a selection of the unconfigured link is a lost selection
    let gone = h.store.link_for(USER, "gone").await.unwrap().unwrap();
    h.store.select(USER, &gone.id).await.unwrap();
    h.clear();
    h.say(5, "hello").await;
    assert_eq!(h.site.chat_calls().len(), 1);
    assert_eq!(h.sent(), vec![texts::choose_site(&["main".to_string()])]);
}

#[tokio::test]
async fn use_switching_keeps_each_conversation_with_its_site() {
    let h = H::new().await;
    let a = h.link(USER, "main").await;
    let b = h.link(USER, "shop").await;
    h.store.set_conversation(&a, "conv-a").await.unwrap();
    h.store.set_conversation(&b, "conv-b").await.unwrap();
    h.site.push_chat(chat_ok("ra", "conv-a"));
    h.site.push_chat(chat_ok("rb", "conv-b"));
    h.site.push_chat(chat_ok("ra2", "conv-a"));
    h.say(1, "/use 1").await;
    h.say(2, "to a").await;
    h.say(3, "/use 2").await;
    h.say(4, "to b").await;
    h.say(5, "/use 1").await;
    h.say(6, "to a again").await;
    let calls = h.site.chat_calls();
    let got: Vec<(&str, Option<&str>)> = calls
        .iter()
        .map(|c| (c.site_id.as_str(), c.conversation_id.as_deref()))
        .collect();
    assert_eq!(
        got,
        vec![
            ("main", Some("conv-a")),
            ("shop", Some("conv-b")),
            ("main", Some("conv-a")),
        ]
    );
    assert_eq!(calls[0].token, "tok-main");
    assert_eq!(calls[1].token, "tok-shop");
}

#[tokio::test]
async fn loopback_review_url_is_not_shown() {
    let h = H::new().await;
    h.link(USER, "main").await;
    let bad = [
        "http://127.0.0.1:8080/review/1",
        "http://127.9.9.9/review/1",
        "http://localhost/review/1",
        "http://LOCALHOST./review/1",
        "http://app.localhost/review/1",
        "http://[::1]/review/1",
        "http://[::]/review/1",
        "http://[::ffff:127.0.0.1]/review/1",
        "http://0.0.0.0/review/1",
    ];
    for (i, url) in bad.iter().enumerate() {
        h.clear();
        h.site.push_chat(Ok(Chat {
            reply: "ok".into(),
            conversation_id: "c".into(),
            changeset_id: Some("cs".into()),
            review_url: Some((*url).into()),
        }));
        h.say(i as i64 + 1, "change it").await;
        assert_eq!(
            h.sent(),
            vec!["ok".to_string(), texts::changeset_proposed(None)],
            "{url}"
        );
    }
}

#[tokio::test]
async fn allowlist_lets_the_owner_through_unchanged() {
    let mut h = H::new().await;
    h.allowed = vec!["1".into(), USER.into()];
    h.say(1, "main-123456").await;
    assert_eq!(h.site.redeem_calls().len(), 1);
    assert_eq!(h.sent(), vec![texts::linked("main")]);
    h.clear();
    h.say(2, "hello").await;
    assert_eq!(h.site.chat_calls().len(), 1);
    assert_eq!(h.state(2).await, State::Done);
    assert!(!h.sent().contains(&texts::PRIVATE_BOT.to_string()));
}

#[tokio::test]
async fn allowlist_turns_strangers_away_without_any_site_call() {
    let mut h = H::new().await;
    h.allowed = vec![USER.into()];
    let stranger = "999";
    // even a stranger who somehow holds a link is never relayed
    h.link(stranger, "main").await;
    for (id, text) in [
        (1, "main-123456"),
        (2, "/start main-654321"),
        (3, "/sites"),
        (4, "/use 1"),
        (5, "/unlink"),
        (6, "a private secret note"),
    ] {
        h.say_as(id, stranger, text).await;
        assert_eq!(h.state(id).await, State::Done);
    }
    assert!(h.site.redeem_calls().is_empty());
    assert!(h.site.chat_calls().is_empty());
    assert_eq!(h.sent(), vec![texts::PRIVATE_BOT.to_string(); 6]);
    // the stranger's link and selection are untouched (no /use, no /unlink)
    assert_eq!(h.store.links_of(stranger).await.unwrap().len(), 1);
    assert!(h.store.selected(stranger).await.unwrap().is_none());
    assert!(h.store.links_of(USER).await.unwrap().is_empty());

    // a flood: the limiter still applies, one limit notice, then silence
    h.clear();
    for id in 7..=20 {
        h.say_as(id, stranger, "spam").await;
    }
    let sent = h.sent();
    assert_eq!(
        sent.iter().filter(|t| **t == texts::PRIVATE_BOT).count(),
        4,
        "10 per minute, 6 already used"
    );
    assert_eq!(
        sent.iter()
            .filter(|t| **t == texts::RATE_LIMITED_USER)
            .count(),
        1
    );
    assert_eq!(sent.len(), 5);
    assert!(h.site.chat_calls().is_empty());

    // neither the allowlist nor the stranger's text reaches a log line
    let logs = String::from_utf8(logs().0.lock().unwrap().clone()).unwrap();
    assert!(!logs.contains("a private secret note"));
    assert!(!logs.contains("spam"));
}

#[tokio::test]
async fn empty_allowlist_answers_everyone() {
    let h = H::new().await;
    assert!(h.allowed.is_empty());
    h.say_as(1, "31337", "main-123456").await;
    assert_eq!(h.site.redeem_calls().len(), 1);
    assert_eq!(h.sent(), vec![texts::linked("main")]);
}
