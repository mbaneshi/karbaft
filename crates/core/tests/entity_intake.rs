use karb_core::auth::{Actor, create_user};
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::Entity;
use karb_core::events::{Bus, Event};
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use karb_core::text::{Lang, search_key};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Ticket {
    name: String,
    phone: String,
    #[serde(default)]
    status: String,
}

impl Entity for Ticket {
    const TYPE: &'static str = "ticket";
    const LABEL: &'static str = "تیکت";
    const LABEL_PLURAL: &'static str = "تیکت‌ها";
    const TITLE_FIELD: &'static str = "name";
    const INTAKE_FIELDS: &'static [&'static str] = &["name", "phone"];
    const RETENTION_DAYS: Option<u32> = Some(365);
    const AUDIT_VALUES: &'static [&'static str] = &["name", "phone", "status"];

    /// Records the id in a side table; a ticket named "fail" makes it fail
    /// after that write, so the rollback is observable.
    async fn on_created(
        tx: &mut sqlx::SqliteConnection,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        sqlx::query("INSERT INTO ticket_hook (id) VALUES (?)")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        if data["name"] == "fail" {
            anyhow::bail!("hook failed");
        }
        Ok(())
    }

    fn check(data: &Value) -> Vec<(String, String)> {
        let phone = data["phone"].as_str().unwrap_or("");
        if phone.len() == 11 && phone.chars().all(|c| c.is_ascii_digit()) {
            vec![]
        } else {
            vec![("/phone".to_owned(), "phone".to_owned())]
        }
    }
}

struct Tickets;

impl Module for Tickets {
    fn manifest(&self) -> &'static str {
        r#"
id = "tickets"
version = "0.1.0"
label = "تیکت"
kernel = ">=0.1"
"#
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Ticket>();
    }
}

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Commands,
    registry: ModuleRegistry,
    bus: Bus,
    admin: Ctx,
    visitor: Ctx,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    sqlx::query("CREATE TABLE ticket_hook (id TEXT NOT NULL)")
        .execute(&pool)
        .await
        .unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let bus = Bus::new();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let mut settings = Registry::new();
    let registry = ModuleRegistry::build(
        vec![],
        vec![Box::new(Tickets)],
        pool.clone(),
        &mut settings,
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        bus.clone(),
    )
    .await
    .unwrap();
    T {
        _dir: dir,
        pool,
        commands,
        registry,
        bus,
        admin: Ctx::system(admin),
        visitor: Ctx::system(Actor::visitor(vec!["ticket:intake".into()])),
    }
}

async fn count(pool: &SqlitePool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

#[tokio::test]
async fn intake_command_generated() {
    let t = setup().await;
    let list = t.commands.list();
    let cmd = list
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "ticket.intake")
        .expect("ticket.intake registered");
    assert_eq!(cmd["permission"], "ticket:intake");
    assert_eq!(cmd["autonomy"], json!(Autonomy::Auto));
    assert_eq!(t.registry.intake_perms(), vec!["ticket:intake".to_owned()]);
    let def = t.registry.entity("ticket").unwrap();
    assert_eq!(def.intake_fields, ["name", "phone"]);
    assert_eq!(def.retention_days, Some(365));
}

#[tokio::test]
async fn intake_perms_skip_disabled_modules() {
    let t = setup().await;
    t.commands
        .run(
            &t.admin,
            "modules.set_enabled",
            json!({"module": "tickets", "enabled": false}),
        )
        .await
        .unwrap();
    assert!(t.registry.intake_perms().is_empty());
}

#[tokio::test]
async fn intake_drops_non_intake_fields() {
    let t = setup().await;
    let out = t
        .commands
        .run(
            &t.visitor,
            "ticket.intake",
            json!({"data": {"name": "علی", "phone": "09120000000", "status": "won"}}),
        )
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap();
    let text: String = sqlx::query_scalar("SELECT data FROM tickets_ticket WHERE id = ?")
        .bind(id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    let data: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(data["status"], "");
    assert_eq!(data["name"], "علی");
    let kind: String = sqlx::query_scalar("SELECT actor_kind FROM event_log WHERE entity_id = ?")
        .bind(id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(kind, "visitor");
}

#[tokio::test]
async fn visitor_cannot_create_or_read() {
    let t = setup().await;
    let r = t
        .commands
        .run(
            &t.visitor,
            "ticket.create",
            json!({"data": {"name": "a", "phone": "09120000000"}}),
        )
        .await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })), "{r:?}");
    assert!(!t.visitor.actor.can("ticket:read"));
    assert_eq!(t.visitor.actor.sub, "visitor");
    assert_eq!(t.visitor.actor.username, "visitor");
}

#[tokio::test]
async fn on_created_runs_in_tx() {
    let t = setup().await;
    let r = t
        .commands
        .run(
            &t.visitor,
            "ticket.intake",
            json!({"data": {"name": "fail", "phone": "09120000000"}}),
        )
        .await;
    assert!(r.is_err());
    assert_eq!(
        count(&t.pool, "SELECT COUNT(*) FROM tickets_ticket").await,
        0
    );
    assert_eq!(
        count(
            &t.pool,
            "SELECT COUNT(*) FROM event_log WHERE entity_type = 'ticket'"
        )
        .await,
        0
    );
    assert_eq!(count(&t.pool, "SELECT COUNT(*) FROM ticket_hook").await, 0);
    // and the happy path does run the hook
    t.commands
        .run(
            &t.visitor,
            "ticket.intake",
            json!({"data": {"name": "ok", "phone": "09120000000"}}),
        )
        .await
        .unwrap();
    assert_eq!(count(&t.pool, "SELECT COUNT(*) FROM ticket_hook").await, 1);
}

#[tokio::test]
async fn check_errors_surface_as_field_errors() {
    let t = setup().await;
    let r = t
        .commands
        .run(
            &t.visitor,
            "ticket.intake",
            json!({"data": {"name": "a", "phone": "123"}}),
        )
        .await;
    match r {
        Err(CommandError::Invalid(e)) => {
            assert_eq!(
                e.codes.get("/data/phone").map(String::as_str),
                Some("phone")
            );
        }
        other => panic!("expected Invalid, got {other:?}"),
    }
    assert_eq!(
        count(&t.pool, "SELECT COUNT(*) FROM tickets_ticket").await,
        0
    );
}

#[tokio::test]
async fn entity_changed_emitted_after_commit() {
    let t = setup().await;
    let mut rx = t.bus.subscribe();
    let r = t
        .commands
        .run(
            &t.visitor,
            "ticket.intake",
            json!({"data": {"name": "fail", "phone": "09120000000"}}),
        )
        .await;
    assert!(r.is_err());
    assert!(rx.try_recv().is_err(), "no event for a rolled-back create");
    let out = t
        .commands
        .run(
            &t.visitor,
            "ticket.intake",
            json!({"data": {"name": "a", "phone": "09120000000"}}),
        )
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    assert_eq!(
        rx.try_recv().unwrap(),
        Event::EntityChanged {
            type_: "ticket".into(),
            id: id.clone(),
            event: "created".into(),
        }
    );
    t.commands
        .run(
            &t.admin,
            "ticket.update",
            json!({"id": id, "data": {"name": "b", "phone": "09120000000"}, "version": 1}),
        )
        .await
        .unwrap();
    t.commands
        .run(&t.admin, "ticket.delete", json!({"id": id, "version": 2}))
        .await
        .unwrap();
    for verb in ["updated", "deleted"] {
        assert_eq!(
            rx.try_recv().unwrap(),
            Event::EntityChanged {
                type_: "ticket".into(),
                id: id.clone(),
                event: verb.into(),
            }
        );
    }
}

#[tokio::test]
async fn revisions_newest_first() {
    let t = setup().await;
    let ticket = |name: &str| json!({"name": name, "phone": "09120000000", "status": ""});
    let out = t
        .commands
        .run(&t.admin, "ticket.create", json!({"data": ticket("a")}))
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    for (v, name) in [(1, "b"), (2, "c")] {
        t.commands
            .run(
                &t.admin,
                "ticket.update",
                json!({"id": id, "data": ticket(name), "version": v}),
            )
            .await
            .unwrap();
    }
    let def = t.registry.entity("ticket").unwrap();
    let store = karb_core::entity::EntityStore::new(t.pool.clone(), Bus::new());
    let revs = store.revisions(&def, &id).await.unwrap();
    assert_eq!(
        revs.iter().map(|r| r.version).collect::<Vec<_>>(),
        [3, 2, 1]
    );
    assert_eq!(
        revs.iter().map(|r| r.event.as_str()).collect::<Vec<_>>(),
        ["updated", "updated", "created"]
    );
    assert_eq!(revs[0].data, Some(ticket("c")));
    assert_eq!(revs[1].data, Some(ticket("b")));
    assert_eq!(revs[2].data, Some(ticket("a")));
    assert_eq!(revs[0].actor, t.admin.actor.sub);
}

#[tokio::test]
async fn visitor_runs_only_auto_commands() {
    let t = setup().await;
    let out = t
        .commands
        .run(
            &t.admin,
            "ticket.create",
            json!({"data": {"name": "a", "phone": "09120000000", "status": ""}}),
        )
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap();
    // Even holding the permission, a visitor may not run an `Ask` command.
    let visitor = Ctx::system(Actor::visitor(vec!["ticket:write".into()]));
    let r = t
        .commands
        .run(&visitor, "ticket.delete", json!({"id": id, "version": 1}))
        .await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })), "{r:?}");
    assert_eq!(
        count(&t.pool, "SELECT COUNT(*) FROM tickets_ticket").await,
        1
    );
}

/// Runs by itself and names no caller, so it takes people, agents and jobs.
struct Note;

#[async_trait::async_trait]
impl Command for Note {
    const NAME: &'static str = "ticket.note";
    const DESCRIPTION: &'static str = "Answer ok.";
    const PERMISSION: &'static str = "ticket:write";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = Value;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, _input: Value) -> Result<Value, CommandError> {
        Ok(json!({"ok": true}))
    }
}

#[tokio::test]
async fn a_visitor_is_refused_an_auto_command_that_does_not_name_visitors() {
    let mut t = setup().await;
    t.commands.register(Note);
    let run = |ctx: Ctx| {
        let commands = &t.commands;
        async move { commands.run(&ctx, "ticket.note", json!({})).await }
    };
    // The command itself runs: what refuses below is who is calling.
    assert_eq!(run(t.admin.clone()).await.unwrap(), json!({"ok": true}));
    let visitor = Ctx::system(Actor::visitor(vec!["ticket:write".into()]));
    let r = run(visitor).await;
    assert!(matches!(r, Err(CommandError::Forbidden { .. })), "{r:?}");
}

fn in_language(base: &Ctx, lang: Option<Lang>) -> Ctx {
    let mut c = base.clone();
    c.lang = lang;
    c
}

async fn intake_name(t: &T, lang: Option<Lang>, name: &str) -> (String, String) {
    let out = t
        .commands
        .run(
            &in_language(&t.visitor, lang),
            "ticket.intake",
            json!({"data": {"name": name, "phone": "09120000000"}}),
        )
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    let (data, key): (String, String) =
        sqlx::query_as("SELECT data, search_key FROM tickets_ticket WHERE id = ?")
            .bind(&id)
            .fetch_one(&t.pool)
            .await
            .unwrap();
    let data: Value = serde_json::from_str(&data).unwrap();
    (data["name"].as_str().unwrap().to_owned(), key)
}

#[tokio::test]
async fn intake_in_arabic_is_stored_as_typed() {
    let t = setup().await;
    let (name, _) = intake_name(&t, Some(Lang::Ar), "علي كريم").await;
    assert_eq!(name, "علي كريم");
}

#[tokio::test]
async fn intake_without_language_normalises_as_before() {
    let t = setup().await;
    let (name, _) = intake_name(&t, None, "علي كريم").await;
    assert_eq!(name, "علی کریم");
}

#[tokio::test]
async fn search_finds_arabic_with_either_letter_form() {
    let t = setup().await;
    let (_, key) = intake_name(&t, Some(Lang::Ar), "علي كريم").await;
    assert_eq!(key, search_key("علی کریم"));
    assert_eq!(key, search_key("علي كريم"));
}

async fn language_rows(t: &T) -> i64 {
    count(&t.pool, "SELECT COUNT(*) FROM record_language").await
}

#[tokio::test]
async fn owner_edit_keeps_a_visitors_arabic() {
    let t = setup().await;
    let out = t
        .commands
        .run(
            &in_language(&t.visitor, Some(Lang::Ar)),
            "ticket.intake",
            json!({"data": {"name": "علي كريم", "phone": "09120000000"}}),
        )
        .await
        .unwrap();
    t.commands
        .run(
            &t.admin,
            "ticket.update",
            json!({"id": out["id"], "version": out["version"], "data": {
                "name": "علي كريم", "phone": "09120000000", "status": "contacted"}}),
        )
        .await
        .unwrap();
    let data: String = sqlx::query_scalar("SELECT data FROM tickets_ticket WHERE id = ?")
        .bind(out["id"].as_str().unwrap())
        .fetch_one(&t.pool)
        .await
        .unwrap();
    let data: Value = serde_json::from_str(&data).unwrap();
    assert_eq!(data["name"], "علي كريم");
    assert_eq!(data["status"], "contacted");
}

#[tokio::test]
async fn persian_records_write_no_language_row() {
    let t = setup().await;
    intake_name(&t, None, "علی").await;
    intake_name(&t, Some(Lang::Fa), "رضا").await;
    assert_eq!(language_rows(&t).await, 0);
}

#[tokio::test]
async fn removing_a_record_removes_its_language() {
    let t = setup().await;
    let mut ids = vec![];
    for _ in 0..2 {
        let out = t
            .commands
            .run(
                &in_language(&t.visitor, Some(Lang::Ar)),
                "ticket.intake",
                json!({"data": {"name": "علي", "phone": "09120000000"}}),
            )
            .await
            .unwrap();
        ids.push(out);
    }
    assert_eq!(language_rows(&t).await, 2);
    t.commands
        .run(
            &t.admin,
            "ticket.delete",
            json!({"id": ids[0]["id"], "version": ids[0]["version"]}),
        )
        .await
        .unwrap();
    t.commands
        .run(&t.admin, "ticket.erase", json!({"id": ids[1]["id"]}))
        .await
        .unwrap();
    assert_eq!(language_rows(&t).await, 0);
}
