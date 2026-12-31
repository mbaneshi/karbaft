use karb_core::auth::{Actor, ActorKind};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx as ActCtx;
use karb_core::db;
use karb_core::events::{Bus, Event};
use karb_core::policy::RolePolicy;
use karb_core::settings::commands::UpdateSettings;
use karb_core::settings::languages::Languages;
use karb_core::settings::{Registry, SettingsError, SettingsStore};
use karb_pages::settings::layout::LayoutSettings;
use karb_pages::settings::site::SiteSettings;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::broadcast::{Receiver, error::TryRecvError};

struct Ctx {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    store: SettingsStore,
    commands: Commands,
    admin: ActCtx,
    rx: Receiver<Event>,
}

async fn ctx() -> Ctx {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    // Hand-built, not `create_user` (whose `user.created` event these
    // tests would have to skip).
    let admin = Actor {
        sub: "admin-1".into(),
        username: "admin".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    };
    let mut registry = Registry::new();
    registry.register::<SiteSettings>();
    registry.register::<Languages>();
    registry.register::<LayoutSettings>();
    let bus = Bus::new();
    let rx = bus.subscribe();
    let store = SettingsStore::new(pool.clone(), Arc::new(registry), bus);
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(UpdateSettings::new(store.clone()));
    Ctx {
        _dir: dir,
        pool,
        store,
        commands,
        admin: ActCtx::system(admin),
        rx,
    }
}

fn site(name: &str) -> Value {
    json!({
        "name": name,
        "tagline": "",
        "primary_color": "#16235A",
        "show_tagline": true
    })
}

impl Ctx {
    /// Writes through the only supported path: the `settings.update` command.
    async fn put(&self, group: &str, value: Value, version: i64) -> Result<i64, CommandError> {
        let out = self
            .commands
            .run(
                &self.admin,
                "settings.update",
                json!({ "group": group, "value": value, "version": version }),
            )
            .await?;
        Ok(out["version"].as_i64().unwrap())
    }
}

async fn count(pool: &SqlitePool, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn get_unknown_group() {
    let c = ctx().await;
    assert!(matches!(
        c.store.get("nope").await,
        Err(SettingsError::UnknownGroup)
    ));
}

#[tokio::test]
async fn get_default_is_version_0() {
    let c = ctx().await;
    let (v, version) = c.store.get("site").await.unwrap();
    assert_eq!(v["name"], "سایت من");
    assert_eq!(version, 0);
}

#[tokio::test]
async fn put_then_get() {
    let c = ctx().await;
    let v = c.put("site", site("دفتر نقشه‌برداری"), 0).await.unwrap();
    assert_eq!(v, 1);
    let (got, version) = c.store.get("site").await.unwrap();
    assert_eq!(got["name"], "دفتر نقشه‌برداری");
    assert_eq!(version, 1);
    let typed: SiteSettings = c.store.get_typed().await.unwrap();
    assert_eq!(typed.name, "دفتر نقشه‌برداری");
}

#[tokio::test]
async fn put_with_stale_version_conflicts() {
    let c = ctx().await;
    c.put("site", site("اول"), 0).await.unwrap();
    let r = c.put("site", site("دوم"), 0).await;
    assert!(matches!(r, Err(CommandError::Conflict { current: 1 })));
    let (got, _) = c.store.get("site").await.unwrap();
    assert_eq!(got["name"], "اول");
}

#[tokio::test]
async fn put_invalid_is_rejected_without_side_effects() {
    let mut c = ctx().await;
    let mut bad_name = site("x");
    bad_name["name"] = json!("");
    let mut bad_color = site("x");
    bad_color["primary_color"] = json!("red");
    let mut unknown = site("x");
    unknown["foo"] = json!(1);

    let mut wrong_name_type = site("x");
    wrong_name_type["name"] = json!(5);
    let mut wrong_flag_type = site("x");
    wrong_flag_type["show_tagline"] = json!("yes");

    for (value, key) in [
        (bad_name, Some("/name")),
        (bad_color, Some("/primary_color")),
        (unknown, None),
        (wrong_name_type, Some("/name")),
        (wrong_flag_type, Some("/show_tagline")),
    ] {
        let r = c.put("site", value, 0).await;
        match r {
            Err(CommandError::Invalid(errs)) => {
                if let Some(k) = key {
                    assert!(errs.contains_key(k), "expected {k} in {errs:?}");
                } else {
                    assert!(errs.contains_key(""), "expected root key in {errs:?}");
                }
            }
            other => panic!("expected Invalid, got {other:?}"),
        }
    }
    assert_eq!(count(&c.pool, "settings").await, 0);
    assert_eq!(count(&c.pool, "revisions").await, 0);
    assert_eq!(count(&c.pool, "event_log").await, 0);
    assert!(matches!(c.rx.try_recv(), Err(TryRecvError::Empty)));
}

#[tokio::test]
async fn put_writes_audit_and_revision() {
    let c = ctx().await;
    c.put("site", site("x"), 0).await.unwrap();
    let audit: Vec<(String, String)> = sqlx::query_as("SELECT actor, action FROM audit_view")
        .fetch_all(&c.pool)
        .await
        .unwrap();
    assert_eq!(
        audit,
        vec![(c.admin.actor.sub.clone(), "settings.updated".to_string())]
    );
    assert_eq!(count(&c.pool, "audit").await, 0, "old audit table is dead");
    let revs: Vec<(String, String, i64, String)> =
        sqlx::query_as("SELECT entity, entity_id, version, author FROM revisions")
            .fetch_all(&c.pool)
            .await
            .unwrap();
    assert_eq!(
        revs,
        vec![(
            "settings".into(),
            "site".into(),
            1,
            c.admin.actor.sub.clone()
        )]
    );
}

#[tokio::test]
async fn put_emits_event_after_commit() {
    let mut c = ctx().await;
    c.put("site", site("x"), 0).await.unwrap();
    assert_eq!(
        c.rx.try_recv().unwrap(),
        Event::SettingsChanged {
            group: "site".into()
        }
    );
}

#[tokio::test]
async fn schemas_expose_ui_metadata() {
    let mut registry = Registry::new();
    registry.register::<SiteSettings>();
    let s = registry.schemas();
    let name = &s["groups"][0]["schema"]["properties"]["name"];
    assert_eq!(name["x-widget"], "text");
    assert_eq!(name["x-label"], "نام سایت");
    assert_eq!(s["groups"][0]["group"], "site");
    assert_eq!(s["groups"][0]["schema"]["additionalProperties"], false);
}

#[tokio::test]
async fn arabic_letters_are_normalized_before_storing() {
    let c = ctx().await;
    c.put("site", site("علي و كتاب ۱۴۰۵"), 0).await.unwrap();
    let (got, _) = c.store.get("site").await.unwrap();
    assert_eq!(got["name"], "علی و کتاب ۱۴۰۵");
    let after: String = sqlx::query_scalar("SELECT after FROM event_log")
        .fetch_one(&c.pool)
        .await
        .unwrap();
    assert!(after.contains("علی و کتاب"));
}

#[tokio::test]
async fn arabic_base_stores_settings_as_typed() {
    let c = ctx().await;
    c.put("languages", json!({"base": "ar", "enabled": []}), 0)
        .await
        .unwrap();
    c.put("site", site("علي"), 0).await.unwrap();
    let (got, _) = c.store.get("site").await.unwrap();
    assert_eq!(got["name"], "علي");
}

#[tokio::test]
async fn default_base_normalises_as_before() {
    let c = ctx().await;
    c.put("site", site("علي"), 0).await.unwrap();
    let (got, _) = c.store.get("site").await.unwrap();
    assert_eq!(got["name"], "علی");
}

#[tokio::test]
async fn unreadable_languages_row_means_persian() {
    let c = ctx().await;
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('languages', 'not json', 1, 'x', '2026-01-01T00:00:00.000Z')"#,
    )
    .execute(&c.pool)
    .await
    .unwrap();
    c.put("site", site("علي"), 0).await.unwrap();
    let (got, _) = c.store.get("site").await.unwrap();
    assert_eq!(got["name"], "علی");
}

#[tokio::test]
async fn enabled_refuses_base_and_duplicates() {
    let c = ctx().await;
    for bad in [
        json!({"base": "fa", "enabled": ["fa"]}),
        json!({"base": "fa", "enabled": ["ar", "ar"]}),
    ] {
        match c.put("languages", bad, 0).await {
            Err(CommandError::Invalid(e)) => assert!(e.codes.contains_key("/enabled"), "{e:?}"),
            other => panic!("expected Invalid at /enabled, got {other:?}"),
        }
    }
}

#[tokio::test]
async fn persian_may_be_a_second_language() {
    // An English-first or Arabic-first site offers Persian under `/fa`.
    let c = ctx().await;
    c.put(
        "languages",
        json!({"base": "en", "enabled": ["fa", "ar"]}),
        0,
    )
    .await
    .unwrap();
    let (got, _) = c.store.get("languages").await.unwrap();
    assert_eq!(got["enabled"], json!(["fa", "ar"]));
}

#[test]
fn a_group_with_nothing_to_edit_is_not_listed() {
    let mut registry = Registry::new();
    registry.register::<SiteSettings>();
    registry.register::<Languages>();
    let listed: Vec<String> = registry.schemas()["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["group"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(listed, ["site"]);
}

#[tokio::test]
async fn the_layout_switch_is_off_by_default_and_saves() {
    // The page builder's switch (UI primitives stage 5b-2): no row is off.
    let c = ctx().await;
    let mut conn = c.pool.acquire().await.unwrap();
    assert!(!karb_core::settings::layout_on_in(&mut conn).await.unwrap());
    drop(conn);
    assert_eq!(
        c.put("layout", json!({"enabled": true}), 0).await.unwrap(),
        1
    );
    let mut conn = c.pool.acquire().await.unwrap();
    assert!(karb_core::settings::layout_on_in(&mut conn).await.unwrap());
    drop(conn);
    match c.put("layout", json!({"enabled": true, "x": 1}), 1).await {
        Err(CommandError::Invalid(_)) => {}
        other => panic!("expected Invalid, got {other:?}"),
    }
    let typed: LayoutSettings = c.store.get_typed().await.unwrap();
    assert!(typed.enabled);
}

/// The config's time zone reaches the database, follows a change of the
/// config, and leaves no row for Tehran.
#[tokio::test]
async fn the_sites_time_zone_is_read_from_the_database() {
    use chrono_tz::{Asia::Tehran, Europe::Lisbon, Tz};
    use karb_core::settings::{store_zone, zone_in};
    let c = ctx().await;
    let mut conn = c.pool.acquire().await.unwrap();
    assert_eq!(zone_in(&mut conn).await.unwrap(), Tehran);
    for (zone, rows) in [(Lisbon, 1), (Tz::Europe__Berlin, 1), (Tehran, 0)] {
        store_zone(&c.pool, zone).await.unwrap();
        assert_eq!(zone_in(&mut conn).await.unwrap(), zone);
        let n: i64 =
            sqlx::query_scalar(r#"SELECT COUNT(*) FROM settings WHERE "group" = 'timezone'"#)
                .fetch_one(&c.pool)
                .await
                .unwrap();
        assert_eq!(n, rows, "{zone}");
    }
}
