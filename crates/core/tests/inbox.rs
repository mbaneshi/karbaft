//! The inbox: one read over everything that waits for a person.

use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::clock::Clock;
use karb_core::command::Commands;
use karb_core::ctx::Ctx;
use karb_core::entity::EntityStore;
use karb_core::events::Bus;
use karb_core::ids::UuidV7;
use karb_core::inbox::{INBOX_LIMIT, Inbox, InboxItem, InboxSource};
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::proposal::{NewProposal, Proposals, Provenance};
use karb_core::settings::Registry;
use karb_core::site::SiteModule;
use karb_site::changeset::{Changesets, Op};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

/// A password made once per test run, so no literal secret sits in the tests.
fn test_password() -> String {
    static PASSWORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASSWORD
        .get_or_init(|| {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!("pw-{}-{nanos}", std::process::id())
        })
        .clone()
}

struct ManualClock(Mutex<DateTime<Utc>>);

impl Clock for ManualClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

struct T {
    _dir: tempfile::TempDir,
    clock: Arc<ManualClock>,
    props: Proposals,
    changesets: Changesets,
    pool: sqlx::SqlitePool,
    commands: Arc<Commands>,
    admin: Actor,
    page_id: String,
}

fn ctx_for(t: &T, actor: Actor) -> Ctx {
    Ctx {
        lang: None,
        actor,
        clock: t.clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    }
}

fn actor(perms: &[&str], kind: ActorKind) -> Actor {
    Actor {
        sub: "u-test".into(),
        username: "test".into(),
        perms: perms.iter().map(|p| (*p).to_owned()).collect(),
        kind,
    }
}

fn home() -> Value {
    json!({
        "slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "سلام"}}]},
        ]}
    })
}

async fn setup() -> T {
    // The page blocks live in their own crate since UI stage 5a (#706).
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", &test_password(), "admin")
        .await
        .unwrap();
    let clock = Arc::new(ManualClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 20, 9, 0, 0).unwrap(),
    )));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let modules = ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        vec![],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        clock.clone(),
        Arc::new(UuidV7),
        Bus::new(),
    )
    .await
    .unwrap();
    let changesets = Changesets::new(
        EntityStore::new(pool.clone(), Bus::new()),
        modules.entity("page"),
    );
    changesets.register_commands(&mut commands);
    let props = Proposals::new(pool.clone(), clock.clone());
    props.limit("engine", 1000);
    props.register_commands(&mut commands);
    let commands = Arc::new(commands);
    changesets.bind(&commands);
    props.bind(&commands);
    let mut t = T {
        _dir: dir,
        clock,
        pool,
        props,
        changesets,
        commands,
        admin,
        page_id: String::new(),
    };
    let human = ctx_for(&t, t.admin.clone());
    let out = t
        .commands
        .run(&human, "page.create", json!({"data": home()}))
        .await
        .unwrap();
    t.page_id = out["id"].as_str().unwrap().to_owned();
    t
}

fn tick(t: &T) {
    *t.clock.0.lock().unwrap() += Duration::seconds(1);
}

async fn propose(t: &T, n: usize) -> String {
    tick(t);
    let ctx = ctx_for(t, t.admin.clone());
    let key = format!("k{n}");
    t.props
        .propose(
            &ctx,
            NewProposal {
                origin: "engine",
                key: &key,
                command: "page.create",
                input: &json!({"n": n}),
                summary: &format!("proposal {n}"),
                provenance: Provenance::Internal,
                effect_key: None,
                ttl: None,
            },
        )
        .await
        .unwrap()
}

async fn propose_changeset(t: &T, title: &str) -> String {
    tick(t);
    let ctx = ctx_for(t, t.admin.clone());
    t.changesets
        .propose(
            &ctx,
            title,
            vec![Op {
                command: "page.set_block".into(),
                input: json!({"page_id": t.page_id, "version": 1, "block_id": "hero",
                              "props": {"title": title}}),
            }],
            None,
        )
        .await
        .unwrap()
}

fn inbox(t: &T) -> Inbox {
    let sources: Vec<Arc<dyn InboxSource>> =
        vec![Arc::new(t.props.clone()), Arc::new(t.changesets.clone())];
    Inbox::new(sources).unwrap()
}

#[tokio::test]
async fn proposals_and_changesets_are_listed_together_oldest_first() {
    let t = setup().await;
    let p1 = propose(&t, 1).await;
    let c1 = propose_changeset(&t, "c1").await;
    let p2 = propose(&t, 2).await;
    let ctx = ctx_for(&t, t.admin.clone());
    let view = inbox(&t).waiting(&ctx).await;
    assert!(view.failed.is_empty());
    let got: Vec<(&str, &str)> = view
        .items
        .iter()
        .map(|i| (i.source, i.id.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("proposal", p1.as_str()),
            ("changeset", c1.as_str()),
            ("proposal", p2.as_str())
        ]
    );
    let first = &view.items[0];
    assert_eq!(first.summary, "proposal 1");
    assert_eq!(first.href, "/inbox");
    assert!(first.expires_at.is_some());
    let approve = first.approve.as_ref().unwrap();
    assert_eq!(approve.command, "proposal.decide");
    assert_eq!(approve.input, json!({"id": p1, "approve": true}));
    assert_eq!(first.reject.as_ref().unwrap().input["approve"], false);
    assert_eq!(first.detail["command"], "page.create");
    assert_eq!(first.detail["origin"], "engine");
    assert_eq!(first.detail["provenance"], "internal");
    assert_eq!(first.detail["input"], json!({"n": 1}));
    let cs = &view.items[1];
    assert_eq!(cs.href, "/agent");
    assert!(cs.expires_at.is_none());
    assert_eq!(cs.approve.as_ref().unwrap().command, "changeset.approve");
    assert_eq!(cs.reject.as_ref().unwrap().command, "changeset.reject");
    assert_eq!(cs.detail["pages"], json!(["home"]));
    assert_eq!(inbox(&t).count().await, 3);
}

#[tokio::test]
async fn a_reader_sees_only_what_they_may_read() {
    let t = setup().await;
    propose(&t, 1).await;
    propose_changeset(&t, "c1").await;
    let inbox = inbox(&t);
    let reader = ctx_for(&t, actor(&["changeset:read"], ActorKind::Human));
    let view = inbox.waiting(&reader).await;
    assert_eq!(view.items.len(), 1);
    assert_eq!(view.items[0].source, "changeset");
    let proposals_only = ctx_for(&t, actor(&["proposal:read"], ActorKind::Human));
    let view = inbox.waiting(&proposals_only).await;
    assert_eq!(view.items.len(), 1);
    assert_eq!(view.items[0].source, "proposal");
    let nobody = ctx_for(&t, actor(&[], ActorKind::Human));
    let view = inbox.waiting(&nobody).await;
    assert!(view.items.is_empty());
    assert!(view.failed.is_empty());
}

#[tokio::test]
async fn a_decided_item_leaves_the_inbox() {
    let t = setup().await;
    let p1 = propose(&t, 1).await;
    propose(&t, 2).await;
    let c1 = propose_changeset(&t, "c1").await;
    let ctx = ctx_for(&t, t.admin.clone());
    t.commands
        .run(&ctx, "proposal.decide", json!({"id": p1, "approve": false}))
        .await
        .unwrap();
    t.commands
        .run(&ctx, "changeset.reject", json!({"id": c1}))
        .await
        .unwrap();
    let inbox = inbox(&t);
    let view = inbox.waiting(&ctx).await;
    assert_eq!(view.items.len(), 1);
    assert_eq!(view.items[0].summary, "proposal 2");
    assert_eq!(inbox.count().await, 1);
}

struct Failing;

#[async_trait]
impl InboxSource for Failing {
    fn name(&self) -> &'static str {
        "failing"
    }
    async fn waiting(&self, _: &Ctx, _: u32) -> anyhow::Result<Vec<InboxItem>> {
        anyhow::bail!("secret-detail-in-error")
    }
    async fn count(&self) -> anyhow::Result<u64> {
        anyhow::bail!("boom")
    }
}

#[tokio::test]
async fn a_failing_source_does_not_hide_the_others() {
    let t = setup().await;
    propose(&t, 1).await;
    let sources: Vec<Arc<dyn InboxSource>> = vec![Arc::new(Failing), Arc::new(t.props.clone())];
    let inbox = Inbox::new(sources).unwrap();
    let ctx = ctx_for(&t, t.admin.clone());
    let view = inbox.waiting(&ctx).await;
    assert_eq!(view.items.len(), 1);
    assert_eq!(view.failed, ["failing"]);
    assert_eq!(inbox.count().await, 1);
}

#[tokio::test]
async fn the_inbox_is_capped() {
    let t = setup().await;
    let mut first = Vec::new();
    for n in 0..150 {
        let id = propose(&t, n).await;
        if n < INBOX_LIMIT as usize {
            first.push(id);
        }
    }
    let ctx = ctx_for(&t, t.admin.clone());
    let inbox = inbox(&t);
    let view = inbox.waiting(&ctx).await;
    let got: Vec<String> = view.items.iter().map(|i| i.id.clone()).collect();
    assert_eq!(got, first);
    assert_eq!(inbox.count().await, 150);
}

#[tokio::test]
async fn duplicate_source_names_are_refused() {
    let t = setup().await;
    let sources: Vec<Arc<dyn InboxSource>> =
        vec![Arc::new(t.props.clone()), Arc::new(t.props.clone())];
    let err = Inbox::new(sources).err().expect("refused");
    assert!(err.to_string().contains("proposal"), "{err}");
}

#[tokio::test]
async fn a_stale_changeset_is_flagged() {
    let t = setup().await;
    propose_changeset(&t, "c1").await;
    let ctx = ctx_for(&t, t.admin.clone());
    let before = inbox(&t).waiting(&ctx).await;
    assert_eq!(before.items[0].detail["stale"], false);
    let mut edited = home();
    edited["title"] = json!("ویرایش انسان");
    t.commands
        .run(
            &ctx,
            "page.update",
            json!({"id": t.page_id, "version": 1, "data": edited}),
        )
        .await
        .unwrap();
    let after = inbox(&t).waiting(&ctx).await;
    assert_eq!(after.items[0].detail["stale"], true);
}

#[tokio::test]
async fn the_changeset_source_returns_the_oldest_when_more_than_the_limit_wait() {
    let t = setup().await;
    let mut ids = Vec::new();
    for n in 0..5 {
        ids.push(propose_changeset(&t, &format!("c{n}")).await);
    }
    let ctx = ctx_for(&t, t.admin.clone());
    let items = t.changesets.waiting(&ctx, 3).await.unwrap();
    let got: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(got, [&ids[0][..], &ids[1][..], &ids[2][..]]);
    assert_eq!(t.changesets.count().await.unwrap(), 5);
}

#[tokio::test]
async fn a_changeset_whose_preview_fails_is_still_listed() {
    let t = setup().await;
    let ctx = ctx_for(&t, t.admin.clone());
    let about = json!({
        "slug": "about", "title": "درباره", "published": true,
        "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "x"}}]},
        ]}
    });
    let out = t
        .commands
        .run(&ctx, "page.create", json!({"data": about}))
        .await
        .unwrap();
    let about_id = out["id"].as_str().unwrap().to_owned();
    let broken = propose_changeset(&t, "broken").await;
    tick(&t);
    let healthy = t
        .changesets
        .propose(
            &ctx,
            "healthy",
            vec![Op {
                command: "page.set_block".into(),
                input: json!({"page_id": about_id, "version": 1, "block_id": "hero",
                              "props": {"title": "y"}}),
            }],
            None,
        )
        .await
        .unwrap();
    // The first changeset's page now holds JSON the preview cannot read.
    sqlx::query("UPDATE site_page SET data = '{\"slug\": 5}' WHERE id = ?")
        .bind(&t.page_id)
        .execute(&t.pool)
        .await
        .unwrap();
    let view = inbox(&t).waiting(&ctx).await;
    assert!(view.failed.is_empty(), "{:?}", view.failed);
    let got: Vec<&str> = view.items.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(got, [broken.as_str(), healthy.as_str()]);
    assert_eq!(view.items[0].detail, json!({"stale": false, "pages": []}));
    assert_eq!(view.items[1].detail["pages"], json!(["about"]));
}

async fn propose_long(t: &T) {
    let ctx = ctx_for(t, t.admin.clone());
    t.props
        .propose(
            &ctx,
            NewProposal {
                origin: "engine",
                key: "long",
                command: "page.create",
                input: &json!({"n": 9}),
                summary: "long",
                provenance: Provenance::Internal,
                effect_key: None,
                ttl: Some(Duration::days(3)),
            },
        )
        .await
        .unwrap();
}

/// `inbox.notice` on its own registry, run as the job would run it.
async fn notice(t: &T) -> Value {
    let inbox = Arc::new(inbox(t));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    Inbox::register_commands(&inbox, t.pool.clone(), &mut commands);
    let ctx = ctx_for(t, Actor::job(&["inbox:system"]));
    commands.run(&ctx, "inbox.notice", json!({})).await.unwrap()
}

async fn link_owner_chat(t: &T) {
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('notify', '{"bale_chat_id":"chat-1"}', 1, 'system', '2026-01-01T00:00:00.000Z')"#,
    )
    .execute(&t.pool)
    .await
    .unwrap();
}

async fn outbox(t: &T) -> Vec<(String, String, String)> {
    sqlx::query_as("SELECT channel, recipient, body FROM outbox ORDER BY rowid")
        .fetch_all(&t.pool)
        .await
        .unwrap()
}

async fn noticed_events(t: &T) -> Vec<Option<String>> {
    sqlx::query_scalar("SELECT after FROM event_log WHERE event = 'inbox.noticed' ORDER BY seq")
        .fetch_all(&t.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_notice_is_sent_once_in_a_day() {
    let t = setup().await;
    link_owner_chat(&t).await;
    propose(&t, 1).await;
    propose(&t, 2).await;
    assert_eq!(notice(&t).await, json!({"waiting": 2, "noticed": 1}));
    assert_eq!(notice(&t).await, json!({"waiting": 2, "noticed": 0}));
    assert_eq!(outbox(&t).await.len(), 1);
    let ev = noticed_events(&t).await;
    assert_eq!(ev.len(), 1);
    assert_eq!(
        serde_json::from_str::<Value>(ev[0].as_deref().unwrap()).unwrap(),
        json!({"waiting": 2})
    );
}

#[tokio::test]
async fn the_notice_is_sent_again_after_a_day() {
    let t = setup().await;
    link_owner_chat(&t).await;
    propose_long(&t).await;
    assert_eq!(notice(&t).await["noticed"], 1);
    *t.clock.0.lock().unwrap() += Duration::hours(25);
    assert_eq!(notice(&t).await, json!({"waiting": 1, "noticed": 1}));
    assert_eq!(outbox(&t).await.len(), 2);
    assert_eq!(noticed_events(&t).await.len(), 2);
}

#[tokio::test]
async fn no_notice_when_nothing_waits_or_no_channel_is_set() {
    let t = setup().await;
    link_owner_chat(&t).await;
    assert_eq!(notice(&t).await, json!({"waiting": 0, "noticed": 0}));
    assert!(outbox(&t).await.is_empty() && noticed_events(&t).await.is_empty());
    sqlx::query("DELETE FROM settings WHERE \"group\" = 'notify'")
        .execute(&t.pool)
        .await
        .unwrap();
    propose(&t, 1).await;
    assert_eq!(notice(&t).await, json!({"waiting": 1, "noticed": 0}));
    assert!(outbox(&t).await.is_empty() && noticed_events(&t).await.is_empty());
}

#[tokio::test]
async fn the_notice_text_has_only_the_count() {
    let t = setup().await;
    link_owner_chat(&t).await;
    for n in 1..=3 {
        propose(&t, n).await;
    }
    notice(&t).await;
    let sent = outbox(&t).await;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "bale");
    assert_eq!(sent[0].2, "۳ مورد در صندوق تأیید منتظر تصمیم شماست.");
}

#[tokio::test]
async fn the_notice_goes_by_bale_only_even_when_an_sms_number_is_set() {
    let t = setup().await;
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('notify', '{"bale_chat_id":"chat-1","sms_phone":"09121234567"}', 1, 'system',
                   '2026-01-01T00:00:00.000Z')"#,
    )
    .execute(&t.pool)
    .await
    .unwrap();
    propose(&t, 1).await;
    assert_eq!(notice(&t).await["noticed"], 1);
    let sent = outbox(&t).await;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "bale");
}

/// The permission the registry asks of `command`.
fn permission_of(t: &T, command: &str) -> String {
    t.commands
        .list()
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == command)
        .unwrap()["permission"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn a_reader_without_the_decide_permission_gets_no_calls() {
    let t = setup().await;
    propose(&t, 1).await;
    propose_changeset(&t, "c1").await;
    let inbox = inbox(&t);
    let readers = ctx_for(
        &t,
        actor(&["proposal:read", "changeset:read"], ActorKind::Human),
    );
    let view = inbox.waiting(&readers).await;
    assert_eq!(view.items.len(), 2);
    for item in &view.items {
        assert!(item.approve.is_none() && item.reject.is_none(), "{item:?}");
    }
    let deciders = ctx_for(
        &t,
        actor(
            &[
                "proposal:read",
                "proposal:decide",
                "changeset:read",
                "changeset:approve",
            ],
            ActorKind::Human,
        ),
    );
    let view = inbox.waiting(&deciders).await;
    assert_eq!(view.items.len(), 2);
    for item in &view.items {
        assert!(item.approve.is_some() && item.reject.is_some(), "{item:?}");
    }
}

#[tokio::test]
async fn only_a_person_reads_the_inbox() {
    let t = setup().await;
    propose(&t, 1).await;
    propose_changeset(&t, "c1").await;
    let inbox = inbox(&t);
    for kind in [ActorKind::Agent, ActorKind::System, ActorKind::Visitor] {
        let view = inbox.waiting(&ctx_for(&t, actor(&["*:*"], kind))).await;
        assert!(view.items.is_empty(), "{kind:?} read the inbox");
        assert!(view.failed.is_empty());
    }
    let view = inbox
        .waiting(&ctx_for(&t, actor(&["*:*"], ActorKind::Human)))
        .await;
    assert_eq!(view.items.len(), 2);
}

#[tokio::test]
async fn the_input_is_shown_only_to_a_reader_who_may_run_the_command() {
    let t = setup().await;
    propose(&t, 1).await;
    let without = ctx_for(&t, actor(&["proposal:read"], ActorKind::Human));
    let item = t.props.waiting(&without, 10).await.unwrap().remove(0);
    assert!(item.detail.get("input").is_none(), "{}", item.detail);
    assert_eq!(item.detail["command"], "page.create");
    assert_eq!(item.detail["origin"], "engine");
    assert_eq!(item.detail["provenance"], "internal");
    let create = permission_of(&t, "page.create");
    let with = ctx_for(
        &t,
        actor(&["proposal:read", create.as_str()], ActorKind::Human),
    );
    let item = t.props.waiting(&with, 10).await.unwrap().remove(0);
    assert_eq!(item.detail["input"], json!({"n": 1}));
    // A store bound to no registry cannot tell, so it leaves the input out.
    let unbound = Proposals::new(t.pool.clone(), t.clock.clone());
    let item = unbound.waiting(&with, 10).await.unwrap().remove(0);
    assert!(item.detail.get("input").is_none(), "{}", item.detail);
    // A command the registry does not know: the input is left out too.
    let everyone = ctx_for(&t, actor(&["*:*"], ActorKind::Human));
    tick(&t);
    let unknown = t
        .props
        .propose(
            &everyone,
            NewProposal {
                origin: "engine",
                key: "unknown",
                command: "nope.unknown",
                input: &json!({"n": 2}),
                summary: "unknown",
                provenance: Provenance::Internal,
                effect_key: None,
                ttl: None,
            },
        )
        .await
        .unwrap();
    let items = t.props.waiting(&everyone, 10).await.unwrap();
    let item = items.iter().find(|i| i.id == unknown).unwrap();
    assert!(item.detail.get("input").is_none(), "{}", item.detail);
}

/// Files a proposal for a real record write, as `submit` would.
async fn propose_page_update(t: &T, title: &str) -> String {
    tick(t);
    let ctx = ctx_for(t, t.admin.clone());
    let mut page = home();
    page["title"] = json!(title);
    t.props
        .propose(
            &ctx,
            NewProposal {
                origin: "assistant",
                key: title,
                command: "page.update",
                input: &json!({"id": t.page_id, "data": page, "version": 1}),
                summary: "عنوان تازه",
                provenance: Provenance::Internal,
                effect_key: None,
                ttl: None,
            },
        )
        .await
        .unwrap()
}

#[tokio::test]
async fn a_proposal_item_carries_its_preview() {
    let t = setup().await;
    propose_page_update(&t, "خانهٔ ما").await;
    let ctx = ctx_for(&t, t.admin.clone());
    let view = inbox(&t).waiting(&ctx).await;
    let preview = &view.items[0].detail["preview"];
    assert_eq!(preview["before"]["title"], "خانه");
    assert_eq!(preview["after"]["title"], "خانهٔ ما");
    // A command that offers no dry run has no `preview` key at all.
    tick(&t);
    t.props
        .propose(
            &ctx,
            NewProposal {
                origin: "engine",
                key: "no-dry-run",
                command: "page.set_block",
                input: &json!({"page_id": t.page_id, "version": 1, "block_id": "hero", "props": {}}),
                summary: "بدون پیش‌نمایش",
                provenance: Provenance::Internal,
                effect_key: None,
                ttl: None,
            },
        )
        .await
        .unwrap();
    let view = inbox(&t).waiting(&ctx).await;
    assert!(view.items[1].detail.get("preview").is_none());
    assert!(view.items[1].detail.get("input").is_some());
    // A reader who may not run the command sees neither the input nor a preview.
    let reader = ctx_for(&t, actor(&["proposal:read"], ActorKind::Human));
    let view = inbox(&t).waiting(&reader).await;
    assert!(view.items[0].detail.get("input").is_none());
    assert!(view.items[0].detail.get("preview").is_none());
}

#[tokio::test]
async fn a_preview_that_no_longer_validates_is_null_and_the_item_is_still_listed() {
    let t = setup().await;
    let id = propose_page_update(&t, "خانهٔ ما").await;
    // The page moves on: the proposal's base version is no longer the stored one.
    let ctx = ctx_for(&t, t.admin.clone());
    t.commands
        .run(
            &ctx,
            "page.update",
            json!({"id": t.page_id, "data": home(), "version": 1}),
        )
        .await
        .unwrap();
    let view = inbox(&t).waiting(&ctx).await;
    assert_eq!(view.items.len(), 1);
    assert_eq!(view.items[0].id, id);
    assert_eq!(view.items[0].detail["preview"], Value::Null);
    assert!(view.items[0].detail.get("preview").is_some());
}
