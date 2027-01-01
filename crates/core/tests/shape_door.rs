//! One invented record type through the door, as the release before, the first
//! and the second of its change would run it on one site.

use karb_core::auth::{ActorKind, create_user};
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::entity::EntityDef;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::Db;
use karb_core::sdk::{Change, Entity, Find};
use karb_core::{db, policy::RolePolicy, settings::Registry};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};

fn up(mut d: Value) -> Option<Value> {
    let body = d.as_object_mut()?.remove("body")?;
    let body = body.as_str()?;
    let parts: Vec<&str> = if body.is_empty() {
        vec![]
    } else {
        body.split("\n\n").collect()
    };
    d["parts"] = json!(parts);
    Some(d)
}

fn down(mut d: Value) -> Option<Value> {
    let parts = d.as_object_mut()?.remove("parts")?;
    let parts: Vec<String> = serde_json::from_value(parts).ok()?;
    d["body"] = json!(parts.join("\n\n"));
    Some(d)
}

const fn parts(writes: bool) -> [Change; 1] {
    [Change {
        to: 2,
        old: &["body"],
        new: &["parts"],
        writes,
        up,
        down,
    }]
}

macro_rules! notice {
    ($name:ident, $field:ident: $type:ty, $changes:expr) => {
        #[derive(Serialize, Deserialize, JsonSchema)]
        struct $name {
            title: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            $field: Option<$type>,
        }
        impl Entity for $name {
            const TYPE: &'static str = "notice";
            const LABEL: &'static str = "اطلاعیه";
            const LABEL_PLURAL: &'static str = "اطلاعیه‌ها";
            const TITLE_FIELD: &'static str = "title";
            const AUDIT_VALUES: &'static [&'static str] = &["title"];
            const CHANGES: &'static [Change] = $changes;
        }
    };
}
notice!(Before, body: String, &[]);
notice!(First, body: String, &parts(false));
notice!(Second, parts: Vec<String>, &parts(true));

struct Hand;

#[async_trait::async_trait]
impl Command for Hand {
    const NAME: &'static str = "rec.nothing";
    const DESCRIPTION: &'static str = "Nothing.";
    const PERMISSION: &'static str = "rec:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = Value;
    type Output = Value;
    async fn execute(&self, _: &Ctx, _: Value) -> Result<Value, CommandError> {
        Ok(Value::Null)
    }
}

struct Rec<E>(Arc<Mutex<Option<Db>>>, std::marker::PhantomData<fn() -> E>);

impl<E: Entity> Module for Rec<E> {
    fn manifest(&self) -> &'static str {
        "id = \"rec\"\nversion = \"0.1.0\"\nlabel = \"rec\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<E>();
        let out = self.0.clone();
        m.command_with(move |db| {
            *out.lock().unwrap() = Some(db.clone());
            Hand
        });
    }
}

/// The program that knows `E`, started on the site in `pool`.
async fn program<E: Entity>(pool: &SqlitePool) -> Db {
    started::<E>(pool).await.0
}

/// [`program`], with the commands a person runs on it.
async fn started<E: Entity>(pool: &SqlitePool) -> (Db, Commands) {
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let out = Arc::new(Mutex::new(None));
    ModuleRegistry::build(
        vec![],
        vec![Box::new(Rec::<E>(out.clone(), Default::default()))],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Default::default(),
    )
    .await
    .unwrap();
    let db = out.lock().unwrap().take().unwrap();
    (db, commands)
}

async fn site() -> (tempfile::TempDir, SqlitePool, Ctx) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let password = format!("pw-{:016x}", rand::random::<u64>());
    let owner = create_user(&pool, "owner", &password, "admin")
        .await
        .unwrap();
    (dir, pool, Ctx::system(owner))
}

async fn create(db: &Db, ctx: &Ctx, data: Value) -> Result<String, CommandError> {
    let mut tx = db.write("rec.fill").await.unwrap();
    let (id, _) = tx.create(ctx, "notice", data).await?;
    tx.commit().await?;
    Ok(id)
}

async fn update(db: &Db, ctx: &Ctx, id: &str, v: i64, data: Value) -> Result<i64, CommandError> {
    let mut tx = db.write("rec.fill").await.unwrap();
    let version = tx.update(ctx, "notice", id, data, v).await?;
    tx.commit().await?;
    Ok(version)
}

async fn data_of(db: &Db, id: &str) -> Value {
    db.get("notice", id).await.unwrap().unwrap()["data"].take()
}

async fn stored(pool: &SqlitePool, id: &str) -> String {
    sqlx::query_scalar("SELECT data FROM rec_notice WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn stamp(pool: &SqlitePool, id: &str) -> Option<i64> {
    sqlx::query_scalar("SELECT shape FROM record_shape WHERE kind = 'notice' AND id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .unwrap()
}

async fn last_change(pool: &SqlitePool) -> String {
    sqlx::query_scalar("SELECT changed FROM event_log ORDER BY seq DESC LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn two_releases_and_the_way_back_lose_nothing() {
    let (_dir, pool, ctx) = site().await;
    let old = json!({"title": "t", "body": "a\n\nb"});
    let new = json!({"title": "t", "parts": ["a", "b"]});
    let db = program::<Before>(&pool).await;
    let id = create(&db, &ctx, old.clone()).await.unwrap();
    assert_eq!(stamp(&pool, &id).await, None);

    // The first release reads both and writes the old shape.
    let db = program::<First>(&pool).await;
    assert_eq!(data_of(&db, &id).await, old);
    update(&db, &ctx, &id, 1, old.clone()).await.unwrap();
    assert_eq!(stamp(&pool, &id).await, Some(1));

    // The second reads the old row as new, and writes new.
    let db = program::<Second>(&pool).await;
    assert_eq!(data_of(&db, &id).await, new);
    update(&db, &ctx, &id, 2, new.clone()).await.unwrap();
    assert_eq!(
        stored(&pool, &id).await,
        serde_json::to_string(&new).unwrap()
    );
    assert_eq!(stamp(&pool, &id).await, Some(2));

    // Back to the first: it reads what the second wrote.
    let db = program::<First>(&pool).await;
    assert_eq!(data_of(&db, &id).await, old);
    let mut read = db.read().await.unwrap();
    let found = read.records().find("notice", &Find::all()).await.unwrap();
    assert_eq!(found[0]["data"], old);
}

#[tokio::test]
async fn an_old_value_given_to_the_second_release_is_stored_new() {
    let (_dir, pool, ctx) = site().await;
    let db = program::<Second>(&pool).await;
    let id = create(&db, &ctx, json!({"title": "t", "body": ""}))
        .await
        .unwrap();
    assert_eq!(data_of(&db, &id).await, json!({"title": "t", "parts": []}));
    let neither = create(&db, &ctx, json!({"title": "n"})).await.unwrap();
    assert_eq!(data_of(&db, &neither).await, json!({"title": "n"}));
}

#[tokio::test]
async fn the_event_names_only_what_a_person_changed() {
    let (_dir, pool, ctx) = site().await;
    let db = program::<Before>(&pool).await;
    let old = json!({"title": "t", "body": "a"});
    let id = create(&db, &ctx, old).await.unwrap();
    let db = program::<Second>(&pool).await;
    let renamed = json!({"title": "u", "parts": ["a"]});
    update(&db, &ctx, &id, 1, renamed).await.unwrap();
    assert_eq!(last_change(&pool).await, r#"["title"]"#);
}

#[tokio::test]
async fn a_row_it_cannot_read_stays_as_it_is_and_can_be_deleted() {
    let (_dir, pool, ctx) = site().await;
    let db = program::<Second>(&pool).await;
    let good = create(&db, &ctx, json!({"title": "g", "parts": ["a"]}))
        .await
        .unwrap();
    let both = r#"{"title":"t","body":"a","parts":["a"]}"#;
    let id = create(&db, &ctx, json!({"title": "t"})).await.unwrap();
    sqlx::query("UPDATE rec_notice SET data = ? WHERE id = ?")
        .bind(both)
        .bind(&id)
        .execute(&pool)
        .await
        .unwrap();
    assert!(db.get("notice", &id).await.is_err());
    let list = db.list("notice", None, None, 10).await.unwrap();
    assert_eq!(list["items"].as_array().unwrap().len(), 1);
    assert_eq!(list["items"][0]["id"], json!(good));
    assert_eq!(list["unreadable"], 1);
    let over = json!({"title": "t", "parts": ["b"]});
    assert!(update(&db, &ctx, &id, 1, over).await.is_err());
    assert_eq!(stored(&pool, &id).await, both);
    let mut tx = db.write("rec.drop").await.unwrap();
    tx.delete(&ctx, "notice", &id, 1).await.unwrap();
    tx.commit().await.unwrap();
}

#[tokio::test]
async fn what_would_not_come_back_is_not_stored() {
    let (_dir, pool, ctx) = site().await;
    let db = program::<Second>(&pool).await;
    let bad = json!({"title": "t", "parts": ["a\n\nb"]});
    let refused = create(&db, &ctx, bad).await.unwrap_err();
    assert!(format!("{refused:?}").contains("NotTheSame"), "{refused:?}");
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Named {
    body: String,
}

impl Entity for Named {
    const TYPE: &'static str = "notice";
    const LABEL: &'static str = "اطلاعیه";
    const LABEL_PLURAL: &'static str = "اطلاعیه‌ها";
    const TITLE_FIELD: &'static str = "body";
    const CHANGES: &'static [Change] = &parts(false);
}

#[test]
#[should_panic(expected = "cannot change shape")]
fn a_key_read_by_name_cannot_change() {
    karb_core::entity::EntityDef::of::<Named>("rec");
}

/// Its struct still holds `body` while it says it writes `parts`.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Mixed {
    title: String,
    body: String,
    parts: Vec<String>,
}

impl Entity for Mixed {
    const TYPE: &'static str = "notice";
    const LABEL: &'static str = "اطلاعیه";
    const LABEL_PLURAL: &'static str = "اطلاعیه‌ها";
    const TITLE_FIELD: &'static str = "title";
    const CHANGES: &'static [Change] = &parts(true);
}

#[test]
#[should_panic(expected = "it alone")]
fn a_struct_of_two_shapes_stops_the_start() {
    karb_core::entity::EntityDef::of::<Mixed>("rec");
}

/// The rows of one shape would silently drop out, so it is not asked at all.
#[tokio::test]
async fn nothing_is_found_or_ordered_by_a_changing_key() {
    let (_dir, pool, ctx) = site().await;
    let db = program::<Second>(&pool).await;
    create(&db, &ctx, json!({"title": "t", "parts": ["a"]}))
        .await
        .unwrap();
    let mut read = db.read().await.unwrap();
    let mut records = read.records();
    for find in [
        Find::all().eq("parts", "a"),
        Find::all().eq("body", "a"),
        Find::all().order_by("parts"),
    ] {
        let refused = records.find("notice", &find).await.unwrap_err();
        assert!(format!("{refused:?}").contains("changing"), "{refused:?}");
    }
    let gone = Find::all().eq("body", "a");
    assert!(records.count("notice", &gone).await.is_err());
    let title = Find::all().eq("title", "t");
    assert_eq!(records.count("notice", &title).await.unwrap(), 1);
}

/// A row the second release wrote, then saved by the program from before the
/// change, which keeps `parts` and writes `body` beside it.
async fn written_over(pool: &SqlitePool, ctx: &Ctx) -> String {
    let db = program::<Second>(pool).await;
    let new = json!({"title": "t", "parts": ["newer"]});
    let id = create(&db, ctx, new).await.unwrap();
    let db = program::<Before>(pool).await;
    assert_eq!(data_of(&db, &id).await, json!({"title": "t"}));
    let old = json!({"title": "t", "body": "older"});
    update(&db, ctx, &id, 1, old).await.unwrap();
    id
}

#[tokio::test]
async fn an_older_save_that_leaves_the_field_alone_loses_nothing() {
    let (_dir, pool, ctx) = site().await;
    let db = program::<Second>(&pool).await;
    let new = json!({"title": "t", "parts": ["a"]});
    let id = create(&db, &ctx, new).await.unwrap();
    let db = program::<Before>(&pool).await;
    update(&db, &ctx, &id, 1, json!({"title": "u"}))
        .await
        .unwrap();
    let db = program::<Second>(&pool).await;
    assert_eq!(
        data_of(&db, &id).await,
        json!({"title": "u", "parts": ["a"]})
    );
}

#[tokio::test]
async fn a_row_of_both_shapes_is_named_and_a_person_settles_it() {
    for (keep, body) in [("older", "older"), ("newer", "newer")] {
        let (_dir, pool, ctx) = site().await;
        let id = written_over(&pool, &ctx).await;
        for (db, commands) in [
            started::<First>(&pool).await,
            started::<Second>(&pool).await,
        ] {
            let error = db.get("notice", &id).await.unwrap_err();
            assert!(error.to_string().contains(&id), "{error}");
            let list = db.list("notice", None, None, 10).await.unwrap();
            assert_eq!(list["unreadable_ids"], json!([id]));
            let shown = commands
                .run(&ctx, "notice.settle", json!({"id": id}))
                .await
                .unwrap();
            assert_eq!(shown["version"], 2);
        }
        // Nothing has been written by looking.
        assert!(stored(&pool, &id).await.contains("older"));
        assert!(stored(&pool, &id).await.contains("newer"));

        let (db, commands) = started::<Second>(&pool).await;
        let input = json!({"id": id, "keep": keep, "version": 2});
        commands.run(&ctx, "notice.settle", input).await.unwrap();
        let want = json!({"title": "t", "parts": [body]});
        assert_eq!(data_of(&db, &id).await, want);
        assert_eq!(stored(&pool, &id).await, want.to_string());
        assert_eq!(stamp(&pool, &id).await, Some(2));
        // Once settled there is nothing to settle.
        let again = commands.run(&ctx, "notice.settle", json!({"id": id}));
        assert!(again.await.is_err());
    }
}

/// A row of both shapes that also says its title twice, with two values: that
/// stops a program's own write, but not the person who settles the row. What
/// is stored after it says each thing once.
#[tokio::test]
async fn a_row_of_both_shapes_with_two_titles_is_settled_too() {
    for keep in ["older", "newer"] {
        let (_dir, pool, ctx) = site().await;
        let id = written_over(&pool, &ctx).await;
        let twice = stored(&pool, &id).await;
        let twice = twice.replacen('{', r#"{"title":"another","#, 1);
        sqlx::query("UPDATE rec_notice SET data = ? WHERE id = ?")
            .bind(&twice)
            .bind(&id)
            .execute(&pool)
            .await
            .unwrap();
        let (db, commands) = started::<Second>(&pool).await;
        let input = json!({"id": id, "keep": keep, "version": 2});
        commands.run(&ctx, "notice.settle", input).await.unwrap();
        // Settling reads the last of the two, as it did before.
        let want = json!({"title": "t", "parts": [keep]});
        assert_eq!(data_of(&db, &id).await, want);
        assert_eq!(stored(&pool, &id).await, want.to_string());
    }
}

#[tokio::test]
async fn the_first_release_saves_a_new_row_as_old_and_not_as_both() {
    let (_dir, pool, ctx) = site().await;
    let db = program::<Second>(&pool).await;
    let new = json!({"title": "t", "parts": ["a"]});
    let id = create(&db, &ctx, new).await.unwrap();
    let db = program::<First>(&pool).await;
    let old = json!({"title": "u", "body": "a"});
    update(&db, &ctx, &id, 1, old.clone()).await.unwrap();
    assert_eq!(stored(&pool, &id).await, old.to_string());
}

#[tokio::test]
async fn forget_writes_a_changed_row_and_one_it_cannot_read() {
    for both in [false, true] {
        let (_dir, pool, ctx) = site().await;
        let id = if both {
            written_over(&pool, &ctx).await
        } else {
            let db = program::<Before>(&pool).await;
            let old = json!({"title": "t", "body": "older"});
            create(&db, &ctx, old).await.unwrap()
        };
        sqlx::query("UPDATE rec_notice SET data = json_set(data, '$.later', 'newer')")
            .execute(&pool)
            .await
            .unwrap();
        let version: i64 = sqlx::query_scalar("SELECT version FROM rec_notice")
            .fetch_one(&pool)
            .await
            .unwrap();
        let db = program::<Second>(&pool).await;
        let mut tx = db.write("rec.erase").await.unwrap();
        let blank = json!({"title": "-"});
        tx.forget(&ctx, "notice", &id, blank.clone(), version)
            .await
            .unwrap();
        tx.commit().await.unwrap();
        assert_eq!(stored(&pool, &id).await, blank.to_string());
    }
}

#[test]
fn a_copy_takes_the_shape_the_program_writes() {
    let def = EntityDef::of::<Second>("rec");
    let mut row = json!({"title": "t", "body": "a", "later": "x"});
    def.known_only(&mut row);
    assert_eq!(row, json!({"title": "t", "parts": ["a"]}));
    // One it cannot read keeps both values.
    let mut row = json!({"title": "t", "body": "a", "parts": ["b"], "later": "x"});
    def.known_only(&mut row);
    assert_eq!(row, json!({"title": "t", "body": "a", "parts": ["b"]}));
}

#[tokio::test]
async fn only_a_person_settles_and_only_who_may_read_sees_the_values() {
    let (_dir, pool, ctx) = site().await;
    let id = written_over(&pool, &ctx).await;
    let (_db, commands) = started::<Second>(&pool).await;
    let as_ = |perms: &[&str]| {
        let mut actor = ctx.actor.clone();
        actor.perms = perms.iter().map(|p| p.to_string()).collect();
        Ctx::system(actor)
    };
    let look = json!({"id": id});
    let writer = as_(&["notice:write"]);
    let shown = commands
        .run(&writer, "notice.settle", look.clone())
        .await
        .unwrap();
    assert_eq!(shown, json!({"older": null, "newer": null, "version": 2}));
    let reader = as_(&["notice:write", "notice:read"]);
    let shown = commands
        .run(&reader, "notice.settle", look.clone())
        .await
        .unwrap();
    assert_eq!(shown["older"]["parts"], json!(["older"]));
    assert_eq!(shown["newer"]["parts"], json!(["newer"]));
    // The site's own jobs are refused, whatever right they hold.
    let mut job = ctx.actor.clone();
    job.kind = ActorKind::System;
    let job = Ctx::system(job);
    assert!(commands.run(&job, "notice.settle", look).await.is_err());
}
