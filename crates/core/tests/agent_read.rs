//! Generated reads for agents: a record marks the fields an agent may read
//! (`x-agent` in its schema) and gets `<type>.read` and `<type>.find`. The
//! answer holds only the marked fields; the audit event holds field names.

use karb_core::auth::{Actor, create_user};
use karb_core::command::{Autonomy, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::{Entity, EntityDef, EntityStore, crud_commands};
use karb_core::events::Bus;
use karb_core::policy::RolePolicy;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

/// A request from a person: the name and phone are personal, the topic and
/// status are what an agent needs to work on it.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Ticket {
    name: String,
    #[schemars(extend("x-type" = "phone"))]
    phone: String,
    #[schemars(extend("x-agent" = true))]
    topic: String,
    #[schemars(extend("x-agent" = true))]
    status: String,
    #[schemars(extend("x-agent" = true))]
    urgent: bool,
    #[serde(default)]
    #[schemars(extend("x-agent" = true))]
    priority: i64,
}

impl Entity for Ticket {
    const TYPE: &'static str = "ticket";
    const LABEL: &'static str = "درخواست";
    const LABEL_PLURAL: &'static str = "درخواست‌ها";
    const TITLE_FIELD: &'static str = "name";
}

/// No field marked: no generated read.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Memo {
    text: String,
}

impl Entity for Memo {
    const TYPE: &'static str = "memo";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "text";
}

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

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Commands,
    admin: Ctx,
    ids: Vec<String>,
}

fn ticket(name: &str, topic: &str, status: &str, urgent: bool) -> Value {
    json!({"data": {"name": name, "phone": "09121234567", "topic": topic, "status": status, "urgent": urgent}})
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", &test_password(), "admin")
        .await
        .unwrap();
    let store = EntityStore::new(pool.clone(), Bus::new());
    let mut commands = Commands::new(Arc::new(RolePolicy));
    for def in [
        Arc::new(EntityDef::of::<Ticket>("test")),
        Arc::new(EntityDef::of::<Memo>("test")),
    ] {
        store.ensure_table(&def).await.unwrap();
        for c in crud_commands(def.clone(), store.clone()) {
            commands.register_erased(c);
        }
    }
    let admin = Ctx::system(admin);
    let mut ids = Vec::new();
    for t in [
        ticket("مریم رضایی", "قیمت ایمپلنت", "new", true),
        ticket("علی احمدی", "ساعت کاری", "new", false),
        ticket("سارا کریمی", "قیمت ایمپلنت", "answered", false),
    ] {
        let out = commands.run(&admin, "ticket.create", t).await.unwrap();
        ids.push(out["id"].as_str().unwrap().to_owned());
    }
    T {
        _dir: dir,
        pool,
        commands,
        admin,
        ids,
    }
}

fn agent(t: &T, perms: &[&str]) -> Ctx {
    let mut actor = Actor::agent_for(&t.admin.actor);
    actor.perms = perms.iter().map(|p| (*p).to_owned()).collect();
    Ctx::system(actor)
}

async fn last_event(
    pool: &SqlitePool,
) -> (
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    sqlx::query_as(
        "SELECT event, entity_id, before, after, changed FROM event_log ORDER BY seq DESC LIMIT 1",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn only_a_record_with_a_marked_field_gets_the_generated_reads() {
    let t = setup().await;
    assert_eq!(t.commands.autonomy("ticket.read"), Some(Autonomy::Auto));
    assert_eq!(t.commands.autonomy("ticket.find"), Some(Autonomy::Auto));
    assert_eq!(t.commands.autonomy("memo.read"), None);
    assert_eq!(t.commands.autonomy("memo.find"), None);
}

#[tokio::test]
async fn an_agent_reads_only_the_marked_fields() {
    let t = setup().await;
    let a = agent(&t, &["ticket:read"]);
    let out = t
        .commands
        .run(&a, "ticket.read", json!({"id": t.ids[0]}))
        .await
        .unwrap();
    assert_eq!(
        out,
        json!({"id": t.ids[0], "data": {"topic": "قیمت ایمپلنت", "status": "new", "urgent": true, "priority": 0}})
    );
    // No name and no phone, anywhere in the answer; its random id may hold
    // four digits by chance.
    let text = out.to_string().replace(t.ids[0].as_str(), "");
    assert!(!text.contains("مریم") && !text.contains("0912"), "{text}");
    let err = t
        .commands
        .run(&a, "ticket.read", json!({"id": "missing"}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::EntityNotFound));
}

#[tokio::test]
async fn find_filters_on_marked_fields_newest_first() {
    let t = setup().await;
    let a = agent(&t, &["ticket:read"]);
    let out = t
        .commands
        .run(&a, "ticket.find", json!({"where": {"status": "new"}}))
        .await
        .unwrap();
    let items = out["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["id"], json!(t.ids[1]));
    assert_eq!(items[1]["id"], json!(t.ids[0]));
    assert_eq!(
        items[0]["data"],
        json!({"topic": "ساعت کاری", "status": "new", "urgent": false, "priority": 0})
    );
    // Two conditions, one of them a boolean.
    let out = t
        .commands
        .run(
            &a,
            "ticket.find",
            json!({"where": {"topic": "قیمت ایمپلنت", "urgent": false}}),
        )
        .await
        .unwrap();
    let items = out["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], json!(t.ids[2]));
    // No condition: everything, up to the limit.
    let out = t
        .commands
        .run(&a, "ticket.find", json!({"limit": 2}))
        .await
        .unwrap();
    assert_eq!(out["items"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn a_field_that_is_not_marked_cannot_be_searched() {
    let t = setup().await;
    let a = agent(&t, &["ticket:read"]);
    // Otherwise a search would tell whether a phone or a name is on file.
    for filter in [
        json!({"phone": "09121234567"}),
        json!({"name": "مریم رضایی"}),
    ] {
        let err = t
            .commands
            .run(&a, "ticket.find", json!({"where": filter}))
            .await
            .unwrap_err();
        let CommandError::Invalid(errors) = err else {
            panic!("expected a refused filter, got {err:?}");
        };
        assert!(format!("{errors:?}").contains("field.not_readable"));
    }
    // A value that is not a plain one is refused too.
    let err = t
        .commands
        .run(
            &a,
            "ticket.find",
            json!({"where": {"status": {"like": "n%"}}}),
        )
        .await
        .unwrap_err();
    let CommandError::Invalid(errors) = err else {
        panic!("expected a refused value, got {err:?}");
    };
    assert!(format!("{errors:?}").contains("value.plain"));
    // The limit is 1 to 50.
    for limit in [0, 51] {
        let err = t
            .commands
            .run(&a, "ticket.find", json!({"limit": limit}))
            .await
            .unwrap_err();
        assert!(matches!(err, CommandError::Invalid(_)), "limit {limit}");
    }
}

#[tokio::test]
async fn find_compares_numbers_as_numbers() {
    let t = setup().await;
    let a = agent(&t, &["ticket:read"]);
    let id = t.ids[0].clone();
    t.commands
        .run(
            &t.admin,
            "ticket.update",
            json!({"id": id, "version": 1, "data": {
                "name": "مریم رضایی", "phone": "09121234567", "topic": "قیمت ایمپلنت",
                "status": "new", "urgent": true, "priority": 3}}),
        )
        .await
        .unwrap();
    let out = t
        .commands
        .run(&a, "ticket.find", json!({"where": {"priority": 3}}))
        .await
        .unwrap();
    let items = out["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], json!(id));
    // A number written as text is another value.
    let out = t
        .commands
        .run(&a, "ticket.find", json!({"where": {"priority": "3"}}))
        .await
        .unwrap();
    assert!(out["items"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn the_reads_need_the_types_read_permission_and_refuse_a_visitor() {
    let t = setup().await;
    let err = t
        .commands
        .run(
            &agent(&t, &["ticket:write"]),
            "ticket.read",
            json!({"id": t.ids[0]}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }));
    let visitor = Ctx::system(Actor::visitor(vec!["ticket:read".to_owned()]));
    for (name, input) in [
        ("ticket.read", json!({"id": t.ids[0]})),
        ("ticket.find", json!({})),
    ] {
        let err = t.commands.run(&visitor, name, input).await.unwrap_err();
        assert!(matches!(err, CommandError::Forbidden { .. }), "{name}");
    }
}

#[tokio::test]
async fn each_read_is_audited_with_field_names_and_no_values() {
    let t = setup().await;
    let a = agent(&t, &["ticket:read"]);
    t.commands
        .run(&a, "ticket.read", json!({"id": t.ids[0]}))
        .await
        .unwrap();
    let (event, entity_id, before, after, changed) = last_event(&t.pool).await;
    assert_eq!(event, "ticket.read");
    assert_eq!(entity_id, t.ids[0]);
    assert_eq!((before, after), (None, None));
    let fields: Vec<String> = serde_json::from_str(&changed.unwrap()).unwrap();
    assert_eq!(fields, ["priority", "status", "topic", "urgent"]);

    t.commands
        .run(&a, "ticket.find", json!({"where": {"status": "new"}}))
        .await
        .unwrap();
    let (event, entity_id, before, after, changed) = last_event(&t.pool).await;
    assert_eq!(event, "ticket.found");
    assert_eq!(entity_id, "*");
    assert_eq!(before, None);
    // How many, and which fields were searched on: never the values.
    let after: Value = serde_json::from_str(&after.unwrap()).unwrap();
    assert_eq!(after, json!({"count": 2, "where": ["status"]}));
    assert!(changed.is_some());
    let all: String = sqlx::query_scalar(
        "SELECT group_concat(COALESCE(after, '') || COALESCE(changed, ''), ' ') FROM event_log
         WHERE event IN ('ticket.read', 'ticket.found')",
    )
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert!(!all.contains("ایمپلنت") && !all.contains("new"), "{all}");
}
