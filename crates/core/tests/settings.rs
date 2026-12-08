use ground_core::auth::{Actor, ActorKind};
use ground_core::command::{CommandError, Commands};
use ground_core::ctx::Ctx as ActCtx;
use ground_core::db;
use ground_core::events::{Bus, Event};
use ground_core::policy::RolePolicy;
use ground_core::settings::commands::UpdateSettings;
use ground_core::settings::site::SiteSettings;
use ground_core::settings::{Registry, SettingsError, SettingsStore};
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
