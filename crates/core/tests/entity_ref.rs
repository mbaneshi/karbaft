//! `x-ref`: an entity field that holds the id of another entity's row.

use karb_core::auth::create_user;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::{Entity, EntityStore};
use karb_core::events::Bus;
use karb_core::module::{Capabilities, Module, ModuleBuilder, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Contact {
    name: String,
}

impl Entity for Contact {
    const TYPE: &'static str = "contact";
    const LABEL: &'static str = "مخاطب";
    const LABEL_PLURAL: &'static str = "مخاطبان";
    const TITLE_FIELD: &'static str = "name";
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Deal {
    title: String,
    #[schemars(extend("x-label" = "مخاطب", "x-ref" = "contact"))]
    contact: String,
    #[serde(default)]
    #[schemars(extend("x-ref" = "contact"))]
    referrer: Option<String>,
}

impl Entity for Deal {
    const TYPE: &'static str = "deal";
    const LABEL: &'static str = "معامله";
    const LABEL_PLURAL: &'static str = "معامله‌ها";
    const TITLE_FIELD: &'static str = "title";
}

struct Crm;

impl Module for Crm {
    fn manifest(&self) -> &'static str {
        "id = \"crm\"\nversion = \"0.1.0\"\nlabel = \"CRM\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Contact>();
        m.entity::<Deal>();
    }
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Orphan {
    #[schemars(extend("x-ref" = "nobody"))]
    other: String,
}

impl Entity for Orphan {
    const TYPE: &'static str = "orphan";
    const LABEL: &'static str = "-";
    const LABEL_PLURAL: &'static str = "-";
    const TITLE_FIELD: &'static str = "other";
}

struct Broken;

impl Module for Broken {
    fn manifest(&self) -> &'static str {
        "id = \"broken\"\nversion = \"0.1.0\"\nlabel = \"-\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Orphan>();
    }
}

struct T {
    _dir: tempfile::TempDir,
    commands: Commands,
    registry: ModuleRegistry,
    store: EntityStore,
    owner: Ctx,
}

async fn build(modules: Vec<Box<dyn Module>>) -> anyhow::Result<T> {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let owner = create_user(&pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let registry = ModuleRegistry::build(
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
        commands,
        registry,
        store: EntityStore::new(pool, Bus::new()),
        owner: Ctx::system(owner),
    })
}

impl T {
    async fn run(&self, name: &str, input: Value) -> Result<Value, CommandError> {
        self.commands.run(&self.owner, name, input).await
    }
    async fn create(&self, type_: &str, data: Value) -> Result<String, CommandError> {
        let out = self
            .run(&format!("{type_}.create"), json!({ "data": data }))
            .await?;
        Ok(out["id"].as_str().unwrap().to_owned())
    }
}

fn ref_error(e: CommandError, field: &str) {
    match e {
        CommandError::Invalid(errors) => {
            assert_eq!(errors.codes[&format!("/data/{field}")], "ref", "{errors:?}")
        }
        other => panic!("expected a ref error, got {other:?}"),
    }
}

#[tokio::test]
async fn a_reference_must_name_an_existing_row() {
    let t = build(vec![Box::new(Crm)]).await.unwrap();
    let ali = t.create("contact", json!({"name": "علی"})).await.unwrap();

    let deal = t
        .create("deal", json!({"title": "سایت", "contact": ali}))
        .await
        .unwrap();
    // Unknown, empty and wrong-type ids are refused, on create and update.
    ref_error(
        t.create("deal", json!({"title": "x", "contact": "nope"}))
            .await
            .unwrap_err(),
        "contact",
    );
    ref_error(
        t.create("deal", json!({"title": "x", "contact": ""}))
            .await
            .unwrap_err(),
        "contact",
    );
    ref_error(
        t.create("deal", json!({"title": "x", "contact": deal}))
            .await
            .unwrap_err(),
        "contact",
    );
    ref_error(
        t.run(
            "deal.update",
            json!({"id": deal, "version": 1, "data": {"title": "x", "contact": ali, "referrer": "nope"}}),
        )
        .await
        .unwrap_err(),
        "referrer",
    );
    // An optional reference may be null.
    let out = t
        .run(
            "deal.update",
            json!({"id": deal, "version": 1, "data": {"title": "y", "contact": ali, "referrer": null}}),
        )
        .await
        .unwrap();
    assert_eq!(out["version"], 2);
}

#[tokio::test]
async fn a_referenced_row_cannot_be_deleted() {
    let t = build(vec![Box::new(Crm)]).await.unwrap();
    let ali = t.create("contact", json!({"name": "علی"})).await.unwrap();
    let sara = t.create("contact", json!({"name": "سارا"})).await.unwrap();
    let deal = t
        .create(
            "deal",
            json!({"title": "سایت", "contact": ali, "referrer": sara}),
        )
        .await
        .unwrap();

    for who in [&ali, &sara] {
        let err = t
            .run("contact.delete", json!({"id": who, "version": 1}))
            .await
            .unwrap_err();
        assert_eq!(err.code(), "entity.referenced");
        let CommandError::EntityReferenced { by, count, .. } = err else {
            unreachable!()
        };
        assert_eq!((by.as_str(), count), ("deal", 1));
    }

    // Once nothing points at it, it goes.
    t.run("deal.delete", json!({"id": deal, "version": 1}))
        .await
        .unwrap();
    t.run("contact.delete", json!({"id": ali, "version": 1}))
        .await
        .unwrap();
    // A missing row is still "not found", not "referenced".
    let err = t
        .run("contact.delete", json!({"id": ali, "version": 1}))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "entity.not_found");
}

#[tokio::test]
async fn lists_get_the_target_titles() {
    let t = build(vec![Box::new(Crm)]).await.unwrap();
    let ali = t.create("contact", json!({"name": "علی"})).await.unwrap();
    t.create("deal", json!({"title": "یک", "contact": ali}))
        .await
        .unwrap();
    t.create("deal", json!({"title": "دو", "contact": ali}))
        .await
        .unwrap();
    let deal = t.registry.entity("deal").unwrap();
    assert_eq!(deal.refs.len(), 2);
    assert_eq!(deal.refs[0].target_table, "crm_contact");
    let contact = t.registry.entity("contact").unwrap();
    assert_eq!(contact.referenced_by.len(), 2);

    let list = t.store.list(&deal, None, None, 10).await.unwrap();
    let items = list["items"].as_array().unwrap().clone();
    let lookup = |ty: &str| t.registry.entity(ty);
    let titles = t
        .store
        .ref_titles(&deal, &lookup, &|_| true, &items)
        .await
        .unwrap();
    assert_eq!(Value::Object(titles), json!({ ali.clone(): "علی" }));
    // A caller who may not read contacts gets no titles.
    let none = t
        .store
        .ref_titles(&deal, &lookup, &|ty| ty != "contact", &items)
        .await
        .unwrap();
    assert!(none.is_empty());
}

#[tokio::test]
async fn an_unknown_target_stops_the_boot() {
    let err = build(vec![Box::new(Broken)]).await.err().unwrap();
    let msg = err.to_string();
    assert!(msg.contains("orphan") && msg.contains("nobody"), "{msg}");
}
