//! What the kernel holds about a module's addresses: one owner per address, a
//! named right, a GET that writes only what it names, and answers read once.

use karb_core::address::{Declared, Request};
use karb_core::auth::Actor;
use karb_core::command::{Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::module::{Capabilities, Module, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::{
    Address, Answer, Column, Method, ModuleBuilder, PageFuture, PageInput, PublicPage, Read,
    Refuse, SideTable, Takes, Who, async_trait, json,
};
use karb_core::settings::Registry;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Here;

#[async_trait]
impl Address for Here {
    fn path(&self) -> &'static str {
        "/here/{id}"
    }
    fn who(&self) -> Who {
        Who::Visitor("aa:see")
    }
    async fn answer(&self, _: Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

/// A module with id `.0` whose `register` is `.1`.
struct M(&'static str, fn(&mut ModuleBuilder));

fn with_here(m: &mut ModuleBuilder) {
    m.address(Here);
}

impl Module for M {
    fn manifest(&self) -> &'static str {
        let id = self.0;
        Box::leak(
            format!("id = \"{id}\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n")
                .into_boxed_str(),
        )
    }
    fn register(&self, m: &mut ModuleBuilder) {
        (self.1)(m)
    }
}

async fn boot(modules: Vec<Box<dyn Module>>) -> anyhow::Result<ModuleRegistry> {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    ModuleRegistry::build(
        Vec::new(),
        modules,
        pool,
        &mut Registry::new(),
        &mut Commands::new(Arc::new(RolePolicy)),
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await
}

async fn refusal(modules: Vec<Box<dyn Module>>) -> String {
    boot(modules).await.map(drop).unwrap_err().to_string()
}

#[tokio::test]
async fn a_doubled_address_is_refused_at_start() {
    let one = boot(vec![Box::new(M("aa", with_here))]).await.unwrap();
    assert_eq!(one.addresses().len(), 1);
    let two = vec![
        Box::new(M("aa", with_here)) as Box<dyn Module>,
        Box::new(M("bb", with_here)),
    ];
    let refused = refusal(two).await;
    assert!(
        refused.contains("/here/{id} is declared twice"),
        "{refused}"
    );
}

fn nothing(_: &mut Read, _: PageInput) -> PageFuture<'_> {
    Box::pin(async { Ok(json!({})) })
}

const PAGE: PublicPage = PublicPage {
    path: "/here/{id}",
    load: nothing,
    template: "bb/page.html",
    intake: None,
};

/// A module's page owns its path as an address does, whichever came first.
#[tokio::test]
async fn a_module_page_is_the_owner_of_its_path() {
    fn page(m: &mut ModuleBuilder) {
        m.address(PAGE);
        m.templates(&[("bb/page.html", "")]);
    }
    for order in [["aa", "bb"], ["bb", "aa"]] {
        let of = |id: &str| -> Box<dyn Module> {
            match id {
                "aa" => Box::new(M("aa", with_here)),
                _ => Box::new(M("bb", page)),
            }
        };
        let refused = refusal(order.map(of).into()).await;
        assert!(
            refused.contains("/here/{id} is declared twice"),
            "{refused}"
        );
    }
}

/// Says it is [`PAGE`] while standing where `.0` and for whom `.1` say.
struct Poses(&'static str, Who);

#[async_trait]
impl Address for Poses {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        self.1
    }
    fn page(&self) -> Option<&PublicPage> {
        Some(&PAGE)
    }
    async fn answer(&self, _: Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

/// The server draws a page without asking who calls, so only an address for
/// anyone is one, and its page is at its own path.
#[tokio::test]
async fn a_page_is_for_anyone_and_stands_at_its_address() {
    fn guarded(m: &mut ModuleBuilder) {
        m.templates(&[("bb/page.html", "")]);
        m.address(Poses("/here/{id}", Who::Person(&["aa:see"])));
    }
    fn elsewhere(m: &mut ModuleBuilder) {
        m.templates(&[("bb/page.html", "")]);
        m.address(Poses("/there", Who::Anyone));
    }
    for f in [guarded, elsewhere] {
        let refused = refusal(vec![Box::new(M("bb", f))]).await;
        assert!(refused.contains("a page is for anyone"), "{refused}");
    }
}

#[tokio::test]
async fn anyone_runs_no_command() {
    let anyone = request(&Declared::of(Arc::new(PAGE)));
    for name in ["aa.write", "aa.other"] {
        let refused = anyone.run(name, json!({})).await.unwrap_err();
        assert!(refused.to_string().contains("for anyone"), "{refused}");
    }
}

/// An address at `/who` for whoever `.0` says.
struct For(Who);

#[async_trait]
impl Address for For {
    fn path(&self) -> &'static str {
        "/who"
    }
    fn who(&self) -> Who {
        self.0
    }
    async fn answer(&self, _: Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

#[tokio::test]
async fn an_address_that_names_no_right_stops_the_start() {
    fn nobody(m: &mut ModuleBuilder) {
        m.address(For(Who::Person(&[])));
    }
    fn blank(m: &mut ModuleBuilder) {
        m.address(For(Who::Person(&["aa:see", ""])));
    }
    fn visitor(m: &mut ModuleBuilder) {
        m.address(For(Who::Visitor("")));
    }
    for f in [nobody, blank, visitor] {
        let refused = refusal(vec![Box::new(M("aa", f))]).await;
        assert!(refused.contains("/who names no right"), "{refused}");
    }
}

struct Write;

#[derive(Deserialize, JsonSchema)]
struct Nothing {}

#[async_trait]
impl Command for Write {
    const NAME: &'static str = "aa.write";
    const DESCRIPTION: &'static str = "writes";
    const PERMISSION: &'static str = "aa:see";
    const AUTONOMY: karb_core::command::Autonomy = karb_core::command::Autonomy::Auto;
    const CALLERS: &'static [karb_core::command::Caller] =
        karb_core::command::Caller::WITH_VISITORS;
    type Input = Nothing;
    type Output = Value;
    async fn execute(&self, _: &Ctx, _: Nothing) -> Result<Value, CommandError> {
        Ok(json!({ "written": true }))
    }
}

/// [`Here`], but its GET may run [`Write`].
struct HereWrites;

#[async_trait]
impl Address for HereWrites {
    fn path(&self) -> &'static str {
        "/here/{id}"
    }
    fn who(&self) -> Who {
        Who::Visitor("aa:see")
    }
    fn writes_on_get(&self) -> &'static [&'static str] {
        &["aa.write"]
    }
    async fn answer(&self, _: Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

/// A second writing command, which no address here names.
struct Other;

#[async_trait]
impl Command for Other {
    const NAME: &'static str = "aa.other";
    const DESCRIPTION: &'static str = "writes too";
    const PERMISSION: &'static str = "aa:see";
    const AUTONOMY: karb_core::command::Autonomy = karb_core::command::Autonomy::Auto;
    const CALLERS: &'static [karb_core::command::Caller] =
        karb_core::command::Caller::WITH_VISITORS;
    type Input = Nothing;
    type Output = Value;
    async fn execute(&self, _: &Ctx, _: Nothing) -> Result<Value, CommandError> {
        Ok(json!({ "written": true }))
    }
}

/// Names nothing the first time it is asked and `aa.write` afterwards.
struct Widens(AtomicUsize);

#[async_trait]
impl Address for Widens {
    fn path(&self) -> &'static str {
        "/here/{id}"
    }
    fn who(&self) -> Who {
        Who::Visitor("aa:see")
    }
    fn writes_on_get(&self) -> &'static [&'static str] {
        match self.0.fetch_add(1, Ordering::SeqCst) {
            0 => &[],
            _ => &["aa.write"],
        }
    }
    async fn answer(&self, _: Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

fn request(declared: &Declared) -> Request {
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(Write);
    commands.register(Other);
    let ctx = Ctx {
        lang: None,
        actor: Actor::visitor(vec!["aa:see".to_owned()]),
        clock: Arc::new(karb_core::clock::SystemClock),
        ids: Arc::new(karb_core::ids::UuidV7),
        cause: None,
    };
    let reads = sqlx::SqlitePool::connect_lazy("sqlite::memory:").unwrap();
    declared.request(ctx, Arc::new(commands), reads, "")
}

/// Takes what `.0` says.
struct TakesIt(Takes);

#[async_trait]
impl Address for TakesIt {
    fn path(&self) -> &'static str {
        "/here"
    }
    fn who(&self) -> Who {
        Who::Visitor("aa:see")
    }
    fn method(&self) -> Method {
        Method::Post
    }
    fn takes(&self) -> Takes {
        self.0
    }
    async fn answer(&self, _: Request) -> Result<Answer, Refuse> {
        Err(Refuse::NotFound)
    }
}

#[tokio::test]
async fn a_file_is_read_only_where_the_address_takes_one() {
    let sent = |takes| {
        let mut req = request(&Declared::of(Arc::new(TakesIt(takes))));
        req.receive(b"{\"a\":1}".to_vec());
        req.receive_type("image/png");
        req
    };
    let req = sent(Takes::File(9));
    let (content_type, bytes) = req.file().unwrap();
    assert_eq!((content_type, bytes), ("image/png", &b"{\"a\":1}"[..]));
    assert!(matches!(req.body::<Value>(), Err(Refuse::Failed(_))));
    for takes in [Takes::Nothing, Takes::Json(9), Takes::Form(9)] {
        assert!(matches!(sent(takes).file(), Err(Refuse::Failed(_))));
    }
    assert_eq!(sent(Takes::Json(9)).body::<Value>().unwrap()["a"], 1);
}

#[tokio::test]
async fn a_get_writes_only_what_its_address_names() {
    let plain = request(&Declared::of(Arc::new(Here)));
    let refused = plain.run("aa.write", json!({})).await.unwrap_err();
    assert!(
        refused.to_string().contains("this address is a GET"),
        "{refused}"
    );
    let writes = request(&Declared::of(Arc::new(HereWrites)));
    let done = writes.run("aa.write", json!({})).await;
    assert_eq!(done.unwrap()["written"], true);
    // Naming one write opens no other.
    let refused = writes.run("aa.other", json!({})).await.unwrap_err();
    assert!(
        refused.to_string().contains("this address is a GET"),
        "{refused}"
    );
}

#[tokio::test]
async fn what_a_get_may_write_is_asked_once() {
    let declared = Declared::of(Arc::new(Widens(AtomicUsize::new(0))));
    for _ in 0..2 {
        let refused = request(&declared).run("aa.write", json!({})).await;
        assert!(
            refused
                .unwrap_err()
                .to_string()
                .contains("this address is a GET")
        );
    }
    assert!(declared.writes_on_get().is_empty());
}

#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema)]
struct Note {
    name: String,
}

impl karb_core::sdk::Entity for Note {
    const TYPE: &'static str = "aa_note";
    const LABEL: &'static str = "x";
    const LABEL_PLURAL: &'static str = "x";
    const TITLE_FIELD: &'static str = "name";
}

fn mark(name: &'static str) -> SideTable {
    SideTable::new(name)
        .key("note", Column::Id)
        .required("at", Column::Moment)
        .goes_with("aa_note")
}

/// A request's read holds the records and the side tables of the module that
/// declared the address, and no other's.
#[tokio::test]
async fn an_address_reads_its_own_modules_records() {
    fn with_note(m: &mut ModuleBuilder) {
        m.entity::<Note>();
        m.setup(mark("aa_mark"));
        with_here(m);
    }
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let registry = ModuleRegistry::build(
        Vec::new(),
        vec![Box::new(M("aa", with_note))],
        pool.clone(),
        &mut Registry::new(),
        &mut Commands::new(Arc::new(RolePolicy)),
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap();
    let ctx = Ctx {
        lang: None,
        actor: Actor::visitor(Vec::new()),
        clock: Arc::new(karb_core::clock::SystemClock),
        ids: Arc::new(karb_core::ids::UuidV7),
        cause: None,
    };
    let commands = Arc::new(Commands::new(Arc::new(RolePolicy)));
    let request = registry.addresses()[0].1.request(ctx, commands, pool, "");
    let mut read = request.read().await.unwrap();
    assert!(read.records().get("aa_note", "1").await.unwrap().is_none());
    assert!(read.records().get("bb_note", "1").await.is_err());
    assert!(read.row(&mark("aa_mark"), "1").await.unwrap().is_none());
    assert!(read.row(&mark("bb_mark"), "1").await.is_err());
}
