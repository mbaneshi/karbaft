//! `Entity::CUSTOMER`: a record that belongs to a signed-in customer goes
//! with their account, is exported with it, and only its module writes the
//! customer's id.

use chrono::{DateTime, Duration, Utc};
use karb_core::auth::Actor;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::module_db::{Db, Read};
use karb_core::sdk::{
    Address, Answer, Customer, Entity, Find, NamedRead, RecordHook, Refuse, Request, Who, anyhow,
};
use karb_core::{db, end_user, policy::RolePolicy, settings::Registry};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};

#[derive(Serialize, Deserialize, JsonSchema)]
struct Matter {
    title: String,
    inner: Option<String>,
    subject_id: Option<String>,
    /// A choice, which the log may hold.
    state: Option<State>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
enum State {
    Open,
}

impl Entity for Matter {
    const AUDIT_VALUES: &'static [&'static str] = &["state"];
    const RETENTION_DAYS: Option<u32> = Some(3650);
    const TYPE: &'static str = "matter";
    const LABEL: &'static str = "درخواست";
    const LABEL_PLURAL: &'static str = "درخواست‌ها";
    const TITLE_FIELD: &'static str = "title";
    const CUSTOMER: Option<Customer> = Some(Customer::GoesWith {
        field: "subject_id",
        gives: &["title"],
    });

    /// While a customer writes, the hook's reads are that customer's.
    async fn created(
        hook: &mut RecordHook<'_>,
        ctx: &Ctx,
        _: &str,
        _: &Value,
    ) -> anyhow::Result<()> {
        if let Some(me) = ctx.actor.customer() {
            let rows = hook.records().find("matter", &Find::all()).await?;
            anyhow::ensure!(!rows.is_empty(), "the hook reads its own row");
            let mine = rows.iter().all(|r| r["data"]["subject_id"] == me);
            anyhow::ensure!(mine, "the hook reads another's row");
        }
        Ok(())
    }
}

/// How many rows the caller of this address reaches, and their titles.
struct Mine;

#[async_trait::async_trait]
impl Address for Mine {
    fn path(&self) -> &'static str {
        "/v1/rec/mine"
    }
    fn who(&self) -> Who {
        Who::Member("rec:see")
    }
    async fn answer(&self, req: Request) -> Result<Answer, Refuse> {
        let mut read = req.read().await?;
        let rows = read.records().find("matter", &Find::all()).await?;
        let titles: Vec<&Value> = rows.iter().map(|r| &r["data"]["title"]).collect();
        let body = json!(titles);
        Ok(Answer::Data { status: 200, body })
    }
}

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

const MANIFEST: &str = "id = \"rec\"\nversion = \"0.1.0\"\nlabel = \"rec\"\nkernel = \">=0.1\"\n";

struct Rec(Arc<Mutex<Option<Db>>>);

impl Module for Rec {
    fn manifest(&self) -> &'static str {
        MANIFEST
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Matter>();
        m.address(Mine);
        let out = self.0.clone();
        m.command_with(move |db| {
            *out.lock().unwrap() = Some(db);
            Hand
        });
    }
}

struct Site {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    registry: ModuleRegistry,
    commands: Commands,
    db: Db,
}

async fn build(
    module: Box<dyn Module>,
) -> anyhow::Result<(ModuleRegistry, Commands, SqlitePool, tempfile::TempDir)> {
    let dir = tempfile::tempdir()?;
    let pool = db::open(dir.path()).await?;
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let registry = ModuleRegistry::build(
        vec![],
        vec![module],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Default::default(),
    )
    .await?;
    Ok((registry, commands, pool, dir))
}

async fn site() -> Site {
    let out = Arc::new(Mutex::new(None));
    let (registry, commands, pool, dir) = build(Box::new(Rec(out.clone()))).await.unwrap();
    registry.check_customers().unwrap();
    let db = out.lock().unwrap().take().unwrap();
    Site {
        _dir: dir,
        pool,
        registry,
        commands,
        db,
    }
}

fn owner() -> Ctx {
    Ctx::system(Actor::system())
}

/// A person with every right, for the commands of the registry.
async fn admin(pool: &SqlitePool) -> Ctx {
    let secret = uuid::Uuid::now_v7().to_string();
    let user = karb_core::auth::create_user(pool, "owner", &secret, "admin").await;
    Ctx::system(user.unwrap())
}

async fn sign_in(pool: &SqlitePool, phone: &str, at: DateTime<Utc>) -> String {
    let issued = end_user::issue_code(pool, phone, at).await.unwrap();
    end_user::verify_code(pool, phone, &issued.code, at, &karb_core::ids::UuidV7)
        .await
        .unwrap()
        .subject_id
}

/// As the module's own command writes one.
async fn write(s: &Site, title: &str, subject: Option<&str>) -> String {
    let mut tx = s.db.caller(&owner()).write("rec.fill").await.unwrap();
    let data = json!({"title": title, "inner": "staff only", "subject_id": subject});
    let (id, _) = tx.create(&owner(), "matter", data).await.unwrap();
    tx.commit().await.unwrap();
    id
}

async fn titles(pool: &SqlitePool) -> Vec<String> {
    sqlx::query_scalar("SELECT json_extract(data, '$.title') FROM rec_matter ORDER BY 1")
        .fetch_all(pool)
        .await
        .unwrap()
}

async fn erase(s: &Site, id: &str) -> anyhow::Result<bool> {
    let defs = s.registry.customer_entities();
    let by = Actor::system();
    end_user::erase(&s.pool, &defs, id, &by, Utc::now(), None, "end_user.erased").await
}

#[tokio::test]
async fn an_account_takes_its_records_and_nobody_elses() {
    let s = site().await;
    let one = sign_in(&s.pool, "09120000001", Utc::now()).await;
    let two = sign_in(&s.pool, "09120000002", Utc::now()).await;
    write(&s, "a", Some(&one)).await;
    write(&s, "b", Some(&two)).await;
    write(&s, "phoned", None).await;
    let defs = s.registry.customer_entities();
    let out = end_user::export(&s.pool, &defs, &one, Utc::now())
        .await
        .unwrap()
        .unwrap();
    let rows = out["records"]["matter"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    let mut keys: Vec<&String> = rows[0].as_object().unwrap().keys().collect();
    keys.sort();
    assert_eq!(keys, ["created_at", "title", "updated_at"]);
    // Switched off, the module's records still go.
    let off = json!({"module": "rec", "enabled": false});
    s.commands
        .run(&admin(&s.pool).await, "modules.set_enabled", off)
        .await
        .unwrap();
    assert!(erase(&s, &one).await.unwrap());
    assert_eq!(titles(&s.pool).await, ["b", "phoned"]);
    let deleted: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'matter.deleted'")
            .fetch_one(&s.pool)
            .await
            .unwrap();
    assert_eq!(deleted, 1);
}

/// A row left from an older shape of its type still goes, and still exports
/// what it has. (One that is not JSON cannot be stored: the index refuses it.)
#[tokio::test]
async fn a_row_that_no_longer_fits_its_type_still_goes() {
    let s = site().await;
    let one = sign_in(&s.pool, "09120000001", Utc::now()).await;
    write(&s, "a", Some(&one)).await;
    let older = "UPDATE rec_matter SET data = json_set(json_remove(data, '$.title'), '$.gone', 1)";
    sqlx::query(older).execute(&s.pool).await.unwrap();
    let not_json = "UPDATE rec_matter SET data = 'x'";
    assert!(sqlx::query(not_json).execute(&s.pool).await.is_err());
    let defs = s.registry.customer_entities();
    let out = end_user::export(&s.pool, &defs, &one, Utc::now())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(out["records"]["matter"].as_array().unwrap().len(), 1);
    assert!(erase(&s, &one).await.unwrap());
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM rec_matter")
        .fetch_one(&s.pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn a_failure_half_way_keeps_the_account_and_every_record() {
    let s = site().await;
    let one = sign_in(&s.pool, "09120000001", Utc::now()).await;
    write(&s, "a", Some(&one)).await;
    write(&s, "b", Some(&one)).await;
    sqlx::query(
        "CREATE TRIGGER stop BEFORE DELETE ON rec_matter
         WHEN json_extract(old.data, '$.title') = 'b' BEGIN SELECT RAISE(ABORT, 'stop'); END",
    )
    .execute(&s.pool)
    .await
    .unwrap();
    assert!(erase(&s, &one).await.is_err());
    assert_eq!(titles(&s.pool).await, ["a", "b"]);
    assert_eq!(end_user::count(&s.pool).await.unwrap(), 1);
}

#[tokio::test]
async fn the_daily_pass_needs_the_log_to_say_the_account_was_erased() {
    let s = site().await;
    let one = sign_in(&s.pool, "09120000001", Utc::now()).await;
    write(&s, "left behind", Some(&one)).await;
    write(&s, "unknown", Some("nobody-the-log-knows")).await;
    write(&s, "phoned", None).await;
    // Erased while the module was not in the build.
    let by = Actor::system();
    end_user::erase(&s.pool, &[], &one, &by, Utc::now(), None, "end_user.erased")
        .await
        .unwrap();
    let defs = s.registry.customer_entities();
    let clock = Arc::new(karb_core::clock::SystemClock);
    let swept = karb_core::retention::sweep(&s.pool, &defs, clock)
        .await
        .unwrap();
    assert_eq!((swept.customer_records, swept.customer_unowned), (1, 1));
    assert_eq!(titles(&s.pool).await, ["phoned", "unknown"]);
}

#[tokio::test]
async fn a_dormant_account_waits_while_it_holds_a_record() {
    let s = site().await;
    let long_ago = Utc::now() - Duration::days(end_user::INACTIVE_DAYS + 5);
    let one = sign_in(&s.pool, "09120000001", long_ago).await;
    sign_in(&s.pool, "09120000002", long_ago).await;
    write(&s, "open", Some(&one)).await;
    let defs = s.registry.customer_entities();
    let swept = end_user::sweep(&s.pool, &defs, Utc::now()).await.unwrap();
    assert_eq!(swept.accounts, 1);
    assert_eq!(titles(&s.pool).await, ["open"]);
}

#[tokio::test]
async fn only_the_module_writes_the_customers_id() {
    let s = site().await;
    let person = admin(&s.pool).await;
    let run = async |name: &str, input: Value| s.commands.run(&person, name, input).await;
    let data = json!({"title": "typed", "subject_id": "somebody"});
    let refused = run("matter.create", json!({ "data": data })).await;
    assert!(
        matches!(refused, Err(CommandError::Invalid(_))),
        "{refused:?}"
    );
    let id = write(&s, "theirs", Some("somebody")).await;
    let other = json!({"title": "theirs", "subject_id": "another"});
    let refused = run(
        "matter.update",
        json!({"id": id, "version": 1, "data": other}),
    )
    .await;
    assert!(
        matches!(refused, Err(CommandError::Invalid(_))),
        "{refused:?}"
    );
    // A form that leaves the field out, or empty, does not part the two.
    for (version, data) in [
        (1, json!({"title": "x"})),
        (2, json!({"title": "y", "subject_id": ""})),
    ] {
        let input = json!({"id": id, "version": version, "data": data});
        run("matter.update", input).await.unwrap();
    }
    let kept: String =
        sqlx::query_scalar("SELECT json_extract(data, '$.subject_id') FROM rec_matter")
            .fetch_one(&s.pool)
            .await
            .unwrap();
    assert_eq!(kept, "somebody");
}

macro_rules! bad {
    ($name:ident, $gives:expr, $intake:expr, $field:expr) => {
        #[derive(Serialize, Deserialize, JsonSchema)]
        struct $name {
            title: String,
            who: Option<String>,
        }
        impl Entity for $name {
            const TYPE: &'static str = "bad";
            const LABEL: &'static str = "بد";
            const LABEL_PLURAL: &'static str = "بدها";
            const TITLE_FIELD: &'static str = "title";
            const INTAKE_FIELDS: &'static [&'static str] = $intake;
            const CUSTOMER: Option<Customer> = Some(Customer::GoesWith {
                field: $field,
                gives: $gives,
            });
        }
    };
}
bad!(GivesNothing, &[], &[], "who");
bad!(GivesUnknown, &["nope"], &[], "who");
bad!(NoSuchField, &["title"], &[], "nope");
bad!(FromAForm, &["title"], &["who"], "who");

struct One<E>(std::marker::PhantomData<E>);

impl<E: Entity> Module for One<E> {
    fn manifest(&self) -> &'static str {
        MANIFEST
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<E>();
    }
}

async fn refusal<E: Entity>() -> String {
    let (registry, ..) = build(Box::new(One::<E>(Default::default()))).await.unwrap();
    registry.check_customers().unwrap_err().to_string()
}

#[tokio::test]
async fn a_declaration_that_does_not_fit_stops_the_start() {
    for (said, why) in [
        (refusal::<GivesNothing>().await, "gives nothing"),
        (refusal::<GivesUnknown>().await, "not in the schema"),
        (refusal::<NoSuchField>().await, "not in the schema"),
        (refusal::<FromAForm>().await, "a form may not set"),
    ] {
        assert!(said.contains(why), "{said}");
    }
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    #[schemars(extend("x-ref" = "matter"))]
    matter: String,
}

impl Entity for Note {
    const TYPE: &'static str = "note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "matter";
}

struct Held;

impl Module for Held {
    fn manifest(&self) -> &'static str {
        MANIFEST
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Matter>();
        m.entity::<Note>();
    }
}

#[tokio::test]
async fn a_record_another_type_points_at_stops_the_start() {
    let (registry, ..) = build(Box::new(Held)).await.unwrap();
    let refused = registry.check_customers().unwrap_err();
    assert!(refused.to_string().contains("may not be held"), "{refused}");
}

/// A customer's record whose own words would stay in the log.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Loud {
    title: String,
    subject_id: Option<String>,
}

impl Entity for Loud {
    const TYPE: &'static str = "loud";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "title";
    const AUDIT_VALUES: &'static [&'static str] = &["title"];
    const RETENTION_DAYS: Option<u32> = Some(30);
    const CUSTOMER: Option<Customer> = Some(Customer::GoesWith {
        field: "subject_id",
        gives: &["title"],
    });
}

struct Louds;

impl Module for Louds {
    fn manifest(&self) -> &'static str {
        "id = \"loud\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Loud>();
    }
}

/// The same with no age at which it goes.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Kept {
    title: String,
    subject_id: Option<String>,
}

impl Entity for Kept {
    const TYPE: &'static str = "kept";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "title";
    const CUSTOMER: Option<Customer> = Some(Customer::GoesWith {
        field: "subject_id",
        gives: &["title"],
    });
}

struct Keeps;

impl Module for Keeps {
    fn manifest(&self) -> &'static str {
        "id = \"kept\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Kept>();
    }
}

#[tokio::test]
async fn a_customers_words_may_not_be_logged_and_their_record_has_an_age() {
    for (module, why) in [
        (Box::new(Louds) as Box<dyn Module>, "may hold free text"),
        (Box::new(Keeps), "needs RETENTION_DAYS"),
    ] {
        let (registry, ..) = build(module).await.unwrap();
        let said = registry.check_customers().unwrap_err().to_string();
        assert!(said.contains(why), "{said}");
    }
}

/// The pass asks again on the write that erases: whoever came back while it
/// was at another account is kept.
#[tokio::test]
async fn an_account_used_since_the_pass_began_is_kept() {
    let s = site().await;
    let long_ago = Utc::now() - Duration::days(400);
    sign_in(&s.pool, "09120000001", long_ago).await;
    sign_in(&s.pool, "09120000002", long_ago).await;
    let comes_back = "CREATE TRIGGER comes_back AFTER DELETE ON end_user BEGIN
        UPDATE end_user SET last_seen_at = '2999-01-01T00:00:00.000Z'; END";
    sqlx::query(comes_back).execute(&s.pool).await.unwrap();
    let defs = s.registry.customer_entities();
    let swept = end_user::sweep(&s.pool, &defs, Utc::now()).await.unwrap();
    assert_eq!(swept.accounts, 1);
}

/// The handle of a site's module as someone acting.
fn as_of(s: &Site, actor: Actor) -> Db {
    s.db.caller(&Ctx::system(actor))
}

fn customer(id: &str) -> Actor {
    end_user::actor(id, Vec::new())
}

async fn seen(db: &Db) -> Vec<String> {
    let mut read = db.read().await.unwrap();
    let rows = read.records().find("matter", &Find::all()).await.unwrap();
    let n = read.records().count("matter", &Find::all()).await.unwrap();
    assert_eq!(n, i64::try_from(rows.len()).unwrap());
    let title = |r: &Value| r["data"]["title"].as_str().unwrap().to_owned();
    rows.iter().map(title).collect()
}

#[tokio::test]
async fn a_customer_reaches_their_own_rows_and_nobody_reaches_them_unnamed() {
    let s = site().await;
    let (one, two) = (customer("one"), customer("two"));
    let mut ids = Vec::new();
    for (actor, title) in [(&one, "a"), (&two, "b")] {
        let db = as_of(&s, actor.clone());
        let mut tx = db.write("rec.nothing").await.unwrap();
        // Another's id in the data is written over with the caller's.
        let data = json!({"title": title, "subject_id": "somebody else"});
        let ctx = Ctx::system(actor.clone());
        ids.push(tx.create(&ctx, "matter", data).await.unwrap().0);
        tx.commit().await.unwrap();
    }
    assert_eq!(seen(&as_of(&s, one.clone())).await, ["a"]);
    assert_eq!(seen(&as_of(&s, two)).await, ["b"]);
    assert_eq!(seen(&as_of(&s, Actor::job(&[]))).await, ["a", "b"]);
    let visitor = as_of(&s, Actor::visitor(Vec::new()));
    assert_eq!(seen(&visitor).await, [] as [&str; 0]);

    // Another's row is not there: to read, to change or to delete.
    let db = as_of(&s, one.clone());
    assert!(db.get("matter", &ids[1]).await.unwrap().is_none());
    assert!(db.get("matter", &ids[0]).await.unwrap().is_some());
    assert!(db.list("matter", None, None, 10).await.is_err());
    let ctx = Ctx::system(one);
    let mut tx = db.write("rec.nothing").await.unwrap();
    let data = json!({"title": "taken"});
    let changed = tx.update(&ctx, "matter", &ids[1], data, 1).await;
    assert!(matches!(changed, Err(CommandError::EntityNotFound)));
    let gone = tx.delete(&ctx, "matter", &ids[1], 1).await;
    assert!(matches!(gone, Err(CommandError::EntityNotFound)));
    drop(tx);

    // The plain handle and an agent are told to say who.
    let agent = Actor::agent_for(&admin(&s.pool).await.actor);
    for db in [s.db.clone(), as_of(&s, agent)] {
        let mut read = db.read().await.unwrap();
        let e = read.records().find("matter", &Find::all()).await;
        assert!(format!("{e:?}").contains("db.caller"), "{e:?}");
        assert!(db.get("matter", &ids[0]).await.is_err());
        let mut tx = db.write("rec.nothing").await.unwrap();
        let ctx = Ctx::system(Actor::job(&[]));
        assert!(tx.delete(&ctx, "matter", &ids[0], 1).await.is_err());
    }
}

/// How many of the records the reader of this answer reaches.
async fn mine(read: &mut Read, _: Value) -> Result<Value, CommandError> {
    let n = read.records().count("matter", &Find::all()).await?;
    Ok(json!({ "found": { "n": n } }))
}

struct Owns;

impl Module for Owns {
    fn manifest(&self) -> &'static str {
        MANIFEST
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Matter>();
        let read = NamedRead::new("rec.mine").value("found").gives(&["n"]);
        m.named_read(read.load(|read, asked| Box::pin(mine(read, asked))));
    }
}

struct Deskhand;

#[async_trait::async_trait]
impl Command for Deskhand {
    const NAME: &'static str = "desk.nothing";
    const DESCRIPTION: &'static str = "Nothing.";
    const PERMISSION: &'static str = "desk:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = Value;
    type Output = Value;
    async fn execute(&self, _: &Ctx, _: Value) -> Result<Value, CommandError> {
        Ok(Value::Null)
    }
}

struct Desk(Arc<Mutex<Option<Db>>>);

impl Module for Desk {
    fn manifest(&self) -> &'static str {
        "id = \"desk\"\nversion = \"0.1.0\"\nlabel = \"d\"\nkernel = \">=0.1\"\nasks = [\"rec.mine\"]\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        let out = self.0.clone();
        m.command_with(move |db| {
            *out.lock().unwrap() = Some(db);
            Deskhand
        });
    }
}

/// What one module asks of another is read as the asker's caller.
#[tokio::test]
async fn an_ask_takes_the_askers_caller_along() {
    let out = Arc::new(Mutex::new(None));
    let modules: Vec<Box<dyn Module>> = vec![Box::new(Owns), Box::new(Desk(out.clone()))];
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    ModuleRegistry::build(
        vec![],
        modules,
        pool.clone(),
        &mut Registry::new(),
        &mut Commands::new(Arc::new(RolePolicy)),
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Default::default(),
    )
    .await
    .unwrap();
    let data = r#"{"title": "a", "subject_id": "one"}"#;
    sqlx::query(
        "INSERT INTO rec_matter (id, version, data, search_key, created_at, updated_at)
         VALUES ('m', 1, ?, 'a', '2026-12-31', '2026-12-31')",
    )
    .bind(data)
    .execute(&pool)
    .await
    .unwrap();
    let desk = out.lock().unwrap().take().unwrap();
    let asked = async |actor: Actor| {
        let db = desk.caller(&Ctx::system(actor));
        let mut read = db.read().await.unwrap();
        read.ask("rec.mine", json!({})).await
    };
    for (actor, n) in [
        (customer("one"), 1),
        (customer("two"), 0),
        (Actor::visitor(Vec::new()), 0),
        (Actor::job(&[]), 1),
    ] {
        assert_eq!(
            asked(actor).await.unwrap(),
            Some(json!({ "found": { "n": n } }))
        );
    }
    let mut unnamed = desk.read().await.unwrap();
    assert!(unnamed.ask("rec.mine", json!({})).await.is_err());
}

/// The name alone does not make a customer: the actor is a visitor too.
#[test]
fn only_a_visitor_is_a_customer() {
    use karb_core::auth::ActorKind;
    let mut actor = end_user::actor("one", Vec::new());
    assert_eq!(actor.customer(), Some("one"));
    for kind in [ActorKind::Human, ActorKind::System, ActorKind::Agent] {
        actor.kind = kind;
        assert_eq!(actor.customer(), None);
    }
}

/// Staff and jobs write a customer's record; whose it is stays.
#[tokio::test]
async fn a_change_by_staff_keeps_whose_record_it_is() {
    let s = site().await;
    let id = write(&s, "a", Some("one")).await;
    let ctx = Ctx::system(Actor::job(&[]));
    let db = as_of(&s, Actor::job(&[]));
    for (version, data) in [
        (1, json!({"title": "b"})),
        (2, json!({"title": "c", "subject_id": ""})),
        (3, json!({"title": "d", "subject_id": "one"})),
    ] {
        let mut tx = db.write("rec.nothing").await.unwrap();
        tx.update(&ctx, "matter", &id, data, version).await.unwrap();
        tx.commit().await.unwrap();
        let row = db.get("matter", &id).await.unwrap().unwrap();
        assert_eq!(row["data"]["subject_id"], "one");
    }
    let mut tx = db.write("rec.nothing").await.unwrap();
    let data = json!({"title": "e", "subject_id": "two"});
    let moved = tx.update(&ctx, "matter", &id, data, 4).await;
    assert!(matches!(moved, Err(CommandError::Invalid(_))));
}

/// The generated reads an agent has do not ask who is asking.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Open {
    #[schemars(extend("x-agent" = true))]
    title: String,
    subject_id: Option<String>,
}

impl Entity for Open {
    const TYPE: &'static str = "open";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "title";
    const RETENTION_DAYS: Option<u32> = Some(30);
    const CUSTOMER: Option<Customer> = Some(Customer::GoesWith {
        field: "subject_id",
        gives: &["title"],
    });
}

#[tokio::test]
async fn an_agent_is_given_no_field_of_a_customers_record() {
    let said = refusal::<Open>().await;
    assert!(said.contains("no x-agent field"), "{said}");
}

/// One row each for the customers `one` and `two`.
async fn two_customers_rows() -> Site {
    let s = site().await;
    write(&s, "a", Some("one")).await;
    write(&s, "b", Some("two")).await;
    s
}

#[tokio::test]
async fn find_as_gives_a_customer_their_own_rows_only() {
    let s = two_customers_rows().await;
    let db = as_of(&s, customer("one"));
    let mut read = db.read().await.unwrap();
    let all = Find::all();
    let rows = read.records().find_as::<Matter>("matter", &all).await;
    let titles: Vec<String> = rows
        .unwrap()
        .into_iter()
        .map(|r| r.unwrap().title)
        .collect();
    assert_eq!(titles, ["a"]);
}

#[tokio::test]
async fn a_members_address_reads_the_callers_rows_only() {
    let s = two_customers_rows().await;
    let commands = Arc::new(Commands::new(Arc::new(RolePolicy)));
    let addresses = s.registry.addresses();
    let (_, mine) = addresses.iter().find(|(m, _)| *m == "rec").unwrap();
    for (id, title) in [("one", "a"), ("two", "b")] {
        let ctx = Ctx::system(customer(id));
        let request = mine.request(ctx, commands.clone(), s.pool.clone(), "");
        let Ok(Answer::Data { body, .. }) = mine.answer(request).await else {
            panic!("no answer");
        };
        assert_eq!(body, json!([title]));
    }
}

#[tokio::test]
async fn a_hook_reads_the_writing_customers_rows_only() {
    let s = two_customers_rows().await;
    let db = as_of(&s, customer("one"));
    let ctx = Ctx::system(customer("one"));
    let mut tx = db.write("rec.nothing").await.unwrap();
    tx.create(&ctx, "matter", json!({"title": "c"}))
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

/// A public page's read is nobody's.
#[tokio::test]
async fn a_read_from_the_registry_reaches_no_customers_row() {
    let s = two_customers_rows().await;
    let mut read = s.registry.read("rec", &s.pool).await.unwrap();
    let n = read.records().count("matter", &Find::all()).await.unwrap();
    assert_eq!(n, 0);
}

/// A reply that goes with the matter; its text is a customer's too.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Reply {
    text: String,
    #[schemars(extend("x-ref" = "matter"))]
    matter: String,
}

impl Entity for Reply {
    const TYPE: &'static str = "reply";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "text";
    const GOES_WITH: &[&str] = &["matter"];
}

/// The same, with its text in the log.
#[derive(Serialize, Deserialize, JsonSchema)]
struct LoudReply {
    text: String,
    #[schemars(extend("x-ref" = "matter"))]
    matter: String,
}

impl Entity for LoudReply {
    const TYPE: &'static str = "reply";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "text";
    const GOES_WITH: &[&str] = &["matter"];
    const AUDIT_VALUES: &'static [&'static str] = &["text"];
}

/// Points at a reply and stays.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Quote {
    #[schemars(extend("x-ref" = "reply"))]
    reply: String,
}

impl Entity for Quote {
    const TYPE: &'static str = "quote";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "reply";
}

struct With<E, F>(std::marker::PhantomData<fn() -> (E, F)>);

impl<E: Entity, F: Entity> Module for With<E, F> {
    fn manifest(&self) -> &'static str {
        MANIFEST
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Matter>();
        m.entity::<E>();
        m.entity::<F>();
    }
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Apart {
    title: String,
}

impl Entity for Apart {
    const TYPE: &'static str = "apart";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "title";
}

async fn checked<E: Entity, F: Entity>() -> Result<(), String> {
    let module: With<E, F> = With(Default::default());
    let (registry, ..) = build(Box::new(module)).await.unwrap();
    registry.check_customers().map_err(|e| e.to_string())
}

#[tokio::test]
async fn what_goes_with_a_customers_record_keeps_to_its_rules() {
    assert_eq!(checked::<Reply, Apart>().await, Ok(()));
    let held = checked::<Reply, Quote>().await.unwrap_err();
    assert!(held.contains("may not be held"), "{held}");
    assert!(held.contains("goes with matter"), "{held}");
    let loud = checked::<LoudReply, Apart>().await.unwrap_err();
    assert!(loud.contains("may hold free text"), "{loud}");
}
