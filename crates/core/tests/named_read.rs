//! A named read: three answers kept apart, only what is given, and a read that
//! is the owner's while it loads and the asker's again afterwards.

use karb_core::auth::{Actor, create_user};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::module::{
    Capabilities, Entitled, Entitlements, Module, ModuleBuilder, ModuleRegistry,
};
use karb_core::module_db::Read;
use karb_core::sdk::{Column, Entity, Find, NamedRead, PageError, SideTable, SitemapEntry};
use karb_core::{db, policy::RolePolicy, settings::Registry};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Person {
    name: String,
    phone: String,
}

impl Entity for Person {
    const TYPE: &'static str = "person";
    const LABEL: &'static str = "p";
    const LABEL_PLURAL: &'static str = "p";
    const TITLE_FIELD: &'static str = "name";
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Visit {
    day: String,
}

impl Entity for Visit {
    const TYPE: &'static str = "visit";
    const LABEL: &'static str = "v";
    const LABEL_PLURAL: &'static str = "v";
    const TITLE_FIELD: &'static str = "day";
}

fn mark() -> SideTable {
    SideTable::new("people_mark")
        .key("person", Column::Id)
        .required("at", Column::Moment)
        .goes_with("person")
}

/// The asker's own side table: not the owner's to read.
fn desk_mark() -> SideTable {
    SideTable::new("desk_mark")
        .key("visit", Column::Id)
        .required("at", Column::Moment)
        .goes_with("visit")
}

/// Everybody of a name, the first of them, and whether it is marked.
async fn by_name(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let name = asked["name"].as_str().unwrap_or_default();
    match name {
        "broken" => return Err(anyhow::anyhow!("it broke").into()),
        "gap" => return Ok(json!({"first": {"name": "x"}, "all": []})),
        "nested" => {
            return Ok(
                json!({"first": {"name": "a", "marked": true, "note": {"phone": "0912"}}, "all": []}),
            );
        }
        "no part" => return Ok(json!({"first": null})),
        "asks" => {
            read.ask("people.by_name", json!({})).await?;
        }
        "others" => {
            read.records().find("visit", &Find::all()).await?;
        }
        "others' table" => {
            read.row(&desk_mark(), "x").await?;
        }
        _ => {}
    }
    let found = read.records();
    let found = { found }
        .find("person", &Find::all().eq("name", name))
        .await?;
    let mut first = Value::Null;
    if let Some(p) = found.first() {
        let id = p["id"].as_str().unwrap_or_default();
        let marked = read.row(&mark(), id).await?.is_some();
        first = json!({"name": p["data"]["name"], "marked": marked, "note": null,
                       "phone": p["data"]["phone"]});
    }
    let all: Vec<Value> = found.iter().map(|p| p["data"].clone()).collect();
    Ok(json!({"first": first, "all": all}))
}

fn good() -> NamedRead {
    NamedRead::new("people.by_name")
        .value("first")
        .gives(&["name", "marked", "note"])
        .rows("all")
        .gives(&["name"])
        .narrow_by(&["name"])
        .load(|read, asked| Box::pin(by_name(read, asked)))
}

struct People(fn() -> NamedRead);

impl Module for People {
    fn manifest(&self) -> &'static str {
        "id = 'people'\nversion = '0.1.0'\nlabel = 'p'\nkernel = '>=0.0.1'"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Person>();
        m.setup(mark());
        m.named_read((self.0)());
    }
}

struct Desk(&'static str);

impl Module for Desk {
    fn manifest(&self) -> &'static str {
        self.0
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Visit>();
        m.setup(desk_mark());
    }
}

const ASKS: &str =
    "id = 'desk'\nversion = '0.1.0'\nlabel = 'd'\nkernel = '>=0.0.1'\nasks = ['people.by_name']";
const SILENT: &str = "id = 'desk'\nversion = '0.1.0'\nlabel = 'd'\nkernel = '>=0.0.1'";

struct Site {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    commands: Commands,
    modules: ModuleRegistry,
    owner: Actor,
}

/// The site has paid for everything but this feature.
struct Unpaid(&'static str);

#[async_trait::async_trait]
impl Entitlements for Unpaid {
    fn entitled(&self, feature: &str) -> Entitled {
        if feature != self.0 {
            return Entitled::Free;
        }
        let unit = "month".to_owned();
        Entitled::No {
            unit,
            expired: true,
        }
    }
}

async fn site(modules: Vec<Box<dyn Module>>) -> anyhow::Result<Site> {
    site_unpaid(modules, "").await
}

async fn site_unpaid(modules: Vec<Box<dyn Module>>, unpaid: &'static str) -> anyhow::Result<Site> {
    let dir = tempfile::tempdir()?;
    let pool = db::open(dir.path()).await?;
    let owner = create_user(&pool, "owner", "pw-123456", "admin").await?;
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let modules = ModuleRegistry::build_gated(
        vec![],
        modules,
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
        Arc::new(Unpaid(unpaid)),
    )
    .await?;
    let s = Site {
        _dir: dir,
        pool,
        commands,
        modules,
        owner,
    };
    Ok(s)
}

impl Site {
    async fn both() -> Site {
        let s = site(vec![Box::new(People(good)), Box::new(Desk(ASKS))]);
        let s = s.await.unwrap();
        let ctx = Ctx::system(s.owner.clone());
        for (type_, data) in [
            ("person", json!({"name": "a", "phone": "09120000001"})),
            ("person", json!({"name": "a", "phone": "09120000002"})),
            ("visit", json!({"day": "today"})),
        ] {
            let (name, input) = (format!("{type_}.create"), json!({"data": data}));
            s.commands.run(&ctx, &name, input).await.unwrap();
        }
        sqlx::query(
            "INSERT INTO people_mark (person, at)
             SELECT id, '2026-12-31T00:00:00.000Z' FROM people_person",
        )
        .execute(&s.pool)
        .await
        .unwrap();
        s
    }

    async fn read(&self) -> Read {
        self.modules.read("desk", &self.pool).await.unwrap()
    }

    async fn ask(&self, narrow: Value) -> Result<Option<Value>, CommandError> {
        self.read().await.ask("people.by_name", narrow).await
    }
}

fn says(e: CommandError) -> String {
    match e {
        CommandError::Other(e) => format!("{e:#}"),
        e => format!("{e:?}"),
    }
}

#[tokio::test]
async fn only_what_is_given_leaves_the_owner() {
    let s = Site::both().await;
    let got = s.ask(json!({"name": "a"})).await.unwrap().unwrap();
    assert_eq!(
        got,
        json!({"first": {"name": "a", "marked": true, "note": null},
               "all": [{"name": "a"}, {"name": "a"}]})
    );
}

#[tokio::test]
async fn nobody_there_nothing_found_and_no_rows_are_three_answers() {
    let s = Site::both().await;
    let none = s.ask(json!({"name": "nobody"})).await.unwrap().unwrap();
    assert_eq!(none, json!({"first": null, "all": []}));

    let ctx = Ctx::system(s.owner.clone());
    let off = json!({"module": "people", "enabled": false});
    s.commands
        .run(&ctx, "modules.set_enabled", off)
        .await
        .unwrap();
    assert_eq!(s.ask(json!({"name": "a"})).await.unwrap(), None, "off");

    let alone = site(vec![Box::new(Desk(ASKS))]).await.unwrap();
    assert_eq!(
        alone.ask(json!({})).await.unwrap(),
        None,
        "not in the build"
    );
}

#[tokio::test]
async fn a_given_field_that_did_not_come_or_holds_more_is_an_error() {
    let s = Site::both().await;
    for name in ["gap", "no part", "nested"] {
        let e = says(s.ask(json!({"name": name})).await.unwrap_err());
        assert!(e.contains("people.by_name"), "{e}");
    }
}

#[tokio::test]
async fn an_owner_that_answers_asks_nobody() {
    let s = Site::both().await;
    let e = says(s.ask(json!({"name": "asks"})).await.unwrap_err());
    assert!(e.contains("nothing is asked from here"), "{e}");
}

/// The owner reaches its own records and side tables and not the asker's; the
/// asker has its own again, and may ask again, after an answer and an error.
#[tokio::test]
async fn the_read_is_the_owners_and_then_the_askers_again() {
    let s = Site::both().await;
    let mut read = s.read().await;
    for (name, fine) in [
        ("a", true),
        ("broken", false),
        ("others", false),
        ("others' table", false),
        ("a", true),
    ] {
        let got = read.ask("people.by_name", json!({"name": name})).await;
        assert_eq!(got.is_ok(), fine, "{name}: {got:?}");
        let own = read.records().count("visit", &Find::all()).await;
        assert_eq!(own.unwrap(), 1, "after {name}");
        let theirs = read.records().count("person", &Find::all()).await;
        assert!(theirs.is_err(), "after {name}");
        assert!(read.row(&desk_mark(), "x").await.is_ok(), "after {name}");
        assert!(read.row(&mark(), "x").await.is_err(), "after {name}");
        assert!(read.row(&mark(), "x").await.is_err(), "after {name}");
    }
}

#[tokio::test]
async fn it_is_narrowed_by_what_was_declared_and_plain() {
    let s = Site::both().await;
    for bad in [
        json!({"phone": "0912"}),
        json!({"name": null}),
        json!({"name": ["a"]}),
        json!({"name": {"$ne": ""}}),
        json!("a"),
    ] {
        assert!(s.ask(bad.clone()).await.is_err(), "{bad}");
    }
}

#[tokio::test]
async fn a_module_asks_only_what_its_manifest_says() {
    let s = site(vec![Box::new(People(good)), Box::new(Desk(SILENT))]);
    let e = says(s.await.unwrap().ask(json!({})).await.unwrap_err());
    assert!(e.contains("does not say that it asks"), "{e}");
}

#[tokio::test]
async fn a_wrong_declaration_stops_the_start() {
    type Wrong = (fn() -> NamedRead, &'static str);
    let wrong: [Wrong; 5] = [
        (
            || {
                NamedRead::new("people.other")
                    .value("a")
                    .gives(&["b"])
                    .load(|r, a| Box::pin(by_name(r, a)))
            },
            "no such read",
        ),
        (
            || {
                NamedRead::new("desk.by_name")
                    .value("a")
                    .gives(&["b"])
                    .load(|r, a| Box::pin(by_name(r, a)))
            },
            "not of people",
        ),
        (
            || NamedRead::new("people.by_name").value("a").gives(&["b"]),
            "loads nothing",
        ),
        (
            || {
                NamedRead::new("people.by_name")
                    .value("a")
                    .load(|r, a| Box::pin(by_name(r, a)))
            },
            "gives",
        ),
        (
            || NamedRead::new("people.by_name").load(|r, a| Box::pin(by_name(r, a))),
            "gives",
        ),
    ];
    for (read, why) in wrong {
        let e = site(vec![Box::new(People(read)), Box::new(Desk(ASKS))]).await;
        let e = format!("{:#}", e.err().expect(why));
        assert!(e.contains(why), "{e}");
    }
}

#[test]
#[should_panic(expected = "gives twice")]
fn a_part_gives_once() {
    let one = NamedRead::new("people.by_name").value("a").gives(&["b"]);
    one.gives(&["phone"]);
}

const SHOWS: &str = "id = 'desk'\nversion = '0.1.0'\nlabel = 'd'\nkernel = '>=0.0.1'\nreads = ['people']\nasks = ['people.by_name']";
const ITSELF: &str =
    "id = 'desk'\nversion = '0.1.0'\nlabel = 'd'\nkernel = '>=0.0.1'\nasks = ['desk.day']";

/// Whose pages show the owner's rows is answered when the owner is off by
/// hand.
#[tokio::test]
async fn off_by_hand_still_answers_whose_pages_show_its_rows() {
    let s = site(vec![Box::new(People(good)), Box::new(Desk(SHOWS))]);
    let s = s.await.unwrap();
    let ctx = Ctx::system(s.owner.clone());
    let off = json!({"module": "people", "enabled": false});
    s.commands
        .run(&ctx, "modules.set_enabled", off)
        .await
        .unwrap();
    let none = json!({"first": null, "all": []});
    assert_eq!(s.ask(json!({"name": "a"})).await.unwrap(), Some(none));
}

/// The program asks without a manifest and is told the same with the owner on
/// or off: only what is given, narrowed as declared; no owner is `None`, a
/// name the owner does not declare an error.
#[tokio::test]
async fn the_program_asks_by_name_on_or_off() {
    let s = Site::both().await;
    let ctx = Ctx::system(s.owner.clone());
    let ask = |name: &'static str, narrow| s.modules.ask(&s.pool, name, narrow);
    for on in [true, false] {
        let switch = json!({"module": "people", "enabled": on});
        s.commands
            .run(&ctx, "modules.set_enabled", switch)
            .await
            .unwrap();
        let got = ask("people.by_name", json!({"name": "a"})).await.unwrap();
        let want = json!({"first": {"name": "a", "marked": true, "note": null},
                          "all": [{"name": "a"}, {"name": "a"}]});
        assert_eq!(got, Some(want));
        assert_eq!(ask("gone.by_name", json!({})).await.unwrap(), None);
        let wrong = ask("people.by_phone", json!({})).await.unwrap_err();
        assert!(says(wrong).contains("no such read"));
        let wrong = ask("people.by_name", json!({"phone": "x"})).await;
        assert!(says(wrong.unwrap_err()).contains("narrowed by"));
        // While it loads it is the owner's read, and asks nobody.
        for asks in ["asks", "others", "others' table"] {
            assert!(ask("people.by_name", json!({"name": asks})).await.is_err());
        }
    }
}

/// A read for the program alone: a module that says it asks it stops the start.
#[tokio::test]
async fn what_the_program_alone_asks_no_module_does() {
    let closed = || good().for_the_program();
    let refused = site(vec![Box::new(People(closed)), Box::new(Desk(ASKS))]).await;
    let said = format!("{:#}", refused.err().expect("must fail"));
    assert!(said.contains("the program alone"), "{said}");
    let s = site(vec![Box::new(People(closed)), Box::new(Desk(SILENT))]).await;
    let s = s.unwrap();
    let got = s
        .modules
        .ask(&s.pool, "people.by_name", json!({"name": "a"}));
    assert!(got.await.unwrap().is_some());
    // What a block tells it: only words it takes, and only such a read.
    let reads = s.modules.screen_reads();
    assert!(reads.answers_program("people.by_name", &["name"]));
    assert!(!reads.answers_program("people.by_name", &["name", "phone"]));
    assert!(!reads.answers_program("people.gone", &[]));
    assert!(reads.answers_program("nobody.block", &["name"]));
    let open = site(vec![Box::new(People(good))]).await.unwrap();
    let open = open.modules.screen_reads();
    assert!(!open.answers_program("people.by_name", &["name"]));
}

/// A locked owner answers nobody, also not whose pages show its rows.
#[tokio::test]
async fn a_locked_owner_answers_nobody() {
    for asker in [SHOWS, ASKS] {
        let all: Vec<Box<dyn Module>> = vec![Box::new(People(good)), Box::new(Desk(asker))];
        let s = site_unpaid(all, "module:people").await.unwrap();
        assert!(!s.modules.is_enabled("people") && s.modules.is_enabled("desk"));
        assert_eq!(s.ask(json!({"name": "a"})).await.unwrap(), None, "{asker}");
    }
}

#[tokio::test]
async fn a_module_does_not_ask_itself() {
    let e = site(vec![Box::new(Desk(ITSELF))]).await.err().unwrap();
    assert!(format!("{e:#}").contains("asks itself"), "{e:#}");
}

struct Lacks(&'static str);

#[async_trait::async_trait]
impl karb_core::sdk::Readiness for Lacks {
    async fn missing(&self) -> anyhow::Result<karb_core::sdk::Missing> {
        Ok(karb_core::sdk::Missing::NotOnPanel(self.0))
    }
}

struct Saying(&'static str, bool);

impl Module for Saying {
    fn manifest(&self) -> &'static str {
        self.0
    }
    fn register(&self, m: &mut ModuleBuilder) {
        if self.1 {
            m.readiness(|_| Lacks("gap"));
        }
    }
}

const A: &str = "id = 'a'\nversion = '0.1.0'\nlabel = 'a'\nkernel = '>=0.0.1'";
const B: &str = "id = 'b'\nversion = '0.1.0'\nlabel = 'b'\nkernel = '>=0.0.1'";
const C: &str = "id = 'c'\nversion = '0.1.0'\nlabel = 'c'\nkernel = '>=0.0.1'\nreads = ['a', 'b']";

/// What pages lack is said by one: the owner of the rows, or the module.
#[tokio::test]
async fn a_reader_lacks_what_its_one_source_lacks_and_two_stop_the_start() {
    let all = |a, b, c| -> Vec<Box<dyn Module>> {
        vec![
            Box::new(Saying(A, a)),
            Box::new(Saying(B, b)),
            Box::new(Saying(C, c)),
        ]
    };
    for (a, b, c) in [(false, true, false), (false, false, true)] {
        let s = site(all(a, b, c)).await.unwrap();
        let said = s.modules.readiness();
        assert!(said.iter().any(|(id, _)| id == "c"), "{a} {b} {c}");
    }
    for (a, b, c) in [(true, true, false), (true, false, true)] {
        let e = site(all(a, b, c)).await.err().expect("must not start");
        assert!(
            format!("{e:#}").contains("module c: more than one says"),
            "{e:#}"
        );
    }
}

/// Lists an address in the sitemap, or fails to.
struct Lists(&'static str, bool);

impl Module for Lists {
    fn manifest(&self) -> &'static str {
        self.0
    }
    fn register(&self, m: &mut ModuleBuilder) {
        if self.1 {
            m.sitemap(|read| {
                Box::pin(async move {
                    // It reads with nothing of the asker's.
                    let own = read.records().find("visit", &Find::all()).await;
                    assert!(own.is_err());
                    Ok(vec![SitemapEntry {
                        path: "/a".into(),
                        lastmod: "2026-12-01".into(),
                    }])
                })
            });
        } else {
            m.sitemap(|_| Box::pin(async { Err(PageError::NotFound) }));
        }
    }
}

/// The kernel's own read: what a visitor may see, one failure left out, and no
/// name but those of its list.
#[tokio::test]
async fn the_kernel_answers_its_own_reads_from_a_closed_list() {
    let asks = "id = 'desk'\nversion = '0.1.0'\nlabel = 'd'\nkernel = '>=0.0.1'\nasks = ['kernel.sitemap']";
    let good = "id = 'good'\nversion = '0.1.0'\nlabel = 'g'\nkernel = '>=0.0.1'";
    let bad = "id = 'bad'\nversion = '0.1.0'\nlabel = 'b'\nkernel = '>=0.0.1'";
    let all = || -> Vec<Box<dyn Module>> {
        vec![
            Box::new(Lists(bad, false)),
            Box::new(Desk(asks)),
            Box::new(Lists(good, true)),
        ]
    };
    let one = json!({"entries": [{"path": "/a", "lastmod": "2026-12-01"}]});
    let s = site(all()).await.unwrap();
    let mut read = s.read().await;
    let got = read.ask("kernel.sitemap", json!({})).await.unwrap();
    assert_eq!(got, Some(one));
    // The read is the asker's again.
    let mine = read.records().find("visit", &Find::all()).await;
    assert!(mine.unwrap().is_empty());
    let s = site_unpaid(all(), "module:good").await.unwrap();
    let got = s.read().await.ask("kernel.sitemap", json!({})).await;
    assert_eq!(got.unwrap(), Some(json!({"entries": []})));

    let made_up =
        "id = 'desk'\nversion = '0.1.0'\nlabel = 'd'\nkernel = '>=0.0.1'\nasks = ['kernel.users']";
    let e = site(vec![Box::new(Desk(made_up))]).await.err().unwrap();
    assert!(e.to_string().contains("no such read"), "{e:#}");
    let s = site(vec![Box::new(Desk(SILENT))]).await.unwrap();
    let e = s.read().await.ask("kernel.sitemap", json!({})).await;
    assert!(says(e.unwrap_err()).contains("does not say"));
}

#[tokio::test]
async fn the_packs_a_site_was_made_from_are_ids_and_nothing_else() {
    let asks =
        "id = 'desk'\nversion = '0.1.0'\nlabel = 'd'\nkernel = '>=0.0.1'\nasks = ['kernel.packs']";
    let s = site(vec![Box::new(Desk(asks))]).await.unwrap();
    let got = s.read().await.ask("kernel.packs", json!({})).await;
    assert_eq!(got.unwrap(), Some(json!({"ids": []})));
    for (pack, key) in [("salon", "a"), ("salon", "b"), ("dental", "a")] {
        let row = "INSERT INTO pack_seed (pack_id, key, entity_type, entity_id) VALUES (?, ?, 'page', 'x')";
        let row = sqlx::query(row).bind(pack).bind(key);
        row.execute(&s.pool).await.unwrap();
    }
    let got = s.read().await.ask("kernel.packs", json!({})).await;
    assert_eq!(got.unwrap(), Some(json!({"ids": ["dental", "salon"]})));
}

fn with_screen(right: &'static str) -> NamedRead {
    NamedRead::new("people.by_screen")
        .value("first")
        .of::<There>()
        .screen("p", right)
        .load(|read, asked| Box::pin(by_name(read, asked)))
}

#[tokio::test]
async fn a_screen_read_with_a_made_up_right_stops_the_start() {
    let typo = || with_screen("persn:read");
    let s = site(vec![Box::new(People(typo))]).await.unwrap();
    let checked = s.modules.check_waiting_rights(&s.commands);
    let e = format!("{:#}", checked.expect_err("the start must stop"));
    assert!(
        e.contains("people.by_screen") && e.contains("persn:read"),
        "{e}"
    );
}

/// Who is there on one day, as a page shows it.
#[derive(Serialize, JsonSchema)]
struct There {
    #[schemars(extend("x-label" = "نام"))]
    name: String,
    #[schemars(extend("x-label" = "مانده", "x-money" = true))]
    owed_rial: i64,
    #[schemars(extend("x-label" = "یادداشت"))]
    note: Option<String>,
}

macro_rules! row_of {
    ($name:ident, $($field:tt)*) => {
        #[derive(Serialize, JsonSchema)]
        struct $name {
            $($field)*
        }
    };
}
row_of!(NoLabel, name: String);
row_of!(EmptyLabel, #[schemars(extend("x-label" = " "))] name: String);
row_of!(Hidden, #[schemars(extend("x-label" = "l", "x-hidden" = true))] phone: String);
row_of!(Listing, #[schemars(extend("x-label" = "l"))] names: Vec<String>);
row_of!(Nested, #[schemars(extend("x-label" = "l"))] there: There);
row_of!(MadeUpWord, #[schemars(extend("x-label" = "l", "x-colour" = "red"))] name: String);
row_of!(MoneyInText, #[schemars(extend("x-label" = "l", "x-money" = true))] owed: String);
row_of!(MonthInNumber, #[schemars(extend("x-label" = "l", "x-month" = true))] month: i64);

/// A screen's read of one value and rows, both of `T`.
fn shown_as<T: JsonSchema>() -> NamedRead {
    NamedRead::new("people.day")
        .value("first")
        .of::<T>()
        .rows("all")
        .of::<T>()
        .screen("p", "person:read")
        .load(|_, _| {
            Box::pin(async {
                let one = There {
                    name: "a".into(),
                    owed_rial: 5,
                    note: None,
                };
                let one = serde_json::to_value(one).unwrap();
                Ok(json!({"first": one, "all": [one, one]}))
            })
        })
}

/// A part of a type gives that type's fields, and the server is told how each
/// is shown, in a record's words.
#[tokio::test]
async fn a_part_of_a_type_gives_its_fields_and_says_how_they_are_shown() {
    let s = site(vec![Box::new(People(shown_as::<There>))]).await;
    let s = s.unwrap();
    let reads = s.modules.screen_reads();
    let screens = reads.screens();
    let one = &screens[0];
    assert_eq!(one.fields, ["name", "note", "owed_rial", "all"]);
    for (key, rows) in [("first", false), ("all", true)] {
        let part = &one.parts[key];
        assert_eq!(part["list"], rows);
        let field = &part["schema"]["properties"]["owed_rial"];
        assert_eq!(
            (&field["x-label"], &field["x-money"]),
            (&json!("مانده"), &json!(true))
        );
    }
    let got = reads.load_screen(&s.pool, "people.day", json!({})).await;
    let row = json!({"name": "a", "note": null, "owed_rial": 5});
    assert_eq!(got.unwrap(), json!({"first": row, "all": [row, row]}));
}

/// A field without a label, one that is not one plain value, and a word no
/// record knows stop the start, with the read, the part and the field named.
#[tokio::test]
async fn a_shown_part_that_does_not_say_how_stops_the_start() {
    for (read, why) in [
        (shown_as::<NoLabel> as fn() -> NamedRead, "name: no x-label"),
        (shown_as::<EmptyLabel>, "name: no x-label"),
        (shown_as::<Hidden>, "phone: x-hidden in a read"),
        (shown_as::<Listing>, "names: not one plain value"),
        (shown_as::<Nested>, "there: not one plain value"),
        (shown_as::<MadeUpWord>, "x-colour at /properties/name"),
        (shown_as::<MoneyInText>, "x-money at /properties/owed"),
        (shown_as::<MonthInNumber>, "x-month at /properties/month"),
    ] {
        let e = site(vec![Box::new(People(read))]).await.err().expect(why);
        let e = format!("{e:#}");
        assert!(e.contains("people.day: first") && e.contains(why), "{e}");
    }
}

/// Names alone do not say how a field is shown.
#[tokio::test]
async fn a_screen_does_not_take_a_part_that_only_gives_names() {
    let read = || good().screen("p", "person:read");
    let e = site(vec![Box::new(People(read))]).await.err().unwrap();
    let e = format!("{e:#}");
    assert!(
        e.contains("people.by_name: first") && e.contains("say `of` a type"),
        "{e}"
    );
}

#[test]
#[should_panic(expected = "gives twice")]
fn a_part_is_of_one_type_or_gives() {
    let one = NamedRead::new("people.day").value("a").gives(&["b"]);
    one.of::<There>();
}

/// Says whose it is, or forgets to ask.
async fn own_rows(read: &mut Read, _: Value, asks: bool) -> Result<Value, CommandError> {
    let name = match asks {
        true => read.me()?.id,
        false => "everybody".to_owned(),
    };
    Ok(json!({"first": {"name": name, "owed_rial": 0, "note": null}}))
}

fn mine(asks: bool) -> NamedRead {
    let read = NamedRead::new("people.mine")
        .value("first")
        .of::<There>()
        .mine("p", "person:read");
    match asks {
        true => read.load(|read, asked| Box::pin(own_rows(read, asked, true))),
        false => read.load(|read, asked| Box::pin(own_rows(read, asked, false))),
    }
}

fn person(sub: &str) -> Ctx {
    let mut actor = Actor::system();
    (actor.sub, actor.kind) = (sub.to_owned(), karb_core::auth::ActorKind::Human);
    Ctx::system(actor)
}

async fn own(s: &Site, ctx: &Ctx) -> Result<Value, CommandError> {
    let reads = s.modules.screen_reads();
    reads
        .load_screen_as(ctx, &s.pool, "people.mine", json!({}))
        .await
}

#[tokio::test]
async fn a_load_that_forgets_to_say_whose_gives_nothing() {
    let s = site(vec![Box::new(People(|| mine(false)))]).await.unwrap();
    let e = own(&s, &person("one")).await.unwrap_err();
    assert!(says(e).contains("did not say read.me()"));
}

#[tokio::test]
async fn no_module_asks_a_persons_own_read() {
    let asker =
        "id = 'desk'\nversion = '0.1.0'\nlabel = 'd'\nkernel = '>=0.0.1'\nasks = ['people.mine']";
    let all: Vec<Box<dyn Module>> = vec![Box::new(People(|| mine(true))), Box::new(Desk(asker))];
    let e = site(all).await.err().unwrap();
    assert!(format!("{e:#}").contains("asked by no module"), "{e:#}");
}

#[tokio::test]
async fn only_a_signed_in_person_reads_their_own() {
    let s = site(vec![Box::new(People(|| mine(true)))]).await.unwrap();
    let one = person("one");
    let got = own(&s, &one).await.unwrap();
    assert_eq!(got["first"]["name"], "one");
    let got = own(&s, &person("two")).await.unwrap();
    assert_eq!(got["first"]["name"], "two");
    let others = [
        Actor::agent_for(&one.actor),
        karb_core::end_user::actor("one", Vec::new()),
        Actor::visitor(Vec::new()),
        Actor::job(&[]),
    ];
    for actor in others {
        let e = own(&s, &Ctx::system(actor.clone())).await;
        assert!(
            matches!(e, Err(CommandError::Forbidden { .. })),
            "{actor:?}"
        );
    }
    // Nobody named at all, and a read that is nobody's own.
    let reads = s.modules.screen_reads();
    let e = reads.load_screen(&s.pool, "people.mine", json!({})).await;
    assert!(matches!(e, Err(CommandError::Forbidden { .. })));
    assert!(s.read().await.me().is_err());
}

/// Asked at the read itself, with no door before it.
#[tokio::test]
async fn an_agent_with_every_right_does_not_read_the_members() {
    let s = site(Vec::new()).await.unwrap();
    let reads = s.modules.screen_reads();
    let members = "kernel.members";
    let owner = Ctx::system(s.owner.clone());
    let got = reads.load_screen_as(&owner, &s.pool, members, json!({}));
    assert!(got.await.is_ok());
    let agent = Ctx::system(Actor::agent_for(&s.owner));
    let by_agent = reads.load_screen_as(&agent, &s.pool, members, json!({}));
    let by_nobody = reads.load_screen(&s.pool, members, json!({}));
    for e in [by_agent.await, by_nobody.await] {
        assert!(matches!(e, Err(CommandError::Forbidden { .. })), "{e:?}");
    }
}
