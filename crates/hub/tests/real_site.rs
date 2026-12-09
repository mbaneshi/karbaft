//! End to end against the REAL site routes: the server's router is served on
//! a loopback port and the hub drives it through `HttpSite`, its real
//! `handle`, a temp `Store` and a fake Bale messenger. The model is the
//! server's `FakeAi`. Server-side behaviour itself is covered by the
//! server's own `bot_api` tests; these check that the two sides agree.

#[path = "../../server/tests/bot_common/mod.rs"]
mod bot_common;

use axum::http::StatusCode;
use bot_common::{Call, T, fund, issue, model_calls, script_set_block, send, setup_with};
use ground_core::capability::{FakeMessenger, MessengerSender, Update};
use ground_hub::config::SiteEntry;
use ground_hub::handler::{UserLimiter, handle};
use ground_hub::site::{HttpSite, SiteApi, SiteError};
use ground_hub::store::{State, Store};
use ground_hub::texts;
use std::sync::Arc;
use std::time::Duration;

const USER: &str = "4242";

/// One real site served on `127.0.0.1:0`. Its public `base_url` is a
/// reserved example domain whose first label is the prefix, and the prefix
/// is also set explicitly, as the deploy notes recommend.
struct Site {
    t: T,
    entry: SiteEntry,
    _server: tokio::task::JoinHandle<()>,
}

async fn site(prefix: &str) -> Site {
    let public = format!("https://{prefix}.example.com/");
    let p = prefix.to_owned();
    let t = setup_with(move |c| {
        c.base_url = public.parse().unwrap();
        c.bot.site_prefix = Some(p);
    })
    .await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = t.app.clone();
    let server = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .unwrap();
    });
    Site {
        t,
        entry: SiteEntry {
            id: prefix.into(),
            base_url: format!("http://{addr}/").parse().unwrap(),
        },
        _server: server,
    }
}

struct Hub {
    _dir: tempfile::TempDir,
    store: Store,
    http: HttpSite,
    fake: Arc<FakeMessenger>,
    out: MessengerSender,
    limiter: UserLimiter,
    sites: Vec<String>,
}

impl Hub {
    async fn new(sites: &[&Site]) -> Hub {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(&dir.path().join("hub.db")).await.unwrap();
        let entries: Vec<SiteEntry> = sites.iter().map(|s| s.entry.clone()).collect();
        let fake = Arc::new(FakeMessenger::default());
        Hub {
            _dir: dir,
            store,
            http: HttpSite::new(&entries, Duration::from_secs(30)),
            out: MessengerSender::new(vec![fake.clone()]),
            fake,
            limiter: UserLimiter::new(100),
            sites: entries.into_iter().map(|e| e.id).collect(),
        }
    }

    /// Records the update the way the poll loop does, then handles it.
    async fn deliver(&self, u: &Update) {
        self.store
            .set_offset_and_record(std::slice::from_ref(u))
            .await
            .unwrap();
        self.handle(u).await;
    }

    async fn handle(&self, u: &Update) {
        handle(
            &self.store,
            &self.http,
            &self.out,
            &self.limiter,
            &self.sites,
            &[],
            u.clone(),
        )
        .await
        .unwrap();
    }

    /// Everything sent so far, then clears the outbox.
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.fake.sent.lock().unwrap())
            .into_iter()
            .map(|(chat, text)| {
                assert_eq!(chat, USER);
                text
            })
            .collect()
    }
}

fn msg(id: i64, text: &str) -> Update {
    Update {
        update_id: id,
        chat_id: USER.into(),
        text: text.into(),
        from_id: USER.into(),
        message_id: format!("m{id}"),
        chat_type: "private".into(),
    }
}

fn persian_digits(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '0'..='9' => char::from_u32(0x06F0 + (c as u32 - '0' as u32)).unwrap(),
            c => c,
        })
        .collect()
}

/// The site's active links of its admin, as the dashboard lists them.
async fn site_links(s: &Site) -> Vec<serde_json::Value> {
    let (status, body) = send(
        &s.t.app,
        "GET",
        "/v1/bot/links",
        Call {
            cookie: Some(&s.t.admin),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["links"].as_array().unwrap().clone()
}

/// Issues a code on the site's dashboard route and sends it in Bale.
async fn link_in_bale(hub: &Hub, s: &Site, update_id: i64) {
    let code = issue(&s.t, &s.t.admin).await;
    let (prefix, digits) = code.split_once('-').unwrap();
    assert_eq!(prefix, s.entry.id);
    assert_eq!(digits.len(), 6);
    hub.deliver(&msg(update_id, &code)).await;
    assert_eq!(hub.take(), vec![texts::linked(&s.entry.id)]);
}

#[tokio::test]
async fn link_relay_review_replay_and_site_revoke() {
    let a = site("alpha").await;
    fund(&a.t.state, 10_000_000).await;
    let hub = Hub::new(&[&a]).await;

    // Link: the code from the dashboard, typed with Persian digits.
    let code = issue(&a.t, &a.t.admin).await;
    assert!(code.starts_with("alpha-"));
    hub.deliver(&msg(1, &persian_digits(&code))).await;
    assert_eq!(hub.take(), vec![texts::linked("alpha")]);
    let links = hub.store.links_of(USER).await.unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].site_id, "alpha");
    let link = links[0].clone();
    let on_site = site_links(&a).await;
    assert_eq!(on_site.len(), 1);
    assert_eq!(on_site[0]["external_ref"], format!("bale:{USER}"));
    assert_eq!(hub.store.state(1).await.unwrap(), Some(State::Done));

    // Relay with a proposed change: the reply, then the review-link line
    // built from the site's public base_url.
    script_set_block(&a.t);
    let turn = msg(2, "تیتر را عوض کن");
    hub.deliver(&turn).await;
    let first = hub.take();
    assert_eq!(
        first,
        vec![
            "تیتر را عوض کردم.".to_string(),
            texts::changeset_proposed(Some("https://alpha.example.com/admin/agent")),
        ]
    );
    let conv = hub.store.conversation(&link.id).await.unwrap().unwrap();
    assert!(!conv.is_empty());
    let calls = model_calls(&a.t);
    assert_eq!(calls, 2, "tool call, then the final answer");

    // The same update delivered twice: the hub skips it, no site call.
    hub.deliver(&turn).await;
    assert!(hub.take().is_empty());
    assert_eq!(model_calls(&a.t), calls);

    // A retry after a crash (the update back in `received`): the site
    // answers the same turn_ref `bale:2` from its stored outcome, no model
    // call.
    hub.store.set_state(2, State::Received).await.unwrap();
    hub.handle(&turn).await;
    assert_eq!(hub.take(), first);
    assert_eq!(model_calls(&a.t), calls);

    // The next message continues the same conversation.
    hub.deliver(&msg(3, "ممنون")).await;
    assert_eq!(hub.take(), vec!["باشه.".to_string()]);
    assert_eq!(model_calls(&a.t), calls + 1);
    assert_eq!(
        hub.store.conversation(&link.id).await.unwrap().as_deref(),
        Some(conv.as_str())
    );

    // Revoked on the dashboard: the next message gets the re-link text and
    // the hub drops its copy of the link.
    let link_id = on_site[0]["id"].as_str().unwrap();
    let (status, _) = send(
        &a.t.app,
        "DELETE",
        &format!("/v1/bot/links/{link_id}"),
        Call {
            cookie: Some(&a.t.admin),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    hub.deliver(&msg(4, "سلام")).await;
    assert_eq!(hub.take(), vec![texts::site_error(SiteError::LinkRevoked)]);
    assert!(hub.store.links_of(USER).await.unwrap().is_empty());
    assert_eq!(model_calls(&a.t), calls + 1);

    // A fresh code links again.
    link_in_bale(&hub, &a, 5).await;
    assert_eq!(hub.store.links_of(USER).await.unwrap().len(), 1);
}

#[tokio::test]
async fn site_without_wallet_gets_the_wallet_text() {
    // require_wallet is on by default and no wallet row exists.
    let a = site("alpha").await;
    let hub = Hub::new(&[&a]).await;
    link_in_bale(&hub, &a, 1).await;
    hub.deliver(&msg(2, "سلام")).await;
    assert_eq!(
        hub.take(),
        vec![texts::site_error(SiteError::WalletRequired)]
    );
    assert_eq!(model_calls(&a.t), 0);
    // The link itself is fine.
    assert_eq!(hub.store.links_of(USER).await.unwrap().len(), 1);
}

#[tokio::test]
async fn invalid_code_on_the_real_site() {
    let a = site("alpha").await;
    let hub = Hub::new(&[&a]).await;
    hub.deliver(&msg(1, "alpha-000000")).await;
    assert_eq!(hub.take(), vec![texts::site_error(SiteError::InvalidCode)]);
    assert!(hub.store.links_of(USER).await.unwrap().is_empty());
}

#[tokio::test]
async fn two_sites_keep_their_own_links_and_conversations() {
    let a = site("alpha").await;
    let b = site("beta").await;
    fund(&a.t.state, 10_000_000).await;
    fund(&b.t.state, 10_000_000).await;
    let hub = Hub::new(&[&a, &b]).await;

    link_in_bale(&hub, &a, 1).await;
    link_in_bale(&hub, &b, 2).await;
    let links = hub.store.links_of(USER).await.unwrap();
    let (la, lb) = (links[0].clone(), links[1].clone());
    assert_eq!(
        (la.site_id.as_str(), lb.site_id.as_str()),
        ("alpha", "beta")
    );
    assert_ne!(la.token, lb.token);

    // The newest link is selected: this goes to beta only.
    hub.deliver(&msg(3, "سلام بتا")).await;
    assert_eq!(hub.take(), vec!["باشه.".to_string()]);
    assert_eq!((model_calls(&a.t), model_calls(&b.t)), (0, 1));
    let conv_b = hub.store.conversation(&lb.id).await.unwrap().unwrap();
    assert_eq!(hub.store.conversation(&la.id).await.unwrap(), None);

    // Switch to alpha: a new conversation there, never beta's id.
    hub.deliver(&msg(4, "/use 1")).await;
    assert_eq!(hub.take(), vec![texts::using("alpha")]);
    hub.deliver(&msg(5, "سلام آلفا")).await;
    assert_eq!(hub.take(), vec!["باشه.".to_string()]);
    assert_eq!((model_calls(&a.t), model_calls(&b.t)), (1, 1));
    let conv_a = hub.store.conversation(&la.id).await.unwrap().unwrap();
    assert_ne!(conv_a, conv_b);

    // Each keeps its own conversation from here on.
    hub.deliver(&msg(6, "دوباره آلفا")).await;
    assert_eq!(hub.take(), vec!["باشه.".to_string()]);
    assert_eq!(
        hub.store.conversation(&la.id).await.unwrap().as_deref(),
        Some(conv_a.as_str())
    );
    assert_eq!(
        hub.store.conversation(&lb.id).await.unwrap().as_deref(),
        Some(conv_b.as_str())
    );
    assert_eq!((model_calls(&a.t), model_calls(&b.t)), (2, 1));

    // And a site refuses another site's conversation id outright, so even a
    // corrupted hub row could not continue beta's conversation on alpha.
    let err = hub
        .http
        .chat("alpha", &la.token, "bale:900", Some(&conv_b), "x")
        .await
        .unwrap_err();
    assert_eq!(err, SiteError::ConversationNotFound);
    assert_eq!((model_calls(&a.t), model_calls(&b.t)), (2, 1));
}
