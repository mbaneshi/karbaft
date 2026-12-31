use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::{Entity, EntityDef, EntityStore, ListOrder, crud_commands};
use karb_core::eventlog;
use karb_core::events::Bus;
use karb_core::policy::RolePolicy;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    title: String,
    body: String,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "title";
}

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    store: EntityStore,
    def: Arc<EntityDef>,
    commands: Commands,
    admin: Ctx,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let admin = create_user(&pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let def = Arc::new(EntityDef::of::<Note>("test"));
    let store = EntityStore::new(pool.clone(), Bus::new());
    store.ensure_table(&def).await.unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    for c in crud_commands(def.clone(), store.clone()) {
        commands.register_erased(c);
    }
    T {
        _dir: dir,
        pool,
        store,
        def,
        commands,
        admin: Ctx::system(admin),
    }
}

fn note(title: &str) -> Value {
    json!({"title": title, "body": "b"})
}

#[tokio::test]
async fn create_get_list_roundtrip() {
    let t = setup().await;
    let out = t
        .commands
        .run(&t.admin, "note.create", json!({"data": note("hello")}))
        .await
        .unwrap();
    assert_eq!(out["version"], 1);
    let id = out["id"].as_str().unwrap();
    let got = t.store.get(&t.def, id).await.unwrap().unwrap();
    assert_eq!(got["data"], note("hello"));
    assert_eq!(got["version"], 1);
    let list = t.store.list(&t.def, None, None, 10).await.unwrap();
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(list["items"][0]["id"], id);
    assert!(list["next"].is_null());
}

#[tokio::test]
async fn update_with_stale_version_conflicts() {
    let t = setup().await;
    let out = t
        .commands
        .run(&t.admin, "note.create", json!({"data": note("a")}))
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    let upd = |title: &str| json!({"id": id, "data": note(title), "version": 1});
    let r = t
        .commands
        .run(&t.admin, "note.update", upd("b"))
        .await
        .unwrap();
    assert_eq!(r["version"], 2);
    let r = t.commands.run(&t.admin, "note.update", upd("c")).await;
    assert!(matches!(
        r,
        Err(CommandError::EntityConflict { current: 2 })
    ));
    let got = t.store.get(&t.def, &id).await.unwrap().unwrap();
    assert_eq!(got["version"], 2);
    assert_eq!(got["data"]["title"], "b");
}

#[tokio::test]
async fn missing_row_is_not_found() {
    let t = setup().await;
    let r = t
        .commands
        .run(
            &t.admin,
            "note.update",
            json!({"id": "nope", "data": note("a"), "version": 1}),
        )
        .await;
    assert!(matches!(r, Err(CommandError::EntityNotFound)));
    let r = t
        .commands
        .run(&t.admin, "note.delete", json!({"id": "nope", "version": 1}))
        .await;
    assert!(matches!(r, Err(CommandError::EntityNotFound)));
}

#[tokio::test]
async fn invalid_data_is_field_errors() {
    let t = setup().await;
    let r = t
        .commands
        .run(&t.admin, "note.create", json!({"data": {"body": "x"}}))
        .await;
    match r {
        Err(CommandError::Invalid(e)) => {
            assert_eq!(
                e.codes.get("/data/title").map(String::as_str),
                Some("required")
            );
        }
        other => panic!("expected Invalid, got {other:?}"),
    }
    let list = t.store.list(&t.def, None, None, 10).await.unwrap();
    assert!(list["items"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn persian_is_normalized_and_searchable() {
    let t = setup().await;
    let out = t
        .commands
        .run(&t.admin, "note.create", json!({"data": note("كتاب علي")}))
        .await
        .unwrap();
    let got = t
        .store
        .get(&t.def, out["id"].as_str().unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(got["data"]["title"], "کتاب علی");
    for q in ["کتاب", "كتاب"] {
        let list = t.store.list(&t.def, Some(q), None, 10).await.unwrap();
        assert_eq!(list["items"].as_array().unwrap().len(), 1, "q={q}");
    }
    let list = t.store.list(&t.def, Some("zzz"), None, 10).await.unwrap();
    assert!(list["items"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn list_paginates_newest_first() {
    let t = setup().await;
    let mut ids = vec![];
    for i in 0..3 {
        let out = t
            .commands
            .run(
                &t.admin,
                "note.create",
                json!({"data": note(&format!("n{i}"))}),
            )
            .await
            .unwrap();
        ids.push(out["id"].as_str().unwrap().to_owned());
    }
    let p1 = t.store.list(&t.def, None, None, 2).await.unwrap();
    assert_eq!(p1["items"].as_array().unwrap().len(), 2);
    assert_eq!(p1["items"][0]["id"], ids[2]);
    let next = p1["next"].as_str().unwrap();
    let p2 = t.store.list(&t.def, None, Some(next), 2).await.unwrap();
    assert_eq!(p2["items"].as_array().unwrap().len(), 1);
    assert_eq!(p2["items"][0]["id"], ids[0]);
    assert!(p2["next"].is_null());
}

#[tokio::test]
async fn list_orders_by_last_change_with_keyset_paging() {
    let t = setup().await;
    let mut ids = vec![];
    for (i, at) in ["2026-01-03", "2026-01-01", "2026-01-02"]
        .iter()
        .enumerate()
    {
        let out = t
            .commands
            .run(
                &t.admin,
                "note.create",
                json!({"data": note(&format!("n{i}"))}),
            )
            .await
            .unwrap();
        let id = out["id"].as_str().unwrap().to_owned();
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE {} SET updated_at = ? WHERE id = ?",
            t.def.table
        )))
        .bind(format!("{at}T00:00:00.000Z"))
        .bind(&id)
        .execute(&t.pool)
        .await
        .unwrap();
        ids.push(id);
    }
    let walk = |order: ListOrder| {
        let store = &t.store;
        let def = &t.def;
        async move {
            let mut seen = vec![];
            let mut after: Option<String> = None;
            loop {
                let page = store
                    .list_ordered(def, None, after.as_deref(), 2, order)
                    .await
                    .unwrap();
                for item in page["items"].as_array().unwrap() {
                    seen.push(item["id"].as_str().unwrap().to_owned());
                }
                match page["next"].as_str() {
                    Some(n) => after = Some(n.to_owned()),
                    None => return seen,
                }
            }
        }
    };
    assert_eq!(
        walk(ListOrder::UpdatedDesc).await,
        [ids[0].clone(), ids[2].clone(), ids[1].clone()]
    );
    assert_eq!(
        walk(ListOrder::UpdatedAsc).await,
        [ids[1].clone(), ids[2].clone(), ids[0].clone()]
    );
    // The default order is unchanged: newest created first.
    assert_eq!(
        walk(ListOrder::Newest).await,
        [ids[2].clone(), ids[1].clone(), ids[0].clone()]
    );
}

#[tokio::test]
async fn writes_event_log_and_chain_verifies() {
    let t = setup().await;
    let out = t
        .commands
        .run(&t.admin, "note.create", json!({"data": note("a")}))
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    t.commands
        .run(
            &t.admin,
            "note.update",
            json!({"id": id, "data": note("b"), "version": 1}),
        )
        .await
        .unwrap();
    t.commands
        .run(&t.admin, "note.delete", json!({"id": id, "version": 2}))
        .await
        .unwrap();
    assert_eq!(eventlog::verify(&t.pool).await.unwrap().first_bad_seq, None);
    let events: Vec<String> =
        sqlx::query_scalar("SELECT event FROM event_log WHERE entity_type = 'note' ORDER BY seq")
            .fetch_all(&t.pool)
            .await
            .unwrap();
    assert_eq!(events, ["note.created", "note.updated", "note.deleted"]);
    assert!(t.store.get(&t.def, &id).await.unwrap().is_none());
}

#[tokio::test]
async fn writes_are_ask_for_agents() {
    let t = setup().await;
    let agent = Ctx::system(Actor {
        sub: "agent-1".into(),
        username: "bot".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    });
    let r = t
        .commands
        .run(&agent, "note.delete", json!({"id": "x", "version": 1}))
        .await;
    assert!(matches!(r, Err(CommandError::NeedsApproval)));
    // K4 (H0-1): create and update need approval too.
    let r = t
        .commands
        .run(&agent, "note.create", json!({"data": note("a")}))
        .await;
    assert!(matches!(r, Err(CommandError::NeedsApproval)));
    let r = t
        .commands
        .run(
            &agent,
            "note.update",
            json!({"id": "x", "version": 1, "data": note("b")}),
        )
        .await;
    assert!(matches!(r, Err(CommandError::NeedsApproval)));
}

#[test]
#[should_panic(expected = "identifier")]
fn bad_module_name_is_rejected() {
    let _ = EntityDef::of::<Note>("bad;drop");
}

#[tokio::test]
async fn descriptions_and_schema() {
    let def = EntityDef::of::<Note>("test");
    assert_eq!(def.table, "test_note");
    let cmds = crud_commands(
        Arc::new(def),
        EntityStore::new(
            // never used
            sqlx::SqlitePool::connect_lazy("sqlite::memory:").unwrap(),
            Bus::new(),
        ),
    );
    let names: Vec<_> = cmds.iter().map(|c| c.name().to_owned()).collect();
    assert_eq!(names, ["note.create", "note.update", "note.delete"]);
    assert_eq!(
        cmds[0].input_schema()["properties"]["data"]["properties"]["title"]["type"],
        "string"
    );
}

#[tokio::test]
async fn unknown_keys_are_dropped() {
    let t = setup().await;
    let mut data = note("كتاب");
    data["foo"] = json!("bar");
    let out = t
        .commands
        .run(&t.admin, "note.create", json!({"data": data}))
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    let got = t.store.get(&t.def, &id).await.unwrap().unwrap();
    assert_eq!(got["data"], json!({"title": "کتاب", "body": "b"}));
    let mut data = note("x");
    data["extra"] = json!(1);
    t.commands
        .run(
            &t.admin,
            "note.update",
            json!({"id": id, "data": data, "version": 1}),
        )
        .await
        .unwrap();
    let got = t.store.get(&t.def, &id).await.unwrap().unwrap();
    assert_eq!(got["data"], json!({"title": "x", "body": "b"}));
}

// --- H0-2: audit values allowlist and the phone type ---

#[derive(Serialize, Deserialize, JsonSchema)]
struct Contact {
    title: String,
    #[schemars(extend("x-type" = "phone"))]
    phone: String,
    #[serde(default)]
    #[schemars(extend("x-type" = "phone"))]
    alt: Option<String>,
}

impl Entity for Contact {
    const TYPE: &'static str = "contact";
    const LABEL: &'static str = "مخاطب";
    const LABEL_PLURAL: &'static str = "مخاطبان";
    const TITLE_FIELD: &'static str = "title";
    const AUDIT_VALUES: &'static [&'static str] = &["title"];
}

async fn with<E: Entity>(t: &mut T) -> Arc<EntityDef> {
    let def = Arc::new(EntityDef::of::<E>("test"));
    t.store.ensure_table(&def).await.unwrap();
    for c in crud_commands(def.clone(), t.store.clone()) {
        t.commands.register_erased(c);
    }
    def
}

async fn payloads(pool: &SqlitePool, entity_type: &str) -> Vec<(Option<String>, Option<String>)> {
    sqlx::query_as("SELECT before, after FROM event_log WHERE entity_type = ? ORDER BY seq")
        .bind(entity_type)
        .fetch_all(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn entity_without_audit_values_logs_no_values() {
    let t = setup().await;
    let out = t
        .commands
        .run(&t.admin, "note.create", json!({"data": note("secret-a")}))
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    t.commands
        .run(
            &t.admin,
            "note.update",
            json!({"id": id, "data": note("secret-b"), "version": 1}),
        )
        .await
        .unwrap();
    t.commands
        .run(&t.admin, "note.delete", json!({"id": id, "version": 2}))
        .await
        .unwrap();
    let rows = payloads(&t.pool, "note").await;
    assert_eq!(rows.len(), 3);
    for (before, after) in &rows {
        for p in [before, after].into_iter().flatten() {
            assert_eq!(p, "{}", "no values for an unlisted entity");
        }
    }
    assert_eq!(eventlog::verify(&t.pool).await.unwrap().first_bad_seq, None);
}

#[tokio::test]
async fn only_listed_fields_are_logged() {
    let mut t = setup().await;
    with::<Contact>(&mut t).await;
    t.commands
        .run(
            &t.admin,
            "contact.create",
            json!({"data": {"title": "office", "phone": "09123456789"}}),
        )
        .await
        .unwrap();
    let rows = payloads(&t.pool, "contact").await;
    let after: Value = serde_json::from_str(rows[0].1.as_deref().unwrap()).unwrap();
    assert_eq!(after, json!({"title": "office"}));
}

#[tokio::test]
async fn phone_fields_are_stored_canonical() {
    let mut t = setup().await;
    let def = with::<Contact>(&mut t).await;
    for input in [
        "+98 912 345 6789",
        "0098-912-345-6789",
        "۰۹۱۲۳۴۵۶۷۸۹",
        "9123456789",
    ] {
        let out = t
            .commands
            .run(
                &t.admin,
                "contact.create",
                json!({"data": {"title": "x", "phone": input, "alt": "+989121112233"}}),
            )
            .await
            .unwrap();
        let row = t
            .store
            .get(&def, out["id"].as_str().unwrap())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(row["data"]["phone"], "09123456789", "{input}");
        assert_eq!(row["data"]["alt"], "09121112233");
    }
    // An absent optional phone is fine.
    t.commands
        .run(
            &t.admin,
            "contact.create",
            json!({"data": {"title": "x", "phone": "09123456789"}}),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn invalid_phone_is_a_field_error() {
    let mut t = setup().await;
    with::<Contact>(&mut t).await;
    for bad in ["0912345678", "02188776655", "abc", ""] {
        let err = t
            .commands
            .run(
                &t.admin,
                "contact.create",
                json!({"data": {"title": "x", "phone": bad}}),
            )
            .await
            .unwrap_err();
        match err {
            CommandError::Invalid(f) => {
                assert_eq!(
                    f.codes.get("/data/phone").map(String::as_str),
                    Some("phone"),
                    "{bad}: {f:?}"
                );
            }
            other => panic!("{bad}: {other:?}"),
        }
    }
}

#[test]
fn phone_normalizer_cases() {
    use karb_core::types::phone::normalize_ir_mobile;
    for (i, o) in [
        ("09123456789", Some("09123456789")),
        ("+98 912 345 6789", Some("09123456789")),
        ("00989123456789", Some("09123456789")),
        ("9123456789", Some("09123456789")),
        ("۰۹۱۲۳۴۵۶۷۸۹", Some("09123456789")),
        ("٠٩١٢٣٤٥٦٧٨٩", Some("09123456789")),
        ("0912345678", None),
        ("02188776655", None),
        ("", None),
    ] {
        assert_eq!(normalize_ir_mobile(i).as_deref(), o, "{i}");
    }
}

#[test]
fn international_numbers_normalize_to_plus_digits() {
    use karb_core::types::phone::{normalize_international, normalize_phone};
    for (i, o) in [
        ("+44 20 7946 0958", Some("+442079460958")),
        ("0044 20 7946 0958", Some("+442079460958")),
        ("+971-50-123-4567", Some("+971501234567")),
        ("+۴۴ ۲۰ ۷۹۴۶ ۰۹۵۸", Some("+442079460958")),
        ("+1 (415) 555 0100", None), // parentheses are not accepted
        ("442079460958", None),      // no + or 00: not clearly international
        ("+0442079460958", None),    // a country code does not start with 0
        ("+4420", None),             // too short
        ("+1234567890123456", None), // more than 15 digits
        ("+44 20 79x4 6095", None),
        ("0912", None),
    ] {
        assert_eq!(normalize_international(i).as_deref(), o, "{i}");
    }
    // Iranian numbers keep their local form, even when spelled with +98.
    assert_eq!(
        normalize_phone("+98 912 345 6789", true).as_deref(),
        Some("09123456789")
    );
    assert_eq!(
        normalize_phone("09123456789", false).as_deref(),
        Some("09123456789")
    );
    assert_eq!(normalize_phone("+44 20 7946 0958", false), None);
    assert_eq!(
        normalize_phone("+44 20 7946 0958", true).as_deref(),
        Some("+442079460958")
    );
}

async fn contact_create(t: &T, phone: &str) -> Result<Value, CommandError> {
    t.commands
        .run(
            &t.admin,
            "contact.create",
            json!({"data": {"title": "x", "phone": phone}}),
        )
        .await
}

async fn enable_languages(t: &T, enabled: &str) {
    sqlx::query(
        r#"INSERT OR REPLACE INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('languages', ?, 1, 'test', '2026-12-17T00:00:00.000Z')"#,
    )
    .bind(format!(r#"{{"base":"fa","enabled":{enabled}}}"#))
    .execute(&t.pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn a_foreign_number_needs_a_second_language_on_the_site() {
    let mut t = setup().await;
    let def = with::<Contact>(&mut t).await;
    // Persian-only: today's rule, unchanged.
    assert!(matches!(
        contact_create(&t, "+44 20 7946 0958").await,
        Err(CommandError::Invalid(_))
    ));
    enable_languages(&t, r#"["en"]"#).await;
    let out = contact_create(&t, "+44 20 7946 0958").await.unwrap();
    let id = out["id"].as_str().unwrap();
    let row = t.store.get(&def, id).await.unwrap().unwrap();
    assert_eq!(row["data"]["phone"], "+442079460958");
    // Iranian numbers are still stored the Iranian way.
    let out = contact_create(&t, "+98 912 345 6789").await.unwrap();
    let row = t
        .store
        .get(&def, out["id"].as_str().unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row["data"]["phone"], "09123456789");
    // Rubbish is still refused.
    assert!(matches!(
        contact_create(&t, "+44 20").await,
        Err(CommandError::Invalid(_))
    ));
    // Switching the language off again takes the rule back.
    enable_languages(&t, "[]").await;
    assert!(matches!(
        contact_create(&t, "+44 20 7946 0958").await,
        Err(CommandError::Invalid(_))
    ));
}

// --- H0-3: changed-field names, never values ---

#[tokio::test]
async fn events_record_changed_field_names_only() {
    let mut t = setup().await;
    with::<Contact>(&mut t).await;
    let out = t
        .commands
        .run(
            &t.admin,
            "contact.create",
            json!({"data": {"title": "office", "phone": "09123456789"}}),
        )
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    t.commands
        .run(
            &t.admin,
            "contact.update",
            json!({"id": id, "data": {"title": "office", "phone": "09351112233"}, "version": 1}),
        )
        .await
        .unwrap();
    t.commands
        .run(&t.admin, "contact.delete", json!({"id": id, "version": 2}))
        .await
        .unwrap();
    let rows: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT event, changed, after FROM event_log WHERE entity_type = 'contact' ORDER BY seq",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(rows[0].1.as_deref(), Some(r#"["phone","title"]"#));
    assert_eq!(rows[1].1.as_deref(), Some(r#"["phone"]"#));
    assert_eq!(rows[2].1, None, "a delete records no field list");
    for (_, changed, after) in &rows {
        for text in [changed, after].into_iter().flatten() {
            assert!(!text.contains("0912") && !text.contains("0935"), "{text}");
        }
    }
    assert_eq!(eventlog::verify(&t.pool).await.unwrap().first_bad_seq, None);
}

#[tokio::test]
async fn revisions_name_the_person_who_saved() {
    let t = setup().await;
    let out = t
        .commands
        .run(&t.admin, "note.create", json!({"data": note("hello")}))
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap();
    let revs = t.store.revisions(&t.def, id).await.unwrap();
    assert_eq!(revs[0].actor, t.admin.actor.sub);
    assert_eq!(revs[0].actor_kind.as_deref(), Some("human"));
    assert_eq!(revs[0].actor_name.as_deref(), Some("admin"));
}

/// Deleting is the way out of a row whose text is no JSON, or no text at all. Its event says that it went and nothing of what it held.
#[tokio::test]
async fn a_row_that_is_no_json_can_be_deleted() {
    for stored in ["'{bad secret'", "CAST('{bad secret' AS BLOB)", "x'ff00fe'"] {
        let t = setup().await;
        let made = t
            .commands
            .run(&t.admin, "note.create", json!({"data": note("a")}));
        let id = made.await.unwrap()["id"].as_str().unwrap().to_owned();
        let sql = format!("UPDATE test_note SET data = {stored} WHERE id = ?");
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(&id)
            .execute(&t.pool)
            .await
            .unwrap();
        let stale = json!({"id": id, "version": 2});
        let stale = t.commands.run(&t.admin, "note.delete", stale).await;
        assert!(matches!(
            stale.unwrap_err(),
            CommandError::EntityConflict { current: 1 }
        ));
        let input = json!({"id": id, "version": 1});
        t.commands
            .run(&t.admin, "note.delete", input)
            .await
            .unwrap();
        let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM test_note")
            .fetch_one(&t.pool)
            .await
            .unwrap();
        assert_eq!(left, 0, "{stored}");
        let events: Vec<(String, Option<String>)> = sqlx::query_as(
            "SELECT event, before FROM event_log WHERE entity_id = ? ORDER BY rowid",
        )
        .bind(&id)
        .fetch_all(&t.pool)
        .await
        .unwrap();
        assert_eq!(events[1], ("note.deleted".to_owned(), None));
    }
}
