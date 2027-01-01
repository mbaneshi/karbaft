//! H0-4: retention sweep, erasure on request and best-effort physical
//! cleanup (K6, M7). No forensic-erasure claim (O3): the promise is that a
//! purged person's values are in no live table and, after the checkpoint,
//! neither in the database file nor in the WAL.

use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::clock::{Clock, FixedClock, to_db};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::{Entity, EntityDef, EntityStore, crud_commands};
use karb_core::eventlog;
use karb_core::events::Bus;
use karb_core::ids::UuidV7;
use karb_core::policy::RolePolicy;
use karb_core::retention;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Person {
    name: String,
    #[schemars(extend("x-type" = "phone"))]
    phone: String,
}

impl Entity for Person {
    const TYPE: &'static str = "person";
    const LABEL: &'static str = "شخص";
    const LABEL_PLURAL: &'static str = "اشخاص";
    const TITLE_FIELD: &'static str = "name";
    const RETENTION_DAYS: Option<u32> = Some(30);
}

/// No retention rule: never swept.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    title: String,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "title";
}

fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 9, 0, 0).unwrap()
}

struct T {
    dir: tempfile::TempDir,
    pool: SqlitePool,
    defs: Vec<Arc<EntityDef>>,
    commands: Commands,
    admin: Actor,
}

fn at(actor: &Actor, when: DateTime<Utc>) -> Ctx {
    Ctx {
        lang: None,
        actor: actor.clone(),
        clock: Arc::new(FixedClock(when)),
        ids: Arc::new(UuidV7),
        cause: None,
    }
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let store = EntityStore::new(pool.clone(), Bus::new());
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut defs = Vec::new();
    for def in [
        Arc::new(EntityDef::of::<Person>("test")),
        Arc::new(EntityDef::of::<Note>("test")),
    ] {
        store.ensure_table(&def).await.unwrap();
        for c in crud_commands(def.clone(), store.clone()) {
            commands.register_erased(c);
        }
        defs.push(def);
    }
    T {
        dir,
        pool,
        defs,
        commands,
        admin,
    }
}

async fn create(t: &T, when: DateTime<Utc>, cmd: &str, data: Value) -> String {
    let out = t
        .commands
        .run(&at(&t.admin, when), cmd, json!({ "data": data }))
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

async fn count(pool: &SqlitePool, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(pool)
        .await
        .unwrap()
}

fn clock(when: DateTime<Utc>) -> Arc<dyn Clock> {
    Arc::new(FixedClock(when))
}

#[tokio::test]
async fn sweep_purges_rows_past_retention_only() {
    let t = setup().await;
    let old = create(
        &t,
        t0(),
        "person.create",
        json!({"name": "قدیمی", "phone": "09120000001"}),
    )
    .await;
    let young = create(
        &t,
        t0() + Duration::days(20),
        "person.create",
        json!({"name": "تازه", "phone": "09120000002"}),
    )
    .await;
    create(&t, t0(), "note.create", json!({"title": "بی‌قاعده"})).await;

    let report = retention::sweep(&t.pool, &t.defs, clock(t0() + Duration::days(31)))
        .await
        .unwrap();
    assert_eq!(report.purged, 1);
    let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM test_person")
        .fetch_all(&t.pool)
        .await
        .unwrap();
    assert_eq!(ids, [young]);
    assert_eq!(count(&t.pool, "SELECT COUNT(*) FROM test_note").await, 1);

    let (event, actor_kind, before, after, changed): (
        String,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT event, actor_kind, before, after, changed FROM event_log
         WHERE entity_id = ? ORDER BY seq DESC LIMIT 1",
    )
    .bind(&old)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(event, "person.purged");
    assert_eq!(actor_kind, "system");
    assert_eq!((before, after, changed), (None, None, None), "no payload");
    assert_eq!(eventlog::verify(&t.pool).await.unwrap().first_bad_seq, None);

    // A second sweep finds nothing.
    let again = retention::sweep(&t.pool, &t.defs, clock(t0() + Duration::days(31)))
        .await
        .unwrap();
    assert_eq!(again.purged, 0);
}

#[tokio::test]
async fn sweep_applies_fd11_retention_and_empties_delivered_outbox_bodies() {
    let t = setup().await;
    let now = t0() + Duration::days(400);
    let old = to_db(t0());
    let recent = to_db(now - Duration::days(10));
    for (conv, when) in [("c-old", &old), ("c-new", &recent)] {
        sqlx::query(
            "INSERT INTO agent_message (conversation_id, owner, seq, role, content, at)
             VALUES (?, 'u', 1, 'user', 'شماره من 09121234567', ?)",
        )
        .bind(conv)
        .bind(when)
        .execute(&t.pool)
        .await
        .unwrap();
    }
    for (id, status, decided) in [
        ("cs-old", "applied", Some(old.clone())),
        ("cs-new", "rejected", Some(recent.clone())),
        ("cs-open", "proposed", None),
    ] {
        sqlx::query(
            "INSERT INTO changeset (id, status, summary, ops, base, proposed_by, created_at, decided_at)
             VALUES (?, ?, 's', '[]', '{}', 'agent', ?, ?)",
        )
        .bind(id)
        .bind(status)
        .bind(&old)
        .bind(decided)
        .execute(&t.pool)
        .await
        .unwrap();
    }
    for (id, status) in [
        ("o-sent", "sent"),
        ("o-failed", "failed"),
        ("o-pending", "pending"),
    ] {
        sqlx::query(
            "INSERT INTO outbox (id, channel, recipient, body, status, next_at, created_at)
             VALUES (?, 'bale', '777', 'سرنخ تازه: مریم 09121234567', ?, ?, ?)",
        )
        .bind(id)
        .bind(status)
        .bind(&old)
        .bind(&old)
        .execute(&t.pool)
        .await
        .unwrap();
    }

    let report = retention::sweep(&t.pool, &t.defs, clock(now))
        .await
        .unwrap();
    assert_eq!(report.agent_messages, 1);
    assert_eq!(report.changesets, 1);
    assert_eq!(report.outbox_bodies, 2);

    let convs: Vec<String> = sqlx::query_scalar("SELECT conversation_id FROM agent_message")
        .fetch_all(&t.pool)
        .await
        .unwrap();
    assert_eq!(convs, ["c-new"]);
    let mut css: Vec<String> = sqlx::query_scalar("SELECT id FROM changeset")
        .fetch_all(&t.pool)
        .await
        .unwrap();
    css.sort();
    assert_eq!(css, ["cs-new", "cs-open"], "undecided changesets are kept");
    let bodies: Vec<(String, String)> = sqlx::query_as("SELECT id, body FROM outbox ORDER BY id")
        .fetch_all(&t.pool)
        .await
        .unwrap();
    assert_eq!(bodies[0], ("o-failed".to_owned(), String::new()));
    assert_eq!(bodies[1].0, "o-pending");
    assert!(
        bodies[1].1.contains("مریم"),
        "a pending message still has to be sent"
    );
    assert_eq!(bodies[2], ("o-sent".to_owned(), String::new()));
}

#[tokio::test]
async fn erase_removes_a_person_on_request() {
    let t = setup().await;
    let id = create(
        &t,
        t0(),
        "person.create",
        json!({"name": "مریم", "phone": "09121234567"}),
    )
    .await;
    t.commands
        .run(&at(&t.admin, t0()), "person.erase", json!({ "id": id }))
        .await
        .unwrap();
    assert_eq!(count(&t.pool, "SELECT COUNT(*) FROM test_person").await, 0);
    let event: String = sqlx::query_scalar(
        "SELECT event FROM event_log WHERE entity_id = ? ORDER BY seq DESC LIMIT 1",
    )
    .bind(&id)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(event, "person.erased");

    // Erasing an unknown id is not found; agents may never erase.
    let missing = t
        .commands
        .run(&at(&t.admin, t0()), "person.erase", json!({ "id": "nope" }))
        .await
        .unwrap_err();
    assert!(
        matches!(missing, CommandError::EntityNotFound),
        "{missing:?}"
    );
    let agent = Actor {
        kind: ActorKind::Agent,
        ..t.admin.clone()
    };
    let denied = t
        .commands
        .run(&at(&agent, t0()), "person.erase", json!({ "id": id }))
        .await
        .unwrap_err();
    assert!(
        matches!(denied, CommandError::Forbidden { .. }),
        "agents never erase: {denied:?}"
    );
    // Only entities with a retention rule (personal data) get `erase`.
    assert!(
        t.commands
            .run(&at(&t.admin, t0()), "note.erase", json!({ "id": "x" }))
            .await
            .is_err()
    );
}

/// K6 (M7): after the sweep's checkpoint, a purged person's values are in
/// neither the database file nor the WAL.
#[tokio::test]
async fn purged_values_leave_no_bytes_on_disk() {
    let t = setup().await;
    let secret_name = "زهراسرّی";
    let secret_phone = "09127654321";
    create(
        &t,
        t0(),
        "person.create",
        json!({"name": secret_name, "phone": secret_phone}),
    )
    .await;
    // Control: the values really are on disk before the sweep.
    assert!(
        on_disk(t.dir.path(), secret_phone),
        "test would prove nothing"
    );
    retention::sweep(&t.pool, &t.defs, clock(t0() + Duration::days(31)))
        .await
        .unwrap();
    for secret in [secret_name, secret_phone] {
        assert!(!on_disk(t.dir.path(), secret), "{secret} still on disk");
    }
}

fn on_disk(dir: &std::path::Path, secret: &str) -> bool {
    let needle = secret.as_bytes();
    ["karb.db", "karb.db-wal"].iter().any(|file| {
        std::fs::read(dir.join(file))
            .map(|bytes| bytes.windows(needle.len()).any(|w| w == needle))
            .unwrap_or(false)
    })
}

/// Kept while it has recent activity: the sweep ANDs `RETENTION_WHERE` on.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Contact {
    name: String,
}

impl Entity for Contact {
    const TYPE: &'static str = "contact";
    const LABEL: &'static str = "مخاطب";
    const LABEL_PLURAL: &'static str = "مخاطبان";
    const TITLE_FIELD: &'static str = "name";
    const RETENTION_DAYS: Option<u32> = Some(30);
    const RETENTION_WHERE: Option<&'static str> = Some("t.updated_at < ?1");
}

#[tokio::test]
async fn retention_where_narrows_the_sweep_and_stays_audited() {
    let t = setup().await;
    let def = Arc::new(EntityDef::of::<Contact>("test"));
    let store = EntityStore::new(t.pool.clone(), Bus::new());
    store.ensure_table(&def).await.unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    for c in crud_commands(def.clone(), store.clone()) {
        commands.register_erased(c);
    }
    let mut ids = Vec::new();
    for name in ["ساکت", "فعال"] {
        let out = commands
            .run(
                &at(&t.admin, t0()),
                "contact.create",
                json!({"data": {"name": name}}),
            )
            .await
            .unwrap();
        ids.push(out["id"].as_str().unwrap().to_owned());
    }
    // The second one is touched on day 25: still active at the day-40 sweep.
    commands
        .run(
            &at(&t.admin, t0() + Duration::days(25)),
            "contact.update",
            json!({"id": ids[1], "version": 1, "data": {"name": "فعال"}}),
        )
        .await
        .unwrap();

    let report = retention::sweep(
        &t.pool,
        std::slice::from_ref(&def),
        clock(t0() + Duration::days(40)),
    )
    .await
    .unwrap();
    assert_eq!(report.purged, 1);
    assert!(store.get(&def, &ids[0]).await.unwrap().is_none());
    assert!(store.get(&def, &ids[1]).await.unwrap().is_some());
    // Audited like any purge: the event, its cause, no values.
    let (event, cause, after): (String, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT event, cause, after FROM event_log WHERE entity_id = ? ORDER BY seq DESC LIMIT 1",
    )
    .bind(&ids[0])
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(
        (event.as_str(), cause.as_deref(), after),
        ("contact.purged", Some("retention"), None)
    );
}

/// A run-once row, inserted as the jobs code leaves it.
async fn once_row(pool: &SqlitePool, id: &str, status: &str, finished: Option<DateTime<Utc>>) {
    sqlx::query(
        "INSERT INTO job_once (id, module, key, command, input, perms, lane, status, run_at,
                               max_attempts, created_at, finished_at)
         VALUES (?1, 'k', ?1, 'k.noop', '{}', '[\"k:x\"]', 'default', ?2, ?3, 5, ?3, ?4)",
    )
    .bind(id)
    .bind(status)
    .bind(to_db(t0() - Duration::days(60)))
    .bind(finished.map(to_db))
    .execute(pool)
    .await
    .unwrap();
}

async fn once_ids(pool: &SqlitePool) -> Vec<String> {
    sqlx::query_scalar("SELECT id FROM job_once ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn finished_run_once_rows_older_than_thirty_days_are_deleted() {
    let t = setup().await;
    let old = Some(t0() - Duration::days(31));
    let recent = Some(t0() - Duration::days(29));
    for (id, status, at) in [
        ("done-old", "done", old),
        ("cancelled-old", "cancelled", old),
        ("failed-old", "failed", old),
        ("done-recent", "done", recent),
        ("failed-recent", "failed", recent),
    ] {
        once_row(&t.pool, id, status, at).await;
    }
    let report = retention::sweep(&t.pool, &t.defs, clock(t0()))
        .await
        .unwrap();
    assert_eq!(report.run_once_jobs, 3);
    assert_eq!(once_ids(&t.pool).await, ["done-recent", "failed-recent"]);
}

#[tokio::test]
async fn pending_and_running_rows_are_never_deleted() {
    let t = setup().await;
    once_row(&t.pool, "pending-old", "pending", None).await;
    once_row(&t.pool, "running-old", "running", None).await;
    // Even with a stray old finish time, a live row stays.
    sqlx::query("UPDATE job_once SET finished_at = ?")
        .bind(to_db(t0() - Duration::days(400)))
        .execute(&t.pool)
        .await
        .unwrap();
    let report = retention::sweep(&t.pool, &t.defs, clock(t0()))
        .await
        .unwrap();
    assert_eq!(report.run_once_jobs, 0);
    assert_eq!(once_ids(&t.pool).await, ["pending-old", "running-old"]);
}

#[tokio::test]
async fn retention_prunes_document_versions() {
    use karb_core::document::{self, DocWrite};
    let t = setup().await;
    let now = t0() + Duration::days(300);
    let ctx = at(&t.admin, now);
    // 40 versions of one page: the first 30 are 200 days old, the last 10
    // are new.
    for v in 1..=40_i64 {
        let when = if v <= 30 {
            now - Duration::days(200)
        } else {
            now
        };
        let mut ctx = ctx.clone();
        ctx.clock = clock(when);
        let b = json!({"title": format!("page {v}")});
        let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
        document::record_in(
            &mut tx,
            &ctx,
            DocWrite {
                kind: "page",
                id: "p1",
                version: v,
                body: &b,
                ops: None,
            },
        )
        .await
        .unwrap();
        tx.commit().await.unwrap();
    }
    let mut tx = t.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    document::pin_in(&mut tx, &ctx, "page", "p1", 3, None)
        .await
        .unwrap();
    tx.commit().await.unwrap();

    let report = retention::sweep(&t.pool, &[], clock(now)).await.unwrap();
    // Kept: pinned 3, the newest 20 (21 to 40). Gone: 1, 2, 4 to 20.
    assert_eq!(report.document_versions, 19);
    let left: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM document_version WHERE id = 'p1' ORDER BY version")
            .fetch_all(&t.pool)
            .await
            .unwrap();
    let mut want = vec![3];
    want.extend(21..=40);
    assert_eq!(left, want);
}

/// One outbox row as a test wants it.
#[allow(clippy::too_many_arguments)]
async fn outbox_row(
    pool: &SqlitePool,
    id: &str,
    recipient: &str,
    status: &str,
    created: &str,
    sent: Option<&str>,
    delivery: Option<&str>,
    error: Option<&str>,
) {
    sqlx::query(
        "INSERT INTO outbox (id, channel, recipient, body, status, next_at, created_at, sent_at,
                             delivery, last_error)
         VALUES (?, 'sms', ?, 'متن', ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(recipient)
    .bind(status)
    .bind(created)
    .bind(created)
    .bind(sent)
    .bind(delivery)
    .bind(error)
    .execute(pool)
    .await
    .unwrap();
}

async fn recipient_of(pool: &SqlitePool, id: &str) -> String {
    sqlx::query_scalar("SELECT recipient FROM outbox WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// A finished message keeps its recipient as long as the owner's list can
/// show it, and then loses it with the text: a sent one counted from when it
/// was sent, a failed one (also one whose delivery is unknown) from when it
/// was queued. A pending one keeps both.
#[tokio::test]
async fn the_recipient_goes_with_the_text_after_the_retry_window() {
    let t = setup().await;
    let now = t0() + Duration::days(100);
    let old = to_db(now - Duration::days(karb_core::outbox::RETRY_DAYS + 1));
    let recent = to_db(now - Duration::days(karb_core::outbox::RETRY_DAYS - 1));
    let rows: [(&str, &str, Option<&str>, Option<&str>); 7] = [
        ("sent-old", "sent", Some(&old), Some("delivered")),
        ("sent-recent", "sent", Some(&recent), None),
        (
            "undelivered-recent",
            "sent",
            Some(&recent),
            Some("undelivered"),
        ),
        ("failed-old", "failed", None, None),
        ("unknown-old", "failed", None, Some("unknown")),
        ("pending-old", "pending", None, None),
        ("failed-recent", "failed", None, None),
    ];
    for (id, status, sent, delivery) in rows {
        let created = if id.ends_with("recent") {
            &recent
        } else {
            &old
        };
        // A sent row queued long ago but sent recently counts from its send.
        let created = if id == "sent-recent" { &old } else { created };
        outbox_row(
            &t.pool,
            id,
            "09121234567",
            status,
            created,
            sent,
            delivery,
            None,
        )
        .await;
    }
    let report = retention::sweep(&t.pool, &t.defs, clock(now))
        .await
        .unwrap();
    assert_eq!(report.outbox_recipients, 3);
    for (id, kept) in [
        ("sent-old", false),
        ("sent-recent", true),
        ("undelivered-recent", true),
        ("failed-old", false),
        ("unknown-old", false),
        ("pending-old", true),
        ("failed-recent", true),
    ] {
        let r = recipient_of(&t.pool, id).await;
        assert_eq!(!r.is_empty(), kept, "{id}: {r:?}");
    }
    // The emptied rows lost their text too.
    let bodies: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM outbox WHERE recipient = '' AND body != ''")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(bodies, 0);
}

/// The stored error is cleaned in the same write: the list redacts the
/// recipient out of the error when it reads it, which it can no longer do
/// once the recipient is gone. An id that is no phone number shows it.
#[tokio::test]
async fn the_stored_error_loses_the_recipient_before_the_recipient_goes() {
    let t = setup().await;
    let now = t0() + Duration::days(100);
    let old = to_db(now - Duration::days(karb_core::outbox::RETRY_DAYS + 1));
    outbox_row(
        &t.pool,
        "f1",
        "chat-778899",
        "failed",
        &old,
        None,
        None,
        Some("bale: chat chat-778899 not found; also 09121234567"),
    )
    .await;
    retention::sweep(&t.pool, &t.defs, clock(now))
        .await
        .unwrap();
    let stored: String = sqlx::query_scalar("SELECT last_error FROM outbox WHERE id = 'f1'")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert!(!stored.contains("778899"), "{stored}");
    assert!(!stored.contains("09121234567"), "{stored}");
    let list = karb_core::outbox::failures(&t.pool, now, 10).await.unwrap();
    assert_eq!(list[0].recipient, "—");
    let shown = list[0].error.clone().unwrap_or_default();
    assert!(!shown.contains("778899"), "{shown}");
}

/// Many old rows are emptied by one sweep, a page of rows per write.
#[tokio::test]
async fn one_sweep_empties_many_rows_in_pages() {
    let t = setup().await;
    let now = t0() + Duration::days(100);
    let old = to_db(now - Duration::days(30));
    for n in 0..450 {
        outbox_row(
            &t.pool,
            &format!("s{n}"),
            "09121234567",
            "sent",
            &old,
            Some(&old),
            Some("delivered"),
            None,
        )
        .await;
    }
    let report = retention::sweep(&t.pool, &t.defs, clock(now))
        .await
        .unwrap();
    assert_eq!(report.outbox_recipients, 450);
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM outbox WHERE recipient != ''")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
    // A second sweep finds nothing more.
    let again = retention::sweep(&t.pool, &t.defs, clock(now))
        .await
        .unwrap();
    assert_eq!(again.outbox_recipients, 0);
}

/// A record that goes by a day in its own data; one is held by its module.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Talk {
    title: String,
    until: String,
}

impl Entity for Talk {
    const TYPE: &'static str = "talk";
    const LABEL: &'static str = "گفتگو";
    const LABEL_PLURAL: &'static str = "گفتگوها";
    const TITLE_FIELD: &'static str = "title";
    const RETENTION_DAYS: Option<u32> = Some(30);
    const RETENTION_WHERE: Option<&'static str> = Some("json_extract(t.data, '$.until') < ?1");

    async fn on_deleted(_: &mut sqlx::SqliteConnection, _: &Ctx, id: &str) -> anyhow::Result<()> {
        anyhow::ensure!(id != "held", "talk.held");
        Ok(())
    }
}

/// The types in the sweep's order: `talk` first, then `person`.
async fn talks(t: &T) -> Vec<Arc<EntityDef>> {
    let def = Arc::new(EntityDef::of::<Talk>("test"));
    let store = EntityStore::new(t.pool.clone(), Bus::new());
    store.ensure_table(&def).await.unwrap();
    [vec![def], t.defs.clone()].concat()
}

/// A stored row, whatever it holds; `day` counts from [`t0`].
async fn stored(t: &T, table: &str, id: &str, data: &str, day: i64) {
    let sql = format!(
        "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at)
         VALUES (?1, ?2, 1, '', ?3, ?3)"
    );
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(data)
        .bind(to_db(t0() + Duration::days(day)))
        .execute(&t.pool)
        .await
        .unwrap();
}

async fn left(t: &T, table: &str) -> Vec<String> {
    let sql = format!("SELECT id FROM {table} ORDER BY id");
    let ids = sqlx::query_scalar(sqlx::AssertSqlSafe(sql));
    ids.fetch_all(&t.pool).await.unwrap()
}

fn until(day: i64) -> String {
    json!({"title": "x", "until": to_db(t0() + Duration::days(day))}).to_string()
}

/// One row that is no JSON: it stays, and so does every row whose time has not
/// come, by its age or by its rule. All that is due goes, of the later types too.
#[tokio::test]
async fn an_unreadable_row_keeps_only_itself() {
    let t = setup().await;
    let defs = talks(&t).await;
    stored(&t, "test_talk", "odd", "{cut off", 0).await;
    stored(&t, "test_talk", "odd-young", "{cut off", 35).await;
    stored(&t, "test_talk", "due", &until(1), 0).await;
    stored(&t, "test_talk", "goes-on", &until(39), 0).await;
    stored(&t, "test_talk", "no-day", "{}", 0).await;
    stored(&t, "test_talk", "young", &until(1), 35).await;
    stored(&t, "test_person", "due", "{}", 0).await;
    stored(&t, "test_person", "young", "{}", 35).await;
    let kept = ["goes-on", "no-day", "odd", "odd-young", "young"];
    // The first time; then nothing of `talk` is due but the odd one.
    for (purged, failed) in [(2, vec![]), (0, vec!["talk".to_owned()])] {
        let swept = retention::sweep(&t.pool, &defs, clock(t0() + Duration::days(40))).await;
        let swept = swept.unwrap();
        assert_eq!((swept.purged, swept.left_out), (purged, 1));
        assert_eq!(swept.failed, failed);
        assert_eq!(left(&t, "test_talk").await, kept);
        assert_eq!(left(&t, "test_person").await, ["young"]);
    }
}

/// A row its module won't let go stays whole; the others go.
#[tokio::test]
async fn a_row_its_module_holds_keeps_only_itself() {
    let t = setup().await;
    let defs = talks(&t).await;
    stored(&t, "test_talk", "held", &until(0), 0).await;
    stored(&t, "test_talk", "later", &until(1), 1).await;
    stored(&t, "test_person", "due", "{}", 0).await;
    let swept = retention::sweep(&t.pool, &defs, clock(t0() + Duration::days(40))).await;
    let swept = swept.unwrap();
    assert_eq!((swept.purged, swept.left_out), (2, 1));
    assert!(swept.failed.is_empty());
    assert_eq!(left(&t, "test_talk").await, ["held"]);
    assert_eq!(left(&t, "test_person").await, Vec::<String>::new());
}

/// A rule that fails whatever the row holds takes nothing of its own type and
/// nothing from the others.
#[tokio::test]
async fn a_rule_that_always_fails_keeps_only_its_type() {
    let t = setup().await;
    let mut defs = talks(&t).await;
    let mut talk = EntityDef::of::<Talk>("test");
    talk.retention_where = Some("json_extract('{', '$.x') = 1".to_owned());
    defs[0] = Arc::new(talk);
    stored(&t, "test_talk", "due", &until(1), 0).await;
    stored(&t, "test_person", "due", "{}", 0).await;
    let swept = retention::sweep(&t.pool, &defs, clock(t0() + Duration::days(40))).await;
    let swept = swept.unwrap();
    assert_eq!((swept.purged, swept.failed), (1, vec!["talk".to_owned()]));
    assert_eq!(left(&t, "test_talk").await, ["due"]);
}

/// The database's own error is no odd row: the sweep ends there.
#[tokio::test]
async fn the_databases_error_ends_the_sweep() {
    let t = setup().await;
    let defs = talks(&t).await;
    stored(&t, "test_talk", "a", &until(1), 0).await;
    stored(&t, "test_talk", "b", &until(1), 1).await;
    sqlx::query(
        "CREATE TRIGGER full BEFORE DELETE ON test_talk WHEN OLD.id = 'a'
         BEGIN SELECT RAISE(ABORT, 'disk full'); END",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    let failed = retention::sweep(&t.pool, &defs, clock(t0() + Duration::days(40))).await;
    let failed = format!("{:#}", failed.unwrap_err());
    assert!(failed.contains("disk full"), "{failed}");
    assert_eq!(left(&t, "test_talk").await, ["a", "b"]);
}

/// A row somebody writes while the sweep is at work: the rule is asked again
/// in the write that would delete it. The trigger stands for that person, who
/// comes between the sweep's question and its second row.
#[tokio::test]
async fn a_row_written_while_the_sweep_is_at_work_stays() {
    let live = until(60);
    for (what, sql) in [
        (
            "its day moved",
            format!("UPDATE test_talk SET data = '{live}' WHERE id = 'b'"),
        ),
        (
            "written anew",
            format!(
                "UPDATE test_talk SET created_at = '{}' WHERE id = 'b'",
                to_db(t0() + Duration::days(39))
            ),
        ),
    ] {
        for odd in [false, true] {
            let t = setup().await;
            let defs = talks(&t).await;
            for (id, day) in [("a", 0), ("b", 1), ("c", 2)] {
                stored(&t, "test_talk", id, &until(2), day).await;
            }
            if odd {
                // Then the sweep asks the second way, and so must the delete.
                stored(&t, "test_talk", "odd", "{cut off", 0).await;
            }
            let trigger = format!(
                "CREATE TRIGGER person AFTER DELETE ON test_talk WHEN OLD.id = 'a' BEGIN {sql}; END"
            );
            let trigger = sqlx::query(sqlx::AssertSqlSafe(trigger));
            trigger.execute(&t.pool).await.unwrap();
            let swept = retention::sweep(&t.pool, &defs, clock(t0() + Duration::days(40))).await;
            assert_eq!(swept.unwrap().purged, 2, "{what}, odd {odd}");
            let kept = if odd { vec!["b", "odd"] } else { vec!["b"] };
            assert_eq!(left(&t, "test_talk").await, kept, "{what}, odd {odd}");
            let events = "SELECT COUNT(*) FROM event_log WHERE event = 'talk.purged'";
            assert_eq!(count(&t.pool, events).await, 2, "{what}");
        }
    }
}

/// A row that can't be read any more when its turn comes, though it could when
/// the sweep asked: it alone is left out, and named; the others go.
#[tokio::test]
async fn a_row_broken_while_the_sweep_is_at_work_keeps_only_itself() {
    let t = setup().await;
    let defs = talks(&t).await;
    for (id, day) in [("a", 0), ("b", 1), ("c", 2)] {
        stored(&t, "test_talk", id, &until(2), day).await;
    }
    stored(&t, "test_person", "due", "{}", 0).await;
    sqlx::query(
        "CREATE TRIGGER hand AFTER DELETE ON test_talk WHEN OLD.id = 'a'
         BEGIN UPDATE test_talk SET data = '{cut off' WHERE id = 'b'; END",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    let swept = retention::sweep(&t.pool, &defs, clock(t0() + Duration::days(40))).await;
    let swept = swept.unwrap();
    assert_eq!((swept.purged, swept.left_out), (3, 1));
    assert!(swept.failed.is_empty());
    assert_eq!(left(&t, "test_talk").await, ["b"]);
    assert_eq!(left(&t, "test_person").await, Vec::<String>::new());
}
