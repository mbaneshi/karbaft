//! A "no" and the messages on their way, with the real sender: a message that is
//! being sent just then has either left or been taken back, and the page says
//! which; and what failed is not sent again.
use karb_core::auth::Actor;
use karb_core::capability::{Capabilities, FakeMessenger};
use karb_core::command::CommandError;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::outbox;
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

struct T {
    state: AppState,
    fake: Arc<FakeMessenger>,
    caps: Capabilities,
    _dir: tempfile::TempDir,
}

fn person() -> Ctx {
    let mut ctx = Ctx::system(Actor::system());
    ctx.actor.kind = karb_core::auth::ActorKind::Human;
    ctx.actor.perms = vec!["*:*".into()];
    ctx
}

async fn run(t: &T, command: &str, input: Value) -> Result<Value, CommandError> {
    t.state.commands.run(&person(), command, input).await
}

async fn create(t: &T, kind: &str, data: Value) -> String {
    let made = run(t, &format!("{kind}.create"), json!({"data": data})).await;
    made.unwrap()["id"].as_str().unwrap().to_owned()
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let fake = Arc::new(FakeMessenger::default());
    let caps = Capabilities::default().with_messenger(fake.clone());
    let modules = karb_modules::all();
    let config = Config::minimal(dir.path());
    let (_app, state) = build_app_with(config, modules, caps.clone()).await.unwrap();
    let t = T {
        state,
        fake,
        caps,
        _dir: dir,
    };
    // No quiet hours can be set; one that is always over is as good.
    let hour = |h: i64| {
        (chrono::Utc::now() + chrono::Duration::hours(h))
            .format("%H")
            .to_string()
    };
    let hour = |h: i64| hour(h).parse::<u8>().unwrap();
    let rules = json!({"optout_line": "لغو ۱۱", "recontact_days": 0, "daily_cap": 100,
                       "link_base": "https://karbaft.ir", "timezone": "UTC",
                       "quiet_from_hour": hour(10), "quiet_to_hour": hour(11)});
    run(&t, "crm.outreach.settings_set", rules).await.unwrap();
    let text = json!({"kind": "message", "title": "x", "tag": "tag1", "status": "approved",
                      "body": "سلام"});
    create(&t, "crm_growth_asset", text).await;
    t
}

/// A contact, and the draft that waits in the outbox for their chat.
async fn waiting(t: &T, chat: &str) -> (String, String) {
    let business = create(t, "crm_business", json!({"name": "نمونه"})).await;
    let deal = json!({"business": business, "title": "x", "stage": "active"});
    let deal = create(t, "crm_opportunity", deal).await;
    let contact = json!({"business": business, "name": "ن", "bale_id": chat});
    let contact = create(t, "crm_contact", contact).await;
    let draft = json!({"opportunity": deal, "asset_tag": "tag1", "channel": "bale",
                       "contact": contact});
    let draft = run(t, "crm.outreach.draft", draft).await.unwrap()["id"].clone();
    let done = run(
        t,
        "crm.outreach.approve",
        json!({"id": draft, "version": 1}),
    )
    .await;
    assert_eq!(done.unwrap()["state"], "queued");
    (contact, draft.as_str().unwrap().to_owned())
}

async fn says(t: &T, contact: &str, no: bool) {
    let sql = "SELECT version, data FROM crm_crm_contact WHERE id = ?";
    let (version, data): (i64, String) = sqlx::query_as(sql)
        .bind(contact)
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let mut data: Value = serde_json::from_str(&data).unwrap();
    data["do_not_contact"] = json!(no);
    let input = json!({"id": contact, "version": version, "data": data});
    run(t, "crm_contact.update", input).await.unwrap();
}

async fn text(t: &T, sql: &str, id: &str) -> Option<String> {
    let sql = sqlx::AssertSqlSafe(sql.to_owned());
    let found = sqlx::query_scalar(sql).bind(id);
    found.fetch_optional(&t.state.pool).await.unwrap()
}

fn sent_to(t: &T, chat: &str) -> usize {
    let sent = t.fake.sent.lock().unwrap();
    sent.iter().filter(|m| m.0 == chat).count()
}

const STATE: &str = "SELECT json_extract(data, '$.state') FROM crm_crm_outreach_draft WHERE id = ?";

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_message_being_sent_has_left_or_was_taken_back_never_both() {
    let t = Arc::new(setup().await);
    let (mut left, mut taken) = (0, 0);
    for round in 0..24u64 {
        let chat = format!("{}", 700 + round);
        let (contact, draft) = waiting(&t, &chat).await;
        // One of the two begins later by so much: the ends of the row are far
        // apart, what lies between is the race.
        let late =
            Duration::from_micros([0, 200, 500, 900, 1500, 60_000][(round / 2 % 6) as usize]);
        let (late_send, late_no) = match round % 2 {
            0 => (late, Duration::ZERO),
            _ => (Duration::ZERO, late),
        };
        let sender = {
            let t = t.clone();
            tokio::spawn(async move {
                tokio::time::sleep(late_send).await;
                let (pool, clock) = (&t.state.pool, t.state.clock.as_ref());
                outbox::run_due(pool, &t.caps, clock, 10).await.unwrap();
            })
        };
        tokio::time::sleep(late_no).await;
        says(&t, &contact, true).await;
        sender.await.unwrap();
        // Whatever comes after sends nothing more of it.
        let (pool, clock) = (&t.state.pool, t.state.clock.as_ref());
        outbox::run_due(pool, &t.caps, clock, 10).await.unwrap();
        run(&t, "crm.outreach.reconcile", json!({})).await.unwrap();
        let state = text(&t, STATE, &draft).await.unwrap();
        match sent_to(&t, &chat) {
            1 => {
                assert_eq!(state, "sent", "round {round}");
                left += 1;
            }
            0 => {
                assert_eq!(state, "rejected", "round {round}");
                taken += 1;
            }
            n => panic!("round {round}: sent {n} times"),
        }
    }
    println!("NOTE left {left}, taken back {taken}");
    assert!(left > 0 && taken > 0, "both happened: {left}, {taken}");
}

/// The "no" is taken back by the person: new messages may go, and what was
/// withdrawn stays withdrawn.
#[tokio::test]
async fn a_no_taken_back_brings_no_message_back() {
    let t = setup().await;
    let (contact, draft) = waiting(&t, "700").await;
    says(&t, &contact, true).await;
    run(&t, "crm.outreach.reconcile", json!({})).await.unwrap();
    says(&t, &contact, false).await;
    let sql = "UPDATE crm_crm_business SET data = json_remove(data, '$.do_not_contact')";
    sqlx::query(sql).execute(&t.state.pool).await.unwrap();
    let (pool, clock) = (&t.state.pool, t.state.clock.as_ref());
    outbox::run_due(pool, &t.caps, clock, 10).await.unwrap();
    run(&t, "crm.outreach.reconcile", json!({})).await.unwrap();
    assert_eq!(sent_to(&t, "700"), 0);
    assert_eq!(text(&t, STATE, &draft).await.unwrap(), "rejected");
    let again = run(
        &t,
        "crm.outreach.approve",
        json!({"id": draft, "version": 3}),
    )
    .await;
    let again = format!("{again:?}");
    assert!(
        again.contains("wrong_state") || again.contains("stale_draft"),
        "{again}"
    );
}

/// "Send again" asks for the "no", of what the CRM queued and of nothing else.
#[tokio::test]
async fn a_failed_message_is_not_sent_again_after_a_no() {
    let t = setup().await;
    let (contact, _) = waiting(&t, "700").await;
    let (_, _) = waiting(&t, "701").await;
    let mut tx = t.state.pool.begin().await.unwrap();
    let ctx = Ctx::system(Actor::system());
    outbox::enqueue(&mut tx, &ctx, "bale", "700", "برای مالک")
        .await
        .unwrap();
    tx.commit().await.unwrap();
    // In the sender's hands when the "no" comes, and failed after it.
    let lease = (chrono::Utc::now() + chrono::Duration::seconds(60)).to_rfc3339();
    sqlx::query("UPDATE outbox SET next_at = ?")
        .bind(lease)
        .execute(&t.state.pool)
        .await
        .unwrap();
    says(&t, &contact, true).await;
    sqlx::query("UPDATE outbox SET status = 'failed'")
        .execute(&t.state.pool)
        .await
        .unwrap();
    let rows: Vec<(String, String, String)> =
        sqlx::query_as("SELECT id, recipient, body FROM outbox ORDER BY recipient, body")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    assert_eq!(rows.len(), 3);
    for (id, chat, body) in rows {
        let done = run(&t, "outbox.retry", json!({"id": id})).await;
        let closed = chat == "700" && body != "برای مالک";
        assert_eq!(done.is_err(), closed, "{chat} {body}: {done:?}");
        if closed {
            assert!(format!("{done:?}").contains("do_not_contact"), "{done:?}");
        }
    }
}

async fn switch(t: &T, enabled: bool) {
    let input = json!({"module": "crm", "enabled": enabled});
    run(t, "modules.set_enabled", input).await.unwrap();
}

/// Nobody's silence is a yes: the CRM switched off, a "no" that can't be read
/// and a question that fails each refuse; a message that isn't the CRM's goes.
#[tokio::test]
async fn send_again_is_refused_when_nobody_can_say_yes() {
    let t = setup().await;
    let (contact, _) = waiting(&t, "700").await;
    waiting(&t, "701").await;
    let pool = &t.state.pool;
    let mut tx = pool.begin().await.unwrap();
    let ctx = Ctx::system(Actor::system());
    let owners = outbox::enqueue(&mut tx, &ctx, "bale", "702", "x")
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let id = async |chat: &str| {
        let sql = "SELECT id FROM outbox WHERE recipient = ?";
        text(&t, sql, chat).await.unwrap()
    };
    let (closed, open) = (id("700").await, id("701").await);
    // Out of the "no"'s reach while it is written, so that it is there to ask of.
    let lease = (chrono::Utc::now() + chrono::Duration::seconds(60)).to_rfc3339();
    sqlx::query("UPDATE outbox SET next_at = ?")
        .bind(lease)
        .execute(pool)
        .await
        .unwrap();
    says(&t, &contact, true).await;
    let fail = "UPDATE outbox SET status = 'failed'";
    sqlx::query(fail).execute(pool).await.unwrap();
    let retry = async |id: &str| {
        let done = run(&t, "outbox.retry", json!({"id": id})).await;
        sqlx::query(fail).execute(pool).await.unwrap();
        done.map(|_| ()).map_err(|e| format!("{e:?}"))
    };
    assert!(retry(&open).await.is_ok());

    switch(&t, false).await;
    assert!(retry(&closed).await.unwrap_err().contains("do_not_contact"));
    assert!(retry(&open).await.is_ok());
    switch(&t, true).await;

    let odd = create(&t, "crm_business", json!({"name": "x"})).await;
    let bad = "UPDATE crm_crm_business SET data = 'null' WHERE id = ?";
    sqlx::query(bad).bind(odd).execute(pool).await.unwrap();
    assert!(retry(&open).await.unwrap_err().contains("unreadable_no"));
    assert!(retry(&owners).await.is_ok(), "not the CRM's");

    // Stands for any fault in the question.
    let away = "ALTER TABLE crm_notice_to RENAME COLUMN outbox_id TO away";
    sqlx::query(away).execute(pool).await.unwrap();
    assert!(retry(&open).await.unwrap_err().contains("outbox_id"));
    let status = "SELECT status FROM outbox WHERE id = ?";
    assert_eq!(text(&t, status, &open).await.unwrap(), "failed");
}
