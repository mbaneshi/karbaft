//! Record types say which rows are public (`Entity::PUBLIC`): the generated
//! reads, asked for `rows: "public"`, answer with those rows and fields
//! only. Nothing is public until a type says so.

use karb_core::auth::{Actor, ActorKind, create_user};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::{Entity, PublicRule};
use karb_core::events::Bus;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Shelf {
    #[schemars(extend("x-agent" = true))]
    name: String,
    #[serde(default)]
    published: bool,
}

impl Entity for Shelf {
    const TYPE: &'static str = "shelf";
    const LABEL: &'static str = "قفسه";
    const LABEL_PLURAL: &'static str = "قفسه‌ها";
    const TITLE_FIELD: &'static str = "name";
    const PUBLIC: Option<PublicRule> = Some(PublicRule {
        flag: Some("published"),
        through: &[],
        fields: &["name"],
    });
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Book {
    #[schemars(extend("x-agent" = true))]
    name: String,
    /// Read by an agent, never shown to a visitor.
    #[serde(default)]
    #[schemars(extend("x-agent" = true))]
    cost: i64,
    #[serde(default)]
    #[schemars(extend("x-ref" = "shelf"))]
    shelf: Option<String>,
    #[serde(default)]
    published: bool,
}

impl Entity for Book {
    const TYPE: &'static str = "book";
    const LABEL: &'static str = "کتاب";
    const LABEL_PLURAL: &'static str = "کتاب‌ها";
    const TITLE_FIELD: &'static str = "name";
    const PUBLIC: Option<PublicRule> = Some(PublicRule {
        flag: Some("published"),
        through: &["shelf"],
        fields: &["name"],
    });
}

/// Says nothing about being public.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Memo {
    #[schemars(extend("x-agent" = true))]
    name: String,
    #[serde(default)]
    published: bool,
}

impl Entity for Memo {
    const TYPE: &'static str = "memo";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "name";
}

/// Every row is public: a type with nothing like a draft.
#[derive(Serialize, Deserialize, JsonSchema)]
struct Branch {
    #[schemars(extend("x-agent" = true))]
    name: String,
    #[serde(default)]
    #[schemars(extend("x-agent" = true))]
    note: String,
}

impl Entity for Branch {
    const TYPE: &'static str = "branch";
    const LABEL: &'static str = "شعبه";
    const LABEL_PLURAL: &'static str = "شعبه‌ها";
    const TITLE_FIELD: &'static str = "name";
    const PUBLIC: Option<PublicRule> = Some(PublicRule {
        flag: None,
        through: &[],
        fields: &["name"],
    });
}

struct Library;

impl Module for Library {
    fn manifest(&self) -> &'static str {
        "id = \"library\"\nversion = \"0.1.0\"\nlabel = \"-\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        // The referring type first: order must not matter.
        m.entity::<Book>();
        m.entity::<Shelf>();
        m.entity::<Memo>();
        m.entity::<Branch>();
    }
}

struct T {
    _dir: tempfile::TempDir,
    pool: SqlitePool,
    commands: Commands,
    owner: Ctx,
}

/// The same in one test run and never written here.
fn test_password() -> String {
    format!("pw-{}-rows", std::process::id())
}

async fn build(modules: Vec<Box<dyn Module>>) -> anyhow::Result<T> {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let owner = create_user(&pool, "owner", &test_password(), "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    ModuleRegistry::build(
        vec![],
        modules,
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        Bus::new(),
    )
    .await?;
    Ok(T {
        _dir: dir,
        pool,
        commands,
        owner: Ctx::system(owner),
    })
}

impl T {
    async fn run(&self, name: &str, input: Value) -> Result<Value, CommandError> {
        self.commands.run(&self.owner, name, input).await
    }
    async fn create(&self, type_: &str, data: Value) -> String {
        let out = self
            .run(&format!("{type_}.create"), json!({ "data": data }))
            .await
            .unwrap();
        out["id"].as_str().unwrap().to_owned()
    }
    async fn names(&self, type_: &str, input: Value) -> Vec<String> {
        let out = self.run(&format!("{type_}.find"), input).await.unwrap();
        let mut names: Vec<String> = out["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["data"]["name"].as_str().unwrap().to_owned())
            .collect();
        names.sort();
        names
    }
}

/// One book per way of being hidden, and one a visitor may see. Returns the
/// ids by name.
async fn books(t: &T) -> Vec<(&'static str, String)> {
    let open = t
        .create("shelf", json!({"name": "open", "published": true}))
        .await;
    let closed = t
        .create("shelf", json!({"name": "closed", "published": false}))
        .await;
    let rows = [
        ("shown", Some(&open), true),
        ("draft", Some(&open), false),
        ("on a closed shelf", Some(&closed), true),
        ("on no shelf", None, true),
    ];
    let mut out = Vec::new();
    for (name, shelf, published) in rows {
        let data = json!({"name": name, "cost": 7, "shelf": shelf, "published": published});
        out.push((name, t.create("book", data).await));
    }
    out
}

#[tokio::test]
async fn find_returns_public_rows_and_public_fields_only() {
    let t = build(vec![Box::new(Library)]).await.unwrap();
    books(&t).await;

    assert_eq!(t.names("book", json!({"rows": "public"})).await, ["shown"]);
    let out = t.run("book.find", json!({"rows": "public"})).await.unwrap();
    assert_eq!(out["items"][0]["data"], json!({"name": "shown"}));

    // Without the input, and with "all", nothing changes.
    assert_eq!(t.names("book", json!({})).await.len(), 4);
    assert_eq!(t.names("book", json!({"rows": "all"})).await.len(), 4);
}

/// A person who holds only `perms`, and the agent that acts for them.
fn holding(perms: &[&str], kind: ActorKind) -> Ctx {
    Ctx::system(Actor {
        sub: "colleague".into(),
        username: "colleague".into(),
        perms: perms.iter().map(|p| (*p).to_owned()).collect(),
        kind,
    })
}

#[tokio::test]
async fn who_may_only_read_sees_public_rows_and_is_refused_the_rest() {
    let t = build(vec![Box::new(Library)]).await.unwrap();
    let ids = books(&t).await;
    for kind in [ActorKind::Human, ActorKind::Agent] {
        let reader = holding(&["book:read"], kind);
        let out = t
            .commands
            .run(&reader, "book.find", json!({}))
            .await
            .unwrap();
        assert_eq!(out["items"].as_array().unwrap().len(), 1, "{out}");
        assert_eq!(out["items"][0]["data"], json!({"name": "shown"}));
        // Asked for, not silently narrowed.
        for (command, input) in [
            ("book.find", json!({"rows": "all"})),
            ("book.read", json!({"id": ids[1].1, "rows": "all"})),
        ] {
            let got = t.commands.run(&reader, command, input).await;
            assert!(
                matches!(got, Err(CommandError::Forbidden { .. })),
                "{got:?}"
            );
        }
        let got = t
            .commands
            .run(&reader, "book.read", json!({"id": ids[1].1}))
            .await;
        assert!(matches!(got, Err(CommandError::EntityNotFound)), "{got:?}");
    }
}

#[tokio::test]
async fn who_may_edit_and_their_agent_see_every_row() {
    let t = build(vec![Box::new(Library)]).await.unwrap();
    books(&t).await;
    let editor = holding(&["book:read", "book:write"], ActorKind::Human);
    let agent = Ctx::system(Actor::agent_for(&t.owner.actor));
    for ctx in [&t.owner, &agent, &editor] {
        let out = t.commands.run(ctx, "book.find", json!({})).await.unwrap();
        assert_eq!(out["items"].as_array().unwrap().len(), 4);
        assert_eq!(out["items"][0]["data"]["cost"], 7);
    }
}

#[tokio::test]
async fn a_type_with_no_rule_reads_as_before_to_who_may_read() {
    let t = build(vec![Box::new(Library)]).await.unwrap();
    t.create("memo", json!({"name": "note"})).await;
    let reader = holding(&["memo:read"], ActorKind::Agent);
    let out = t
        .commands
        .run(&reader, "memo.find", json!({}))
        .await
        .unwrap();
    assert_eq!(out["items"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn a_hidden_row_reads_as_one_that_is_not_there() {
    let t = build(vec![Box::new(Library)]).await.unwrap();
    for (name, id) in books(&t).await {
        let got = t
            .run("book.read", json!({"id": id, "rows": "public"}))
            .await;
        if name == "shown" {
            assert_eq!(got.unwrap()["data"], json!({"name": "shown"}));
        } else {
            assert!(
                matches!(got, Err(CommandError::EntityNotFound)),
                "{name} was readable"
            );
        }
        assert!(t.run("book.read", json!({"id": id})).await.is_ok());
    }
}

#[tokio::test]
async fn a_public_search_cannot_ask_about_a_field_a_visitor_does_not_see() {
    let t = build(vec![Box::new(Library)]).await.unwrap();
    books(&t).await;
    let by_cost = json!({"rows": "public", "where": {"cost": 7}});
    assert!(matches!(
        t.run("book.find", by_cost).await,
        Err(CommandError::Invalid(_))
    ));
    let by_name = json!({"rows": "public", "where": {"name": "draft"}});
    assert!(t.names("book", by_name).await.is_empty());
}

#[tokio::test]
async fn a_type_with_no_flag_shows_every_row_and_still_only_public_fields() {
    let t = build(vec![Box::new(Library)]).await.unwrap();
    t.create("branch", json!({"name": "center", "note": "back door"}))
        .await;
    let out = t
        .run("branch.find", json!({"rows": "public"}))
        .await
        .unwrap();
    assert_eq!(out["items"].as_array().unwrap().len(), 1);
    assert_eq!(out["items"][0]["data"], json!({"name": "center"}));
}

#[tokio::test]
async fn a_type_that_says_nothing_has_no_public_row() {
    let t = build(vec![Box::new(Library)]).await.unwrap();
    let id = t
        .create("memo", json!({"name": "note", "published": true}))
        .await;
    assert!(t.names("memo", json!({"rows": "public"})).await.is_empty());
    assert!(matches!(
        t.run("memo.read", json!({"id": id, "rows": "public"}))
            .await,
        Err(CommandError::EntityNotFound)
    ));
    assert_eq!(t.names("memo", json!({})).await, ["note"]);
}

#[tokio::test]
async fn only_json_true_is_public() {
    let t = build(vec![Box::new(Library)]).await.unwrap();
    let id = t
        .create("shelf", json!({"name": "one", "published": true}))
        .await;
    for stored in [r#""true""#, "1", "null"] {
        sqlx::query(
            "UPDATE library_shelf SET data = json_set(data, '$.published', json(?)) WHERE id = ?",
        )
        .bind(stored)
        .bind(&id)
        .execute(&t.pool)
        .await
        .unwrap();
        assert!(
            t.names("shelf", json!({"rows": "public"})).await.is_empty(),
            "{stored} counted as public"
        );
    }
}

macro_rules! broken {
    ($module:ident, $record:ident, $rule:expr, $($extra:tt)*) => {
        #[derive(Serialize, Deserialize, JsonSchema)]
        struct $record {
            name: String,
            #[serde(default)]
            published: bool,
            #[serde(default)]
            #[schemars(extend("x-ref" = "memo"))]
            memo: Option<String>,
            #[serde(default)]
            #[schemars(extend("x-ref" = "twin"))]
            twin: Option<String>,
        }

        impl Entity for $record {
            const TYPE: &'static str = "twin";
            const LABEL: &'static str = "-";
            const LABEL_PLURAL: &'static str = "-";
            const TITLE_FIELD: &'static str = "name";
            const PUBLIC: Option<PublicRule> = Some($rule);
            $($extra)*
        }

        struct $module;

        impl Module for $module {
            fn manifest(&self) -> &'static str {
                "id = \"broken\"\nversion = \"0.1.0\"\nlabel = \"-\"\nkernel = \">=0.1\"\n"
            }
            fn register(&self, m: &mut ModuleBuilder) {
                m.entity::<$record>();
                m.entity::<Memo>();
            }
        }
    };
}

const fn rule(
    flag: &'static str,
    through: &'static [&'static str],
    fields: &'static [&'static str],
) -> PublicRule {
    PublicRule {
        flag: Some(flag),
        through,
        fields,
    }
}

broken!(FlagIsText, A, rule("name", &[], &["name"]),);
broken!(FlagIsMissing, B, rule("live", &[], &["name"]),);
broken!(FieldIsMissing, C, rule("published", &[], &["price"]),);
broken!(
    ThroughIsNotAReference,
    D,
    rule("published", &["name"], &["name"]),
);
broken!(ThroughHasNoRule, E, rule("published", &["memo"], &["name"]),);
broken!(ThroughItself, F, rule("published", &["twin"], &["name"]),);
broken!(
    PersonalRecord,
    G,
    rule("published", &[], &["name"]),
    const RETENTION_DAYS: Option<u32> = Some(30);
);
broken!(
    VisitorInput,
    H,
    rule("published", &[], &["name"]),
    const INTAKE_FIELDS: &'static [&'static str] = &["name"];
);
broken!(NoPublicField, I, rule("published", &[], &[]),);

#[tokio::test]
async fn a_rule_that_cannot_be_applied_stops_the_boot() {
    let cases: [(&str, Box<dyn Module>); 9] = [
        ("flag is not true/false", Box::new(FlagIsText)),
        ("flag is not a field", Box::new(FlagIsMissing)),
        ("a public field is not a field", Box::new(FieldIsMissing)),
        (
            "through is not a reference",
            Box::new(ThroughIsNotAReference),
        ),
        ("through a type with no rule", Box::new(ThroughHasNoRule)),
        ("through itself", Box::new(ThroughItself)),
        ("a record with a retention rule", Box::new(PersonalRecord)),
        ("a record a visitor fills in", Box::new(VisitorInput)),
        ("no public field named", Box::new(NoPublicField)),
    ];
    for (why, module) in cases {
        let Err(e) = build(vec![module]).await else {
            panic!("booted: {why}");
        };
        assert!(format!("{e:#}").contains("public rule"), "{why}: {e:#}");
    }
}
