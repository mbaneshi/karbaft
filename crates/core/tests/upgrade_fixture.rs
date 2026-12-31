//! H0-15: a customer-shaped database, made at an older schema version, must
//! survive every later migration. The data is a committed SQL seed
//! (`fixtures/upgrade_seed.sql`, fake rows only, no personal data); the test
//! rebuilds the schema as it was at the seed's version, loads the seed, runs
//! every later migration, then checks integrity, the event-log chain and a
//! few row counts. How to refresh the seed: `docs/upgrade-fixture.md`.

use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::Clock;
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::ids::IdGen;
use karb_core::{db, eventlog as el};
use serde_json::json;
use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

const SEED_PATH: &str = "tests/fixtures/upgrade_seed.sql";
/// Events in the seed's hash chain.
const EVENTS: i64 = 8;

fn seed_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(SEED_PATH)
}

fn tables(names: &[String]) -> Vec<&String> {
    names
        .iter()
        .filter(|n| !n.starts_with("sqlite_") && !n.starts_with("_sqlx_"))
        .collect()
}

async fn table_names(pool: &SqlitePool) -> Vec<String> {
    sqlx::query_scalar("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY rowid")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn count(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
        .fetch_one(pool)
        .await
        .unwrap()
}

fn seed_version(seed: &str) -> i64 {
    seed.lines()
        .find_map(|l| l.strip_prefix("-- schema_version: "))
        .expect("the seed starts with `-- schema_version: N`")
        .trim()
        .parse()
        .unwrap()
}

/// Who each line says, and what it says of the record.
async fn log_words(pool: &SqlitePool) -> Vec<String> {
    let words = "SELECT actor || '|' || actor_kind || '|' || COALESCE(before, '') || '|' \
                 || COALESCE(after, '') FROM event_log ORDER BY seq";
    sqlx::query_scalar(words).fetch_all(pool).await.unwrap()
}

/// A fresh file database migrated only up to `version`.
async fn open_at(dir: &std::path::Path, version: i64) -> SqlitePool {
    let options = SqliteConnectOptions::new()
        .filename(dir.join("old.db"))
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    let old = Migrator {
        migrations: Cow::Owned(
            db::MIGRATOR
                .iter()
                .filter(|m| m.version <= version)
                .cloned()
                .collect(),
        ),
        ..Migrator::DEFAULT
    };
    old.run(&pool).await.unwrap();
    pool
}

#[tokio::test]
async fn the_fixture_database_survives_every_later_migration() {
    let seed = std::fs::read_to_string(seed_file()).unwrap();
    let version = seed_version(&seed);
    let latest = db::MIGRATOR.iter().map(|m| m.version).max().unwrap();
    assert!(version <= latest, "the seed is newer than the code");

    let dir = tempfile::tempdir().unwrap();
    let pool = open_at(dir.path(), version).await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(seed.clone()))
        .execute(&pool)
        .await
        .expect("the seed loads at its own schema version");
    let words = log_words(&pool).await;

    // The seed must cover every table the schema had at its version.
    let at_version = table_names(&pool).await;
    for t in tables(&at_version) {
        assert!(
            count(&pool, t).await > 0,
            "table `{t}` has no rows in the seed: refresh it (docs/upgrade-fixture.md)"
        );
    }

    db::MIGRATOR
        .run(&pool)
        .await
        .expect("every later migration applies to the fixture database");

    let check: Vec<String> = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(check, ["ok"]);
    let fk: Vec<(String,)> = sqlx::query_as("SELECT \"table\" FROM pragma_foreign_key_check")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert!(fk.is_empty(), "foreign key violations: {fk:?}");

    // `audit verify`: the chain is intact and nothing was lost or rewritten.
    let v = el::verify(&pool).await.unwrap();
    assert_eq!(v.first_bad_seq, None, "the event-log chain broke");
    assert_eq!(v.rows, EVENTS);
    assert_eq!(
        log_words(&pool).await,
        words,
        "an old line reads differently"
    );

    // All migrations are recorded, and the data is still there.
    let (applied, carried) = db::migration_status(&pool).await.unwrap();
    assert_eq!(applied, carried);
    assert_eq!(count(&pool, "users").await, 2);
    assert_eq!(count(&pool, "site_page").await, 3);
    assert_eq!(count(&pool, "site_post").await, 2);
    assert_eq!(count(&pool, "outbox").await, 3);
    // A message sent before the outbox kept its provider claims nothing.
    let claims: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM outbox WHERE COALESCE(provider, provider_id, delivery) IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(claims, 0);
    assert_eq!(count(&pool, "ledger_entry").await, 3);
    assert_eq!(count(&pool, "pageview_daily").await, 4);
    // Migration 0015: the v1 theme is now v2 (custom brand, radius 20 px →
    // round, scale dropped), same version, and it derives.
    let (theme, theme_version): (String, i64) =
        sqlx::query_as(r#"SELECT value, version FROM settings WHERE "group" = 'theme'"#)
            .fetch_one(&pool)
            .await
            .unwrap();
    let theme: serde_json::Value = serde_json::from_str(&theme).unwrap();
    assert_eq!(
        theme,
        json!({"preset": "custom", "primary": "#1F3A5F", "accent": "#C8553D",
               "type_pair": "vazirmatn", "roundness": "round", "density": "comfortable",
               "motion": "subtle", "derivation_version": 1})
    );
    assert_eq!(theme_version, 3);
    let typed: karb_core::site::theme::ThemeSettings = serde_json::from_value(theme).unwrap();
    assert!(typed.derive().unwrap().all_pass());
    let balance: i64 = sqlx::query_scalar("SELECT balance_rial FROM wallet")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(balance, 499_000);
}

// ---- Regenerating the seed (run by hand, see docs/upgrade-fixture.md) ----

struct Tick(AtomicI64);
impl Clock for Tick {
    fn now(&self) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 1, 8, 0, 0).unwrap()
            + Duration::minutes(self.0.fetch_add(1, Ordering::SeqCst))
    }
}
struct Seq(AtomicI64);
impl IdGen for Seq {
    fn new_id(&self) -> String {
        format!(
            "01900000-0000-7000-8000-{:012}",
            self.0.fetch_add(1, Ordering::SeqCst)
        )
    }
}

const ROWS: &str = r##"
INSERT INTO users (id, username, password_hash, created_at) VALUES
 ('01900000-0000-7000-8000-00000000a001', 'admin-demo', '$argon2id$v=19$m=19456,t=2,p=1$ZmFrZXNhbHQxMjM0NTY$ZmFrZWhhc2hmaXh0dXJlZmFrZWhhc2hmaXh0dXJlMTIzNDU', '2026-11-01T08:00:00.000Z'),
 ('01900000-0000-7000-8000-00000000a002', 'editor-demo', '$argon2id$v=19$m=19456,t=2,p=1$ZmFrZXNhbHQxMjM0NTY$ZmFrZWhhc2hmaXh0dXJlZmFrZWhhc2hmaXh0dXJlNTQzMjE', '2026-11-02T09:30:00.000Z');
INSERT INTO roles (id, name, perms) VALUES ('01900000-0000-7000-8000-00000000b001', 'editor', '["site_page:*","site_post:*"]');
INSERT INTO user_roles (user_id, role_id) VALUES
 ('01900000-0000-7000-8000-00000000a001', '00000000-0000-7000-8000-000000000001'),
 ('01900000-0000-7000-8000-00000000a002', '01900000-0000-7000-8000-00000000b001');
INSERT INTO sessions (token_hash, user_id, created_at, expires_at) VALUES
 ('0000000000000000000000000000000000000000000000000000000000000001', '01900000-0000-7000-8000-00000000a001', '2026-11-03T10:00:00.000Z', '2026-11-10T10:00:00.000Z');
INSERT INTO settings ("group", value, version, updated_by, updated_at) VALUES
 ('site', '{"name":"سایت نمونه","tagline":"داده ساختگی برای آزمون ارتقا"}', 2, '01900000-0000-7000-8000-00000000a001', '2026-11-03T10:05:00.000Z'),
 ('theme', '{"primary":"#1F3A5F","accent":"#C8553D","radius":20,"scale":1.1}', 3, '01900000-0000-7000-8000-00000000a001', '2026-11-03T10:06:00.000Z');
INSERT INTO revisions (id, entity, entity_id, version, value, author, at) VALUES
 ('01900000-0000-7000-8000-00000000c001', 'settings', 'site', 1, '{"name":"سایت نمونه"}', '01900000-0000-7000-8000-00000000a001', '2026-11-01T08:10:00.000Z');
INSERT INTO audit (id, actor, action, entity, entity_id, at, detail) VALUES
 ('01900000-0000-7000-8000-00000000d001', '01900000-0000-7000-8000-00000000a001', 'update', 'settings', 'site', '2026-11-01T08:10:00.000Z', NULL);
INSERT INTO site_modules (module, enabled, reason, updated_at) VALUES ('faq', 1, NULL, '2026-11-01T08:00:00.000Z');
INSERT INTO site_page (id, data, version, search_key, created_at, updated_at, created_by, updated_by) VALUES
 ('01900000-0000-7000-8000-00000000e001', '{"slug":"home","title":"خانه","body":"به سایت نمونه خوش آمدید."}', 1, 'خانه', '2026-11-01T08:20:00.000Z', '2026-11-01T08:20:00.000Z', '01900000-0000-7000-8000-00000000a001', '01900000-0000-7000-8000-00000000a001'),
 ('01900000-0000-7000-8000-00000000e002', '{"slug":"about","title":"درباره ما","body":"متن ساختگی."}', 2, 'درباره ما', '2026-11-01T08:25:00.000Z', '2026-11-04T11:00:00.000Z', '01900000-0000-7000-8000-00000000a001', '01900000-0000-7000-8000-00000000a002'),
 ('01900000-0000-7000-8000-00000000e003', '{"slug":"contact","title":"تماس","body":"example@example.invalid"}', 1, 'تماس', '2026-11-01T08:30:00.000Z', '2026-11-01T08:30:00.000Z', '01900000-0000-7000-8000-00000000a001', '01900000-0000-7000-8000-00000000a001');
INSERT INTO site_post (id, data, version, search_key, created_at, updated_at, created_by, updated_by) VALUES
 ('01900000-0000-7000-8000-00000000f001', '{"slug":"first","title":"نخستین نوشته","body":"متن ساختگی نوشته."}', 1, 'نخستین نوشته', '2026-11-05T12:00:00.000Z', '2026-11-05T12:00:00.000Z', '01900000-0000-7000-8000-00000000a002', '01900000-0000-7000-8000-00000000a002'),
 ('01900000-0000-7000-8000-00000000f002', '{"slug":"second","title":"نوشتهٔ دوم","body":"متن ساختگی دیگر."}', 1, 'نوشتهٔ دوم', '2026-11-06T12:00:00.000Z', '2026-11-06T12:00:00.000Z', '01900000-0000-7000-8000-00000000a002', '01900000-0000-7000-8000-00000000a002');
INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at, last_error, created_at, sent_at) VALUES
 ('01900000-0000-7000-8000-000000001001', 'sms', '09120000001', 'پیام آزمایشی ۱', 'sent', 1, '2026-11-07T09:00:00.000Z', NULL, '2026-11-07T09:00:00.000Z', '2026-11-07T09:00:05.000Z'),
 ('01900000-0000-7000-8000-000000001002', 'sms', '09120000002', 'پیام آزمایشی ۲', 'pending', 0, '2026-11-08T09:00:00.000Z', NULL, '2026-11-08T09:00:00.000Z', NULL),
 ('01900000-0000-7000-8000-000000001003', 'bale', 'chat-0003', 'پیام آزمایشی ۳', 'failed', 5, '2026-11-08T10:00:00.000Z', 'provider unreachable', '2026-11-08T08:00:00.000Z', NULL);
INSERT INTO notify_link_codes (code, expires_at, used_at, misses) VALUES ('FAKE-CODE-0001', '2026-11-09T09:00:00.000Z', NULL, 0);
INSERT INTO changeset (id, status, summary, ops, base, proposed_by, conversation_id, created_at, decided_at, decided_by, result) VALUES
 ('01900000-0000-7000-8000-000000002001', 'proposed', 'اصلاح عنوان صفحهٔ درباره', '[{"command":"site_page.update","input":{"id":"01900000-0000-7000-8000-00000000e002"}}]', '{"01900000-0000-7000-8000-00000000e002":2}', 'agent', 'conv-1', '2026-11-09T10:00:00.000Z', NULL, NULL, NULL);
INSERT INTO agent_message (conversation_id, owner, seq, role, content, at) VALUES
 ('conv-1', '01900000-0000-7000-8000-00000000a001', 1, 'user', '{"text":"سلام"}', '2026-11-09T09:58:00.000Z'),
 ('conv-1', '01900000-0000-7000-8000-00000000a001', 2, 'assistant', '{"text":"سلام، چه کمکی می‌کنم؟"}', '2026-11-09T09:58:05.000Z');
INSERT INTO heartbeat (id, at) VALUES (1, '2026-11-09T10:30:00.000Z');
INSERT INTO wallet (id, balance_rial, held_rial, version, created_at) VALUES (1, 499000, 0, 3, '2026-11-01T08:00:00.000Z');
INSERT INTO wallet_hold (id, at, amount_rial, capability, ref, state, expires_at, free, settled_at) VALUES
 (1, '2026-11-10T08:00:00.000Z', 1000, 'ai', 'hold-ref-1', 'captured', '2026-11-10T08:15:00.000Z', 0, '2026-11-10T08:00:03.000Z');
INSERT INTO ledger_entry (id, at, kind, amount_rial, capability, provider, unit, quantity, ref, hold_id, actor, note) VALUES
 (1, '2026-11-01T08:05:00.000Z', 'topup', 500000, NULL, 'zibal', NULL, NULL, 'topup-ref-1', NULL, 'system', 'شارژ آزمایشی'),
 (2, '2026-11-10T08:00:00.000Z', 'hold', 1000, 'ai', NULL, NULL, NULL, 'hold-ref-1', 1, 'system', NULL),
 (3, '2026-11-10T08:00:03.000Z', 'capture', 1000, 'ai', 'avalai', 'token', 850.0, 'hold-ref-1', 1, 'system', NULL);
INSERT INTO wallet_price_list (id, value, version, updated_by, updated_at) VALUES (1, '{"min_charge_rial":500}', 1, 'operator', '2026-11-01T08:00:00.000Z');
INSERT INTO payment_intent (id, at, amount_rial, ref, provider, track_id, state, verified_at, ref_number, card_mask) VALUES
 ('01900000-0000-7000-8000-000000003001', '2026-11-01T08:00:00.000Z', 500000, 'topup-ref-1', 'zibal', '1000001', 'verified', '2026-11-01T08:05:00.000Z', '123456', '603799******0000');
INSERT INTO ai_invocation (id, at, turn_ref, call_index, conversation_id, actor_sub, agent_sub, provider, model, prompt_tokens, completion_tokens, cached_tokens, reasoning_tokens, estimated_cost_rial, actual_cost_rial, list_price_rial, customer_charge_rial, currency, latency_ms, status, error_category, tool_call_names) VALUES
 (1, '2026-11-10T08:00:03.000Z', 'turn-ref-1', 0, 'conv-1', '01900000-0000-7000-8000-00000000a001', 'agent-demo', 'avalai', 'demo-model', 700, 150, 0, 0, 900, 880, 1000, 1000, 'IRR', 1200, 'ok', NULL, '["site_page.update"]');
INSERT INTO bot_turn (key, conversation_id, state, reply_seq, changeset_id, at) VALUES
 ('01900000-0000-7000-8000-00000000a001:turn-ref-1', 'conv-1', 'done', 2, '01900000-0000-7000-8000-000000002001', '2026-11-10T08:00:04.000Z');
INSERT INTO chat_link_code (code_hash, user_id, expires_at, used_at) VALUES
 ('0000000000000000000000000000000000000000000000000000000000000002', '01900000-0000-7000-8000-00000000a001', '2026-11-10T08:10:00.000Z', '2026-11-10T08:01:00.000Z');
INSERT INTO chat_link (id, user_id, external_ref, token_hash, created_at, expires_at, revoked_at, last_used_at) VALUES
 ('01900000-0000-7000-8000-000000004001', '01900000-0000-7000-8000-00000000a001', 'ext-ref-demo', '0000000000000000000000000000000000000000000000000000000000000003', '2026-11-10T08:01:00.000Z', '2026-12-10T08:01:00.000Z', NULL, '2026-11-10T08:05:00.000Z');
INSERT INTO pageview_daily (day, path, referrer_host, views) VALUES
 ('2026-11-08', '/', '', 12), ('2026-11-08', '/about', 'example.invalid', 3),
 ('2026-11-09', '/', '', 15), ('2026-11-09', '/blog/first', '', 7);
"##;

/// `cargo test -p karb-core --test upgrade_fixture -- --ignored regenerate`
/// rewrites the seed from the CURRENT schema (see docs/upgrade-fixture.md).
#[tokio::test]
#[ignore = "run by hand to refresh the seed"]
async fn regenerate() {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    sqlx::raw_sql(sqlx::AssertSqlSafe(ROWS.to_owned()))
        .execute(&pool)
        .await
        .unwrap();
    let mut ctx = Ctx {
        lang: None,
        actor: Actor {
            sub: "01900000-0000-7000-8000-00000000a001".into(),
            username: "admin-demo".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        },
        clock: Arc::new(Tick(AtomicI64::new(0))),
        ids: Arc::new(Seq(AtomicI64::new(9000))),
        cause: None,
    };
    let mut tx = pool.begin().await.unwrap();
    // Take the write lock first, as `eventlog::append` requires.
    sqlx::query("UPDATE heartbeat SET at = at")
        .execute(&mut *tx)
        .await
        .unwrap();
    for (n, (ty, id, ev)) in [
        ("user", "a001", "created"),
        ("user", "a002", "created"),
        ("settings", "site", "updated"),
        ("site_page", "e001", "created"),
        ("site_page", "e002", "created"),
        ("site_page", "e002", "updated"),
        ("site_post", "f001", "created"),
        ("site_post", "f002", "created"),
    ]
    .into_iter()
    .enumerate()
    {
        if n == 5 {
            ctx.actor.sub = "01900000-0000-7000-8000-00000000a002".into();
        }
        eventlog::append(
            &mut tx,
            &ctx,
            Some("fixture.seed"),
            NewEvent {
                entity_type: ty,
                entity_id: id,
                event: ev,
                before: None,
                after: Some(json!({"title": "نمونه"})),
                changed: Some(vec!["title".into()]),
            },
        )
        .await
        .unwrap();
    }
    tx.commit().await.unwrap();

    let latest = db::MIGRATOR.iter().map(|m| m.version).max().unwrap();
    let mut out = format!(
        "-- schema_version: {latest}\n-- Fake rows only. Regenerate: docs/upgrade-fixture.md\n"
    );
    for t in tables(&table_names(&pool).await) {
        let cols: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT name FROM pragma_table_info('{t}')"
        )))
        .fetch_all(&pool)
        .await
        .unwrap();
        let quoted: Vec<String> = cols.iter().map(|c| format!("quote(\"{c}\")")).collect();
        let order: Vec<String> = (1..=cols.len()).map(|i| i.to_string()).collect();
        let sql = format!(
            "SELECT {} FROM {t} ORDER BY {}",
            quoted.join(", "),
            order.join(", ")
        );
        let rows = sqlx::query(sqlx::AssertSqlSafe(sql))
            .fetch_all(&pool)
            .await
            .unwrap();
        for r in rows {
            use sqlx::Row;
            let vals: Vec<String> = (0..cols.len()).map(|i| r.get::<String, _>(i)).collect();
            let names: Vec<String> = cols.iter().map(|c| format!("\"{c}\"")).collect();
            out.push_str(&format!(
                "INSERT OR IGNORE INTO {t} ({}) VALUES ({});\n",
                names.join(", "),
                vals.join(", ")
            ));
        }
    }
    std::fs::write(seed_file(), out).unwrap();
}
