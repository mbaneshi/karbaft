//! The engine's twins of `agent_answer.rs`: the assistant
//! answers with a view on a run of the engine, and every test with a name
//! from that file holds there too. The view registry is process-wide: the
//! test views belong to owner `aa` and are never removed, a test that needs a
//! view to disappear uses an owner of its own, and every test holds the
//! file's one lock.

use karb_core::auth::{Actor, create_user};
use karb_core::capability::{
    AiGate, AiRequest, AiResponse, AiSender, AiSettings, CapabilityError, FakeAi, Message, Role,
    ToolCall,
};
use karb_core::changeset::Changesets;
use karb_core::command::Commands;
use karb_core::ctx::Ctx;
use karb_core::db;
use karb_core::entity::EntityStore;
use karb_core::events::Bus;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::proposal::Proposals;
use karb_core::sdk::{PageFuture, Read};
use karb_core::settings::{Registry, SettingsStore, commands::UpdateSettings};
use karb_core::site::SiteModule;
use karb_core::site::change::{ChangeOp, KINDS};
use karb_core::site::node::Node;
use karb_core::site::source::{self, SourceDecl, SourceQuery};
use karb_core::view::{
    self, Offer, ReadDecl, Shape, ViewAccepts, ViewDecl, ViewFixture, ViewVariant, Writer,
};
use karb_engine::agent::answer::{
    self, MAX_OPS, MAX_VIEW_BYTES, MAX_VIEW_TRIES, NO_VIEW_REPLY, OPS, VIEW_REPLY,
};
use karb_engine::agent::{self, Brain, Choice, Choices, TurnOptions};
use karb_engine::{
    ApprovalStore, Assistant, AssistantDeps, AssistantEngine, BudgetGuard, Budgets, ChatError,
    Control, FakeAlertSink, MAX_MODEL_CALLS, TurnOutcome, schema,
};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Once};

/// The tests of this file run one at a time: they share the view registry.
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    /// The assistant, under the name the kernel's tests give their deps.
    deps: Assistant,
    fake: Arc<FakeAi>,
    /// The signed-in person: the engine makes the agent actor itself.
    agent: Actor,
    human: Ctx,
    owner_sub: String,
    commands: Arc<Commands>,
}

/// A password made at run time from the process id and the clock.
fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("p{}-{nanos:x}", std::process::id())
}

/// How often the public source `aa.items` was read. Nothing a turn does may
/// read it.
static ITEMS_READ: AtomicUsize = AtomicUsize::new(0);

fn counted<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
    ITEMS_READ.fetch_add(1, Ordering::SeqCst);
    Box::pin(async { Ok(json!([])) })
}

fn variant(id: &str) -> ViewVariant {
    ViewVariant {
        id: id.into(),
        label: id.into(),
        hint: String::new(),
        description: String::new(),
    }
}

fn fits(prop: &str, field: &str) -> Offer {
    Offer {
        facts: [(prop.to_owned(), vec![field.to_owned()])].into(),
        read: None,
        ..Offer::default()
    }
}

/// A leaf view with a label and, when `fact` names one, a fact prop.
fn leaf(type_: &str, fact: Option<(&str, &str)>, reads: Option<&str>) -> ViewDecl {
    let mut properties = json!({"label": {"type": "string", "x-label": "عنوان"}});
    if let Some((name, kind)) = fact {
        properties[name] = json!({"type": kind, "x-fact": true});
    }
    ViewDecl {
        type_: type_.into(),
        label: "نمای آزمایشی".into(),
        hint: String::new(),
        description: "یک نمای آزمایشی با عنوانش".into(),
        group: "data".into(),
        schema: json!({
            "type": "object",
            "required": ["label"],
            "additionalProperties": false,
            "properties": properties
        }),
        variants: vec![variant("plain"), variant("wide")],
        accepts: ViewAccepts::Nothing,
        answers: Vec::new(),
        reads: reads.map(str::to_owned),
        fixtures: vec![ViewFixture {
            id: "one".into(),
            label: "یک".into(),
            node: serde_json::from_value(
                json!({"id": "f", "type": type_, "props": {"label": "نمونه"}}),
            )
            .unwrap(),
        }],
    }
}

fn pile() -> ViewDecl {
    ViewDecl {
        type_: "aa-pile".into(),
        label: "پشته".into(),
        hint: String::new(),
        description: "نماها زیر هم".into(),
        group: "layout".into(),
        schema: json!({
            "type": "object",
            "additionalProperties": false,
            "properties": {"gap": {"type": "string", "enum": ["s", "m", "l"]}}
        }),
        variants: vec![variant("stack")],
        accepts: ViewAccepts::Views,
        answers: Vec::new(),
        reads: None,
        fixtures: vec![ViewFixture {
            id: "empty".into(),
            label: "خالی".into(),
            node: serde_json::from_value(json!({"id": "p", "type": "aa-pile", "props": {}}))
                .unwrap(),
        }],
    }
}

/// The test views of owner `aa`, once for the test binary: two reads, a
/// public source that counts its reads, four offered views and one that is
/// registered and not offered (`aa-form`).
fn views() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        source::register(
            "aa",
            SourceDecl {
                name: "aa.items",
                record: "page",
                label: "موردها",
                key: "items",
                fields: &["title", "slug"],
                filters: &[],
                max_limit: 6,
                read: counted,
            },
        )
        .unwrap();
        let totals = ReadDecl {
            name: "aa.totals",
            label: "شمار",
            shape: Shape::Scalar,
            filters: &["days"],
            fields: &["count", "count_previous", "trend"],
            route: "GET /v1/aa/totals",
            permission: "signed in",
        };
        let rows = ReadDecl {
            name: "aa.rows",
            label: "ردیف‌ها",
            shape: Shape::Records,
            filters: &["table", "q"],
            fields: &[],
            route: "GET /v1/aa/rows",
            permission: "signed in",
        };
        view::register_read("aa", totals).unwrap();
        view::register_read("aa", rows).unwrap();
        let card = leaf("aa-card", Some(("value", "number")), Some("aa.totals"));
        let panel = leaf("aa-panel", Some(("data", "object")), Some("aa.totals"));
        let table = leaf("aa-table", None, Some("aa.rows"));
        let form = leaf("aa-form", None, Some("aa.rows"));
        for v in [card, panel, table, form, pile()] {
            view::register("aa", v).unwrap();
        }
        view::offer("aa", "aa-card", fits("value", "count")).unwrap();
        view::offer("aa", "aa-panel", fits("data", "trend")).unwrap();
        view::offer("aa", "aa-table", Offer::default()).unwrap();
        view::offer("aa", "aa-pile", Offer::default()).unwrap();
    });
}

/// The construction of `agent_turn.rs: setup`: the site module, a home page,
/// a business profile and a scripted model.
async fn setup(script: Vec<Result<AiResponse, CapabilityError>>) -> T {
    karb_module_blocks::install();
    views();
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let owner = create_user(&pool, "owner", &password(), "admin")
        .await
        .unwrap();
    let bus = Bus::new();
    let mut registry = Registry::new();
    registry.register::<Brain>();
    registry.register::<AiSettings>();
    registry.register::<karb_pages::settings::layout::LayoutSettings>();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let modules = ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        vec![],
        pool.clone(),
        &mut registry,
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        bus.clone(),
    )
    .await
    .unwrap();
    let settings = Arc::new(SettingsStore::new(
        pool.clone(),
        Arc::new(registry),
        bus.clone(),
    ));
    commands.register(UpdateSettings::new((*settings).clone()));
    let page = modules.entity("page");
    let changesets = Changesets::new(EntityStore::new(pool.clone(), bus.clone()), page.clone());
    changesets.register_commands(&mut commands);
    let proposals = Proposals::new(pool.clone(), Arc::new(karb_core::clock::SystemClock));
    proposals.register_commands(&mut commands);
    let commands = Arc::new(commands);
    changesets.bind(&commands);
    proposals.bind(&commands);

    let human = Ctx::system(owner.clone());
    let home = json!({
        "slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "سلام"}}]},
        ]}
    });
    commands
        .run(&human, "page.create", json!({"data": home}))
        .await
        .unwrap();
    commands
        .run(
            &human,
            "settings.update",
            json!({"group": "brain", "version": 0,
                   "value": {"name": "دفتر نمونه", "industry": "", "services": [],
                             "area": "", "hours": "", "tone": "", "audience": "", "faqs": []}}),
        )
        .await
        .unwrap();

    let fake = FakeAi::default();
    fake.script.lock().unwrap().extend(script);
    let fake = Arc::new(fake);
    schema::setup(&pool).await.unwrap();
    let clock: Arc<dyn karb_core::clock::Clock> = Arc::new(karb_core::clock::SystemClock);
    let sink = Arc::new(FakeAlertSink::default());
    let engine = AssistantEngine {
        pool: pool.clone(),
        gate: AiGate::new(
            pool.clone(),
            settings.clone(),
            AiSender::new(vec![fake.clone()]),
        ),
        control: Control::new(pool.clone(), clock.clone()),
        approvals: ApprovalStore::new(Proposals::new(pool.clone(), clock.clone()), pool.clone()),
        budgets: BudgetGuard::new(
            pool.clone(),
            clock.clone(),
            Budgets::default(),
            sink.clone(),
        ),
        sink,
        clock,
        ids: Arc::new(karb_core::ids::UuidV7),
    };
    let reads = AssistantDeps {
        commands: commands.clone(),
        changesets,
        settings,
        entities: EntityStore::new(pool.clone(), bus),
        page,
        records: None,
    };
    let deps = Assistant::new(reads, engine, None).await.unwrap();
    T {
        _dir: dir,
        pool,
        deps,
        fake,
        agent: owner.clone(),
        human,
        owner_sub: owner.sub.clone(),
        commands,
    }
}

async fn run_turn(
    a: &Assistant,
    who: &Actor,
    conversation_id: Option<&str>,
    text: &str,
) -> Result<TurnOutcome, ChatError> {
    a.chat(who, conversation_id, text).await
}

async fn run_turn_with(
    a: &Assistant,
    who: &Actor,
    conversation_id: Option<&str>,
    text: &str,
    options: TurnOptions,
) -> Result<TurnOutcome, ChatError> {
    a.chat_with(who, conversation_id, text, options).await
}

async fn run_bot_turn(
    a: &Assistant,
    who: &Actor,
    conversation_id: Option<&str>,
    text: &str,
    turn_ref: &str,
) -> Result<TurnOutcome, ChatError> {
    a.bot_chat(who, conversation_id, text, turn_ref).await
}

fn call(name: &str, args: &str) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: String::new(),
        tool_calls: vec![ToolCall {
            id: "c0".into(),
            name: name.into(),
            arguments: args.into(),
        }],
        usage: None,
    })
}

fn text(s: &str) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: s.into(),
        tool_calls: vec![],
        usage: None,
    })
}

/// A `view__show` call with these operations.
fn show(ops: Value) -> Result<AiResponse, CapabilityError> {
    call("view__show", &json!({ "ops": ops }).to_string())
}

/// What a caller that can draw views hands the turn: one table to choose.
fn choices() -> Choices {
    let note = Choice {
        value: "note".into(),
        label: "یادداشت‌ها".into(),
    };
    [("aa.rows.table".to_owned(), vec![note])].into()
}

fn drawing() -> TurnOptions {
    TurnOptions {
        views: Some(choices()),
        ..TurnOptions::default()
    }
}

/// A turn that can draw views, with the script already queued.
async fn ask(t: &T, script: Vec<Result<AiResponse, CapabilityError>>) -> TurnOutcome {
    t.fake.script.lock().unwrap().extend(script);
    run_turn_with(&t.deps, &t.agent, None, "چه خبر؟", drawing())
        .await
        .unwrap()
}

fn add(parent: &str, after: Option<&str>, node: Value) -> Value {
    json!({"op": "add", "parent": parent, "after": after, "node": node})
}

fn card(id: &str, label: &str) -> Value {
    json!({"id": id, "type": "aa-card", "props": {"label": label, "value": "{{item.count}}"},
           "bind": {"from": "aa.totals", "where": {"days": 7}}})
}

fn table(id: &str, table: &str) -> Value {
    json!({"id": id, "type": "aa-table", "props": {"label": "ردیف‌ها"},
           "bind": {"from": "aa.rows", "where": {"table": table}}})
}

/// A pile holding two bound cards and a bound table.
fn glance() -> Value {
    json!([
        add(
            "",
            None,
            json!({"id": "all", "type": "aa-pile", "props": {"gap": "m"}})
        ),
        add("all", None, card("now", "اکنون")),
        add("all", Some("now"), card("before", "پیش‌تر")),
        add("all", Some("before"), table("rows", "note")),
    ])
}

fn root() -> Node {
    serde_json::from_value(json!({"id": "", "type": "view", "props": {}})).unwrap()
}

/// The tree the kernel makes of `ops` on an empty view, as it serializes it.
fn tree_of(ops: &Value) -> Value {
    let ops: Vec<ChangeOp> = serde_json::from_value(ops.clone()).unwrap();
    serde_json::to_value(view::apply(&root(), &ops, Writer::Assistant).unwrap()).unwrap()
}

async fn history(t: &T, conversation_id: &str) -> Vec<Message> {
    agent::conversation(&t.pool, &t.owner_sub, conversation_id)
        .await
        .unwrap()
        .expect("the owner's conversation")
}

/// The tool results of a conversation, each read as JSON.
async fn tool_results(t: &T, conversation_id: &str) -> Vec<Value> {
    history(t, conversation_id)
        .await
        .into_iter()
        .filter(|m| m.role == Role::Tool)
        .map(|m| serde_json::from_str(&m.content).unwrap_or(Value::String(m.content)))
        .collect()
}

fn seen(t: &T) -> Vec<AiRequest> {
    t.fake.seen.lock().unwrap().clone()
}

fn tool_names(r: &AiRequest) -> Vec<&str> {
    r.tools.iter().map(|t| t.name.as_str()).collect()
}

async fn count(t: &T, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(&t.pool).await.unwrap()
}

/// The one error of a refusal, as `(pointer, code)`.
fn only_error(refusal: &Value) -> (String, String) {
    let errors = refusal["errors"].as_object().expect("a refusal");
    assert_eq!(errors.len(), 1, "{refusal}");
    let (pointer, e) = errors.iter().next().unwrap();
    assert!(
        e["message"].as_str().is_some_and(|m| !m.is_empty()),
        "{refusal}"
    );
    (pointer.clone(), e["code"].as_str().unwrap().to_owned())
}

/// One refused `view__show` in a turn of its own: its error.
async fn refused(ops: Value) -> (String, String) {
    let t = setup(vec![]).await;
    let out = ask(&t, vec![show(ops), text("نشد.")]).await;
    assert_eq!(out.view, None);
    let results = tool_results(&t, &out.conversation_id).await;
    assert_eq!(results[0]["error"], "the view was not shown", "{results:?}");
    only_error(&results[0])
}

fn here(pointer: &str, code: &str) -> (String, String) {
    (pointer.to_owned(), code.to_owned())
}

#[tokio::test]
async fn a_turn_that_cannot_draw_views_is_not_offered_the_tools() {
    let _one = ONE.lock().await;
    let t = setup(vec![show(glance()), text("باشه.")]).await;
    let out = run_turn(&t.deps, &t.agent, None, "چه خبر؟").await.unwrap();
    assert_eq!(out.view, None);
    assert_eq!(out.reply, "باشه.");
    for r in seen(&t) {
        let names = tool_names(&r);
        assert!(!names.contains(&answer::SHOW), "{names:?}");
        assert!(!names.contains(&answer::CATALOGUE), "{names:?}");
        let system = &r.messages[0].content;
        assert!(!system.contains("view__show"), "{system}");
        assert!(!system.contains("read__views"), "{system}");
    }
    assert_eq!(
        tool_results(&t, &out.conversation_id).await,
        [json!({"error": "unknown tool"})]
    );
    // The default options are a turn without views.
    t.fake
        .script
        .lock()
        .unwrap()
        .extend([call("read__views", "{}"), text("باشه.")]);
    let plain = run_turn_with(&t.deps, &t.agent, None, "چه خبر؟", TurnOptions::default())
        .await
        .unwrap();
    assert_eq!(plain.view, None);
    assert_eq!(
        tool_results(&t, &plain.conversation_id).await,
        [json!({"error": "unknown tool"})]
    );
}

#[tokio::test]
async fn the_catalogue_holds_descriptions_only() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let before = ITEMS_READ.load(Ordering::SeqCst);
    let out = ask(&t, vec![call("read__views", ""), text("دیدم.")]).await;
    let requests = seen(&t);
    let names = tool_names(&requests[0]);
    assert!(names.contains(&"view__show") && names.contains(&"read__views"));
    let system = &requests[0].messages[0].content;
    assert!(
        system.contains("view__show") && system.contains("read__views"),
        "{system}"
    );
    let results = tool_results(&t, &out.conversation_id).await;
    let c = &results[0];

    // Exactly the offered views of this file's owner, and no other of it.
    let ours: Vec<&Value> = c["views"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["type"].as_str().unwrap().starts_with("aa-"))
        .collect();
    let types: Vec<&str> = ours.iter().map(|v| v["type"].as_str().unwrap()).collect();
    assert_eq!(types, ["aa-card", "aa-panel", "aa-pile", "aa-table"]);
    let card = ours[0];
    assert_eq!(card["label"], "نمای آزمایشی");
    assert_eq!(card["description"], "یک نمای آزمایشی با عنوانش");
    assert_eq!(card["props"]["properties"]["value"]["x-fact"], true);
    assert_eq!(card["variants"], json!(["plain", "wide"]));
    assert_eq!(card["holds_views"], false);
    assert_eq!(card["reads"], "aa.totals");
    assert_eq!(card["facts"], json!({"value": ["count"]}));
    assert_eq!(ours[1]["facts"], json!({"data": ["trend"]}));
    assert_eq!(ours[2]["holds_views"], true);
    assert_eq!(ours[2]["reads"], Value::Null);
    assert_eq!(ours[3]["facts"], json!({}));

    // The reads those views name, with their filters and the turn's choices.
    let read = |name: &str| {
        let all = c["reads"].as_array().unwrap();
        all.iter().find(|r| r["name"] == name).cloned().unwrap()
    };
    assert_eq!(
        read("aa.totals"),
        json!({"name": "aa.totals", "label": "شمار", "shape": "scalar",
               "filters": ["days"], "choices": {}})
    );
    assert_eq!(
        read("aa.rows"),
        json!({"name": "aa.rows", "label": "ردیف‌ها", "shape": "records",
               "filters": ["table", "q"],
               "choices": {"table": [{"value": "note", "label": "یادداشت‌ها"}]}})
    );

    // A public source a layout view may repeat, with its fields.
    let sources = c["sources"].as_array().unwrap();
    let items = sources.iter().find(|s| s["name"] == "aa.items").unwrap();
    assert_eq!(
        *items,
        json!({"name": "aa.items", "label": "موردها", "fields": ["title", "slug"],
               "filters": [], "max_limit": 6})
    );

    let l = view::limits(Writer::Assistant);
    assert_eq!(
        c["limits"],
        json!({"depth": l.depth, "nodes": l.nodes, "children": l.children, "ops": MAX_OPS})
    );
    assert_eq!(c["ops"], json!(OPS));

    // Descriptions only: no fixture anywhere, and nothing was read.
    let whole = c.to_string();
    assert!(!whole.contains("fixtures"), "{whole}");
    let described = c["views"].to_string();
    assert!(!described.contains("نمونه"), "{described}");
    assert_eq!(ITEMS_READ.load(Ordering::SeqCst), before);
    assert_eq!(out.view, None);
}

#[tokio::test]
async fn the_view_tool_offers_six_of_the_twelve_operations() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    ask(&t, vec![text("سلام!")]).await;
    let requests = seen(&t);
    let tool = requests[0]
        .tools
        .iter()
        .find(|t| t.name == "view__show")
        .expect("view__show is offered");
    let offered = &tool.parameters["properties"]["ops"]["items"]["properties"]["op"]["enum"];
    assert_eq!(*offered, json!(OPS));
    assert_eq!(OPS, view::ASSISTANT_OPS);
    assert_eq!(tool.parameters["required"], json!(["ops"]));

    // The six offered and the six refused are the twelve kinds: a new kind
    // forces a decision here.
    let refused_kinds = ["on", "style", "unwrap", "wrap", "pin", "detach"];
    let mut all: Vec<&str> = OPS.iter().chain(&refused_kinds).copied().collect();
    let mut kinds = KINDS.to_vec();
    all.sort_unstable();
    kinds.sort_unstable();
    assert_eq!(all, kinds);

    for kind in refused_kinds {
        // Whole or not, the operation is refused by its kind before anything
        // is applied.
        let op = match kind {
            "on" => json!({"op": "on", "id": "now", "on": {"press": {"command": "page.delete"}}}),
            "style" => json!({"op": "style", "id": "all", "style": {"gap": "m"}}),
            "unwrap" => json!({"op": "unwrap", "id": "all"}),
            "wrap" => json!({"op": "wrap", "ids": ["now"],
                             "node": {"id": "w", "type": "aa-pile", "props": {}}}),
            "pin" => json!({"op": "pin", "id": "now", "version": 2}),
            _ => json!({"op": "detach", "id": "now"}),
        };
        let mut ops = glance();
        ops.as_array_mut().unwrap().push(op);
        let code = if kind == "on" { "view.on" } else { "view.op" };
        assert_eq!(refused(ops).await, here("/ops/4/op", code), "{kind}");
    }
}

#[tokio::test]
async fn the_assistant_can_answer_with_a_view() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let out = ask(&t, vec![show(glance()), text("نمای کوتاهی گذاشتم.")]).await;
    let expected = tree_of(&glance());
    assert_eq!(out.view, Some(expected.clone()));
    assert_eq!(expected["children"][0]["id"], "all");
    assert_eq!(
        expected["children"][0]["children"][2]["bind"],
        json!({"from": "aa.rows", "where": {"table": "note"}})
    );
    assert_eq!(out.reply, "نمای کوتاهی گذاشتم.");
    assert_eq!(out.changeset_id, None);
    assert!(out.proposal_ids.is_empty());
    assert_eq!(
        tool_results(&t, &out.conversation_id).await,
        [json!({
            "shown": true,
            "nodes": 4,
            "outline": [
                {"id": "", "type": "view", "children": ["all"]},
                {"id": "all", "type": "aa-pile", "children": ["now", "before", "rows"]},
                {"id": "now", "type": "aa-card"},
                {"id": "before", "type": "aa-card"},
                {"id": "rows", "type": "aa-table"}
            ]
        })]
    );
    assert_eq!(seen(&t).len(), 2);
}

#[tokio::test]
async fn a_refused_view_returns_field_errors_and_the_model_repairs_it() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let literal = json!([add(
        "",
        None,
        json!({"id": "now", "type": "aa-card", "props": {"label": "اکنون", "value": 12},
               "bind": {"from": "aa.totals"}})
    )]);
    let path = json!([add("", None, card("now", "اکنون"))]);
    let out = ask(
        &t,
        vec![show(literal), show(path.clone()), text("درست شد.")],
    )
    .await;
    let results = tool_results(&t, &out.conversation_id).await;
    assert_eq!(results[0]["error"], "the view was not shown");
    assert_eq!(results[0]["tries_left"], 2);
    let e = &results[0]["errors"]["/view/children/0/props/value"];
    assert_eq!(e["code"], "view.fact");
    let sentence = e["message"].as_str().unwrap();
    assert!(sentence.contains("{{item.<field>}}"), "{sentence}");
    assert_eq!(only_error(&results[0]).1, "view.fact");
    // The refusal went back to the model in the same turn, and it repaired it.
    assert_eq!(results[1]["shown"], true);
    assert_eq!(out.view, Some(tree_of(&path)));
    assert_eq!(out.reply, "درست شد.");
    let requests = seen(&t);
    assert_eq!(requests.len(), 3);
    let fed_back = requests[1].messages.last().unwrap();
    assert_eq!(fed_back.role, Role::Tool);
    assert!(
        fed_back.content.contains("view.fact"),
        "{}",
        fed_back.content
    );
}

#[tokio::test]
async fn a_view_that_never_passes_leaves_the_text_reply_alone() {
    let _one = ONE.lock().await;
    let bad = || {
        show(json!([add(
            "",
            None,
            json!({"id": "x", "type": "aa-form",
                                                 "props": {"label": "فرم"}})
        )]))
    };
    // Three refusals, then a call that would pass: it is not checked.
    let t = setup(vec![]).await;
    let out = ask(
        &t,
        vec![
            bad(),
            bad(),
            bad(),
            show(glance()),
            text("نتوانستم نما بسازم؛ متن را بخوانید."),
        ],
    )
    .await;
    assert_eq!(out.view, None);
    assert_eq!(out.reply, "نتوانستم نما بسازم؛ متن را بخوانید.");
    let results = tool_results(&t, &out.conversation_id).await;
    let left: Vec<&Value> = results.iter().map(|r| &r["tries_left"]).collect();
    assert_eq!(left, [&json!(2), &json!(1), &json!(0), &json!(0)]);
    assert_eq!(MAX_VIEW_TRIES, 3);
    assert_eq!(
        only_error(&results[2]),
        here("/view/children/0/type", "view.not_offered")
    );
    assert_eq!(only_error(&results[3]), here("", "view.tries"));
    assert!(results[3].get("shown").is_none());
    assert_eq!(seen(&t).len(), 5);
    assert_eq!(
        history(&t, &out.conversation_id)
            .await
            .last()
            .unwrap()
            .content,
        out.reply
    );

    // Every call of the turn refused: the fixed sentence about the view.
    let t = setup(vec![]).await;
    let out = ask(&t, (0..8).map(|_| bad()).collect()).await;
    assert_eq!(out.view, None);
    assert_eq!(out.reply, NO_VIEW_REPLY);
    assert_eq!(seen(&t).len(), MAX_MODEL_CALLS as usize);
    let stored = history(&t, &out.conversation_id).await;
    assert_eq!(stored.last().unwrap().content, NO_VIEW_REPLY);
    assert_eq!(stored.last().unwrap().role, Role::Assistant);
}

#[tokio::test]
async fn a_filter_takes_only_a_value_the_caller_offered() {
    let _one = ONE.lock().await;
    let one = |node: Value| json!([add("", None, node)]);
    assert_eq!(
        refused(one(table("rows", "other"))).await,
        here("/view/children/0/bind/where/table", "bind.choice")
    );
    // A filter the caller gave values for is set, to one of them.
    let unset = json!({"id": "rows", "type": "aa-table", "props": {"label": "ردیف‌ها"},
                       "bind": {"from": "aa.rows"}});
    assert_eq!(
        refused(one(unset)).await,
        here("/view/children/0/bind/where/table", "bind.choice")
    );
    // The offered value passes, and a filter with no values given takes any
    // plain value.
    let t = setup(vec![]).await;
    let mut searched = table("rows", "note");
    searched["bind"]["where"]["q"] = json!("هر چه");
    let ops = one(searched);
    let out = ask(&t, vec![show(ops.clone()), text("این هم فهرست.")]).await;
    assert_eq!(out.view, Some(tree_of(&ops)));
    // A caller that offers no value for a filter: every value is refused.
    let t = setup(vec![]).await;
    t.fake
        .script
        .lock()
        .unwrap()
        .extend([show(one(table("rows", "note"))), text("نشد.")]);
    let none: Choices = [("aa.rows.table".to_owned(), vec![])].into();
    let options = TurnOptions {
        views: Some(none),
        ..TurnOptions::default()
    };
    let out = run_turn_with(&t.deps, &t.agent, None, "فهرست", options)
        .await
        .unwrap();
    assert_eq!(out.view, None);
    let results = tool_results(&t, &out.conversation_id).await;
    assert_eq!(only_error(&results[0]).1, "bind.choice");
}

#[tokio::test]
async fn a_view_never_carries_values_to_the_model() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let planted = format!("راز{}", std::process::id());
    let page = json!({"slug": "planted", "title": planted, "published": true,
                      "doc": {"sections": []}});
    t.commands
        .run(&t.human, "page.create", json!({"data": page}))
        .await
        .unwrap();
    let before = ITEMS_READ.load(Ordering::SeqCst);
    let each = json!({"id": "each", "type": "aa-table", "props": {"label": "{{item.title}}"}});
    let ops = json!([
        add(
            "",
            None,
            json!({"id": "list", "type": "aa-pile", "props": {},
                   "bind": {"from": "aa.items", "limit": 3}})
        ),
        add("list", None, each),
        add("", Some("list"), card("now", "اکنون")),
    ]);
    let wrong = json!([add(
        "",
        None,
        json!({"id": "now", "type": "aa-card", "props": {"label": "x", "value": 7},
               "bind": {"from": "aa.totals"}})
    )]);
    let out = ask(
        &t,
        vec![
            call("read__views", "{}"),
            show(wrong),
            show(ops.clone()),
            text("فهرست را گذاشتم."),
        ],
    )
    .await;
    assert_eq!(out.view, Some(tree_of(&ops)));
    // Nothing read the source: neither the tools nor the turn.
    assert_eq!(ITEMS_READ.load(Ordering::SeqCst), before);
    // No request the model saw holds the planted word.
    let requests = seen(&t);
    assert_eq!(requests.len(), 4);
    let sent = serde_json::to_string(&requests).unwrap();
    assert!(!sent.contains(&planted));
    // What `view__show` answers is a refusal or the fixed shown shape.
    let results = tool_results(&t, &out.conversation_id).await;
    let keys = |v: &Value| -> Vec<String> { v.as_object().unwrap().keys().cloned().collect() };
    assert_eq!(keys(&results[1]), ["error", "errors", "tries_left"]);
    assert_eq!(keys(&results[2]), ["nodes", "outline", "shown"]);
    for n in results[2]["outline"].as_array().unwrap() {
        let mut k = keys(n);
        k.retain(|k| k != "children");
        assert_eq!(k, ["id", "type"], "{n}");
    }
    // The stored call holds paths, and the stored view holds no value.
    let stored = history(&t, &out.conversation_id).await;
    let shown = stored
        .iter()
        .flat_map(|m| &m.tool_calls)
        .rfind(|c| c.name == "view__show")
        .unwrap();
    assert!(shown.arguments.contains("{{item.title}}"));
    let everything = serde_json::to_string(&stored).unwrap() + &out.view.unwrap().to_string();
    assert!(!everything.contains(&planted));
}

#[tokio::test]
async fn a_view_cannot_run_a_command() {
    let _one = ONE.lock().await;
    let with_on = json!({"id": "now", "type": "aa-card", "props": {"label": "اکنون"},
                         "on": {"press": {"command": "page.delete", "input": {}}}});
    assert_eq!(
        refused(json!([add("", None, with_on)])).await,
        here("/ops/0/node/on", "view.on")
    );
    let on_op = json!({"op": "on", "id": "now", "on": {"press": {"command": "page.delete"}}});
    assert_eq!(
        refused(json!([add("", None, card("now", "اکنون")), on_op])).await,
        here("/ops/1/op", "view.on")
    );
    let form = json!({"id": "form", "type": "aa-form", "props": {"label": "فرم"},
                      "bind": {"from": "aa.rows", "where": {"table": "note"}}});
    assert_eq!(
        refused(json!([add("", None, form)])).await,
        here("/view/children/0/type", "view.not_offered")
    );

    // A turn that shows a view writes what a turn without one writes (its
    // messages, the metering of its model calls and one `agent.turn`
    // event), and nothing else: no changeset, no proposal, no other event.
    let events = |t: &T| {
        let pool = t.pool.clone();
        async move {
            let rows: Vec<(String,)> = sqlx::query_as("SELECT event FROM event_log ORDER BY seq")
                .fetch_all(&pool)
                .await
                .unwrap();
            rows.into_iter().map(|(e,)| e).collect::<Vec<String>>()
        }
    };
    let plain = setup(vec![]).await;
    let before = events(&plain).await.len();
    ask(&plain, vec![call("read__brain", "{}"), text("سلام.")]).await;
    let without_a_view = events(&plain).await.split_off(before);

    let t = setup(vec![]).await;
    let before = events(&t).await.len();
    let pages = count(&t, "SELECT COUNT(*) FROM site_page").await;
    let out = ask(&t, vec![show(glance()), text("نما را گذاشتم.")]).await;
    assert!(out.view.is_some());
    assert_eq!(out.changeset_id, None);
    assert!(out.proposal_ids.is_empty());
    let with_a_view = events(&t).await.split_off(before);
    assert_eq!(with_a_view, without_a_view);
    assert_eq!(with_a_view.iter().filter(|e| *e == "agent.turn").count(), 1);
    assert_eq!(with_a_view.last().unwrap(), "agent.turn");
    let after: String = sqlx::query_scalar("SELECT after FROM event_log ORDER BY seq DESC LIMIT 1")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    // The event says that there was a view. It never holds the tree.
    let after: Value = serde_json::from_str(&after).unwrap();
    assert_eq!(
        after,
        json!({"conversation_id": out.conversation_id, "model_calls": 2, "tool_calls": 1,
               "changeset_id": null, "proposal_ids": [], "view": true})
    );
    assert_eq!(count(&t, "SELECT COUNT(*) FROM changeset").await, 0);
    assert_eq!(count(&t, "SELECT COUNT(*) FROM proposal").await, 0);
    assert_eq!(count(&t, "SELECT COUNT(*) FROM site_page").await, pages);
}

#[tokio::test]
async fn the_reply_text_is_required_with_a_view() {
    let _one = ONE.lock().await;
    // A view and a blank text: the fixed sentence, stored as the reply.
    let t = setup(vec![]).await;
    let out = ask(&t, vec![show(glance()), text("  \n")]).await;
    assert!(out.view.is_some());
    assert_eq!(out.reply, VIEW_REPLY);
    let stored = history(&t, &out.conversation_id).await;
    assert_eq!(stored.last().unwrap().content, VIEW_REPLY);
    assert_eq!(stored.last().unwrap().role, Role::Assistant);
    // A view and a text: the text.
    let t = setup(vec![]).await;
    let out = ask(&t, vec![show(glance()), text("این نمای کوتاه است.")]).await;
    assert_eq!(out.reply, "این نمای کوتاه است.");
    // No view and a blank text: as before, nothing is put in its place.
    let t = setup(vec![]).await;
    let out = ask(&t, vec![text("")]).await;
    assert_eq!((out.reply.as_str(), out.view), ("", None));
    // A view that passed stays when the turn then runs out of calls.
    let t = setup(vec![]).await;
    let mut script = vec![show(glance())];
    script.extend((0..8).map(|_| call("read__views", "{}")));
    let out = ask(&t, script).await;
    assert_eq!(out.view, Some(tree_of(&glance())));
    assert_eq!(out.reply, VIEW_REPLY);
    assert_eq!(seen(&t).len(), MAX_MODEL_CALLS as usize);
}

#[tokio::test]
async fn a_second_call_in_one_turn_replaces_the_first() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let second = json!([add("", None, card("only", "تنها"))]);
    let out = ask(
        &t,
        vec![
            show(glance()),
            show(second.clone()),
            text("نمای دوم را ببینید."),
        ],
    )
    .await;
    assert_eq!(out.view, Some(tree_of(&second)));
    let results = tool_results(&t, &out.conversation_id).await;
    assert_eq!(
        (&results[0]["nodes"], &results[1]["nodes"]),
        (&json!(4), &json!(1))
    );
}

#[tokio::test]
async fn a_refused_call_keeps_what_was_shown() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let bad = json!([add("", None, table("rows", "other"))]);
    let out = ask(
        &t,
        vec![show(glance()), show(bad), text("همان نمای اول ماند.")],
    )
    .await;
    assert_eq!(out.view, Some(tree_of(&glance())));
    let results = tool_results(&t, &out.conversation_id).await;
    assert_eq!(results[0]["shown"], true);
    assert_eq!(only_error(&results[1]).1, "bind.choice");
}

#[tokio::test]
async fn a_bot_turn_never_carries_a_view() {
    let _one = ONE.lock().await;
    let t = setup(vec![
        show(glance()),
        call("read__views", "{}"),
        text("فقط متن."),
    ])
    .await;
    let first = run_bot_turn(&t.deps, &t.agent, None, "چه خبر؟", "u-1")
        .await
        .unwrap();
    assert_eq!(first.view, None);
    assert_eq!(first.reply, "فقط متن.");
    for r in seen(&t) {
        let names = tool_names(&r);
        assert!(!names.contains(&"view__show") && !names.contains(&"read__views"));
        assert!(!r.messages[0].content.contains("view__show"));
    }
    assert_eq!(
        tool_results(&t, &first.conversation_id).await,
        [
            json!({"error": "unknown tool"}),
            json!({"error": "unknown tool"})
        ]
    );
    // The same message again answers the stored outcome, without a view.
    let calls = seen(&t).len();
    let again = run_bot_turn(&t.deps, &t.agent, None, "چه خبر؟", "u-1")
        .await
        .unwrap();
    assert_eq!(again, first);
    assert_eq!(again.view, None);
    assert_eq!(seen(&t).len(), calls);
}

#[tokio::test]
async fn a_call_is_refused_whole_with_a_sentence_for_each_error() {
    let _one = ONE.lock().await;
    // Not an object; `ops` not a list; an operation that is not whole.
    let t = setup(vec![]).await;
    let out = ask(
        &t,
        vec![
            call("view__show", "[1]"),
            call("view__show", r#"{"ops": "add"}"#),
            show(json!([{"op": "add", "parent": ""}, {"op": "remove"}])),
            text("نشد."),
        ],
    )
    .await;
    let results = tool_results(&t, &out.conversation_id).await;
    assert_eq!(only_error(&results[0]), here("", "type"));
    assert_eq!(only_error(&results[1]), here("/ops", "type"));
    let errors = results[2]["errors"].as_object().unwrap();
    assert_eq!(
        errors.keys().collect::<Vec<_>>(),
        ["/ops/0", "/ops/1"],
        "{errors:?}"
    );
    assert_eq!(errors["/ops/0"]["code"], "type");
    // The parser's own words name what is missing.
    assert!(
        errors["/ops/0"]["message"]
            .as_str()
            .unwrap()
            .contains("node"),
        "{errors:?}"
    );

    // Too many operations; too much text; an empty view.
    let many: Vec<Value> = (0..=MAX_OPS)
        .map(|_| json!({"op": "remove", "id": "x"}))
        .collect();
    assert_eq!(refused(json!(many)).await, here("/ops", "view.size"));
    let long = "واژه ".repeat(MAX_VIEW_BYTES / 9);
    let wordy: Vec<Value> = (0..3)
        .map(|i| {
            let n = json!({"id": format!("t{i}"), "type": "aa-table",
                           "props": {"label": long},
                           "bind": {"from": "aa.rows", "where": {"table": "note"}}});
            add("", None, n)
        })
        .collect();
    assert_eq!(refused(json!(wordy)).await, here("/view", "view.size"));
    assert_eq!(refused(json!([])).await, here("/view", "view.empty"));

    // Over the limits: the sentence names today's limits.
    let l = view::limits(Writer::Assistant);
    let wide: Vec<Value> = (0..=l.children)
        .map(|i| add("", None, card(&format!("c{i}"), "کارت")))
        .collect();
    let t = setup(vec![]).await;
    let out = ask(&t, vec![show(json!(wide)), text("نشد.")]).await;
    let results = tool_results(&t, &out.conversation_id).await;
    assert_eq!(only_error(&results[0]), here("/view", "node.children"));
    let sentence = results[0]["errors"]["/view"]["message"].as_str().unwrap();
    for n in [l.nodes, l.depth, l.children] {
        assert!(sentence.contains(&n.to_string()), "{sentence}");
    }

    // The operation's own words where it has them; a sentence for the rest.
    let t = setup(vec![]).await;
    let out = ask(
        &t,
        vec![
            show(json!([{"op": "remove", "id": "nowhere"}])),
            show(json!([add(
                "",
                None,
                json!({"id": "x", "type": "aa-card",
                                             "props": {"label": "x", "colour": "red"}})
            )])),
            show(json!([add(
                "",
                None,
                json!({"id": "x", "type": "aa-card", "variant": "huge",
                                             "props": {"label": "x"}})
            )])),
            text("نشد."),
        ],
    )
    .await;
    let results = tool_results(&t, &out.conversation_id).await;
    assert_eq!(only_error(&results[0]), here("/ops/0/id", "node.not_found"));
    assert_eq!(
        results[0]["errors"]["/ops/0/id"]["message"],
        "no node with this id"
    );
    assert_eq!(only_error(&results[1]).1, "additionalProperties");
    assert_eq!(
        only_error(&results[2]),
        here("/view/children/0/variant", "view.variant")
    );
    for r in &results {
        for e in r["errors"].as_object().unwrap().values() {
            assert_ne!(e["message"], e["code"], "{r}");
        }
    }
}

/// A conversation's rows as `(role, view)`, oldest first.
async fn rows(t: &T, conversation_id: &str) -> Vec<(String, Option<String>)> {
    sqlx::query_as("SELECT role, view FROM agent_message WHERE conversation_id = ? ORDER BY seq")
        .bind(conversation_id)
        .fetch_all(&t.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn the_view_is_stored_with_its_reply() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let out = ask(&t, vec![show(glance()), text("نما را گذاشتم.")]).await;
    let id = out.conversation_id.as_str();
    let view = out.view.clone().expect("a view");

    // On the reply's row, the last of the turn, and on no other.
    let stored = rows(&t, id).await;
    let roles: Vec<&str> = stored.iter().map(|(r, _)| r.as_str()).collect();
    assert_eq!(roles, ["user", "assistant", "tool", "assistant"]);
    let (reply, earlier) = stored.split_last().unwrap();
    assert!(earlier.iter().all(|(_, v)| v.is_none()), "{earlier:?}");
    // The checked tree as the kernel serializes it: types, words, binds, paths.
    assert_eq!(reply.1.as_deref(), Some(view.to_string().as_str()));
    assert_eq!(view, tree_of(&glance()));

    // The conversation answers each message with the view its reply carries.
    let with = agent::conversation_with_views(&t.pool, &t.owner_sub, id)
        .await
        .unwrap()
        .expect("the owner's conversation");
    let (messages, views): (Vec<Message>, Vec<Option<Value>>) = with.into_iter().unzip();
    assert_eq!(views, [None, None, None, Some(view.clone())]);
    assert_eq!(messages, history(&t, id).await);
    assert_eq!(messages.last().unwrap().content, "نما را گذاشتم.");
    // It is the owner's alone.
    let other = agent::conversation_with_views(&t.pool, "someone-else", id)
        .await
        .unwrap();
    assert!(other.is_none());
    let nowhere = agent::conversation_with_views(&t.pool, &t.owner_sub, "no-such")
        .await
        .unwrap();
    assert!(nowhere.is_none());

    // A turn without a view stores none, and the earlier view stays where it was.
    t.fake.script.lock().unwrap().push_back(text("سلام."));
    run_turn_with(&t.deps, &t.agent, Some(id), "سلام", drawing())
        .await
        .unwrap();
    let stored = rows(&t, id).await;
    let held: Vec<bool> = stored.iter().map(|(_, v)| v.is_some()).collect();
    assert_eq!(held, [false, false, false, true, false, false]);
    assert_eq!(
        count(
            &t,
            "SELECT COUNT(*) FROM agent_message WHERE view IS NOT NULL"
        )
        .await,
        1
    );
}

#[tokio::test]
async fn a_stored_view_that_no_longer_passes_is_left_out() {
    let _one = ONE.lock().await;
    // Only this test uses the owner `gone`, so removing its views disturbs
    // no other test.
    let totals = ReadDecl {
        name: "gone.totals",
        label: "شمار",
        shape: Shape::Scalar,
        filters: &[],
        fields: &["count"],
        route: "GET /v1/gone/totals",
        permission: "signed in",
    };
    view::register_read("gone", totals).unwrap();
    let card = leaf("gone-card", Some(("value", "number")), Some("gone.totals"));
    view::register("gone", card).unwrap();
    view::offer("gone", "gone-card", fits("value", "count")).unwrap();

    let t = setup(vec![]).await;
    let node = json!({"id": "g", "type": "gone-card",
                      "props": {"label": "شمار", "value": "{{item.count}}"},
                      "bind": {"from": "gone.totals"}});
    let ops = json!([add("", None, node)]);
    let out = ask(&t, vec![show(ops.clone()), text("این هم شمار.")]).await;
    let id = out.conversation_id.as_str();
    assert_eq!(out.view, Some(tree_of(&ops)));
    let views = |t: &T| {
        let (pool, owner, id) = (t.pool.clone(), t.owner_sub.clone(), id.to_owned());
        async move {
            let all = agent::conversation_with_views(&pool, &owner, &id).await;
            let all = all.unwrap().unwrap();
            all.into_iter().map(|(_, v)| v).collect::<Vec<_>>()
        }
    };
    assert_eq!(views(&t).await.last().unwrap(), &out.view);

    assert_eq!(view::remove("gone"), 1);
    assert_eq!(view::remove_reads("gone"), 1);
    // The reply comes back with its text alone; the row is as it was.
    assert!(views(&t).await.iter().all(Option::is_none));
    let messages = history(&t, id).await;
    assert_eq!(messages.last().unwrap().content, "این هم شمار.");
    let stored = rows(&t, id).await;
    assert_eq!(
        stored.last().unwrap().1.as_deref(),
        Some(out.view.unwrap().to_string().as_str())
    );
    // A stored text that is not a tree is left out too.
    sqlx::query("UPDATE agent_message SET view = 'not a tree' WHERE conversation_id = ?")
        .bind(id)
        .execute(&t.pool)
        .await
        .unwrap();
    assert!(views(&t).await.iter().all(Option::is_none));
    assert_eq!(history(&t, id).await, messages);
}

#[tokio::test]
async fn the_view_goes_with_its_message_at_retention() {
    let _one = ONE.lock().await;
    use chrono::{Duration, Utc};
    let t = setup(vec![]).await;
    let out = ask(&t, vec![show(glance()), text("نما را گذاشتم.")]).await;
    let held = "SELECT COUNT(*) FROM agent_message WHERE view IS NOT NULL";
    assert_eq!(count(&t, held).await, 1);
    // A day before the limit the message and its view are still there.
    let at = |days: i64| -> Arc<dyn karb_core::clock::Clock> {
        Arc::new(karb_core::clock::FixedClock(
            Utc::now() + Duration::days(days),
        ))
    };
    let days = karb_core::retention::AGENT_MESSAGE_DAYS;
    karb_core::retention::sweep(&t.pool, &[], at(days - 1))
        .await
        .unwrap();
    assert_eq!(count(&t, held).await, 1);
    let report = karb_core::retention::sweep(&t.pool, &[], at(days + 1))
        .await
        .unwrap();
    assert_eq!(report.agent_messages, 4);
    assert_eq!(count(&t, held).await, 0);
    assert_eq!(count(&t, "SELECT COUNT(*) FROM agent_message").await, 0);
    let gone = agent::conversation_with_views(&t.pool, &t.owner_sub, &out.conversation_id)
        .await
        .unwrap();
    assert!(gone.is_none());
}

/// A `view__show` call that changes the conversation's last view.
fn show_on_last(ops: Value) -> Result<AiResponse, CapabilityError> {
    call("view__show", &json!({"ops": ops, "on": "last"}).to_string())
}

/// A follow-up turn on a conversation, with the script already queued.
async fn follow_up(
    t: &T,
    conversation_id: &str,
    script: Vec<Result<AiResponse, CapabilityError>>,
) -> TurnOutcome {
    t.fake.script.lock().unwrap().extend(script);
    run_turn_with(
        &t.deps,
        &t.agent,
        Some(conversation_id),
        "عوضش کن",
        drawing(),
    )
    .await
    .unwrap()
}

fn two_cards() -> Value {
    json!([
        add("", None, card("now", "اکنون")),
        add("", Some("now"), card("before", "پیش‌تر")),
    ])
}

#[tokio::test]
async fn a_follow_up_changes_the_last_view_by_id() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let first = ask(&t, vec![show(two_cards()), text("دو کارت گذاشتم.")]).await;
    let id = first.conversation_id.as_str();
    let change = json!([
        {"op": "set", "id": "now", "props": {"label": "همین حالا"}},
        {"op": "remove", "id": "before"},
    ]);
    let second = follow_up(&t, id, vec![show_on_last(change), text("عوض شد.")]).await;

    // The changed tree: one card, with its new label and its bind as it was.
    let mut expected = tree_of(&json!([add("", None, card("now", "همین حالا"))]));
    assert_eq!(second.view, Some(expected.clone()));
    expected["children"][0]["props"]["label"] = json!("اکنون");
    assert_ne!(second.view, Some(expected));
    assert_eq!(second.reply, "عوض شد.");
    let results = tool_results(&t, id).await;
    assert_eq!(
        results.last().unwrap(),
        &json!({"shown": true, "nodes": 1, "outline": [
            {"id": "", "type": "view", "children": ["now"]},
            {"id": "now", "type": "aa-card"}
        ]})
    );
    // The tool says that a call may name the last view.
    let tool = seen(&t)[0]
        .tools
        .iter()
        .find(|t| t.name == "view__show")
        .cloned()
        .unwrap();
    assert_eq!(tool.parameters["properties"]["on"]["enum"], json!(["last"]));

    // Each reply keeps its own whole tree: the first one is as it was.
    let all = agent::conversation_with_views(&t.pool, &t.owner_sub, id)
        .await
        .unwrap()
        .unwrap();
    let views: Vec<Value> = all.into_iter().filter_map(|(_, v)| v).collect();
    assert_eq!(views, [tree_of(&two_cards()), second.view.clone().unwrap()]);

    // A third turn changes the second view, the latest one.
    let rename = json!([{"op": "set", "id": "now", "props": {"label": "تازه"}}]);
    let third = follow_up(&t, id, vec![show_on_last(rename), text("باز هم عوض شد.")]).await;
    assert_eq!(
        third.view,
        Some(tree_of(&json!([add("", None, card("now", "تازه"))])))
    );
    // And a call without `on` starts from an empty view, as before.
    let fresh = json!([add("", None, card("other", "دیگر"))]);
    let fourth = follow_up(&t, id, vec![show(fresh.clone()), text("نمای تازه.")]).await;
    assert_eq!(fourth.view, Some(tree_of(&fresh)));
}

#[tokio::test]
async fn on_last_without_an_earlier_view_is_refused() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let rename = json!([{"op": "set", "id": "now", "props": {"label": "تازه"}}]);
    let out = ask(
        &t,
        vec![
            show_on_last(rename.clone()),
            call(
                "view__show",
                &json!({"ops": rename, "on": "first"}).to_string(),
            ),
            text("نمایی نبود."),
        ],
    )
    .await;
    assert_eq!(out.view, None);
    let results = tool_results(&t, &out.conversation_id).await;
    assert_eq!(only_error(&results[0]), here("/on", "view.last"));
    // It counts as a refusal of the turn.
    assert_eq!(results[0]["tries_left"], 2);
    // Any other value of `on` is not one the tool takes.
    assert_eq!(only_error(&results[1]), here("/on", "type"));
    assert_eq!(results[1]["tries_left"], 1);

    // A conversation whose earlier replies carried no view has none either.
    let id = out.conversation_id.as_str();
    let rename = json!([{"op": "set", "id": "now", "props": {"label": "تازه"}}]);
    let again = follow_up(&t, id, vec![show_on_last(rename), text("نمایی نبود.")]).await;
    assert_eq!(again.view, None);
    let results = tool_results(&t, id).await;
    assert_eq!(
        only_error(results.last().unwrap()),
        here("/on", "view.last")
    );
}

#[tokio::test]
async fn on_last_in_one_turn_names_what_was_just_shown() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let rename = json!([{"op": "set", "id": "before", "props": {"label": "دیروز"}}]);
    let out = ask(
        &t,
        vec![
            show(two_cards()),
            show_on_last(rename),
            text("برچسب را هم عوض کردم."),
        ],
    )
    .await;
    let expected = tree_of(&json!([
        add("", None, card("now", "اکنون")),
        add("", Some("now"), card("before", "دیروز")),
    ]));
    assert_eq!(out.view, Some(expected));
    // What was shown in this turn comes before the stored view of an earlier
    // answer.
    let id = out.conversation_id.as_str();
    let fresh = json!([add("", None, card("solo", "تنها"))]);
    let rename = json!([{"op": "set", "id": "solo", "props": {"label": "یکی"}}]);
    let next = follow_up(
        &t,
        id,
        vec![show(fresh), show_on_last(rename), text("یک کارت.")],
    )
    .await;
    assert_eq!(
        next.view,
        Some(tree_of(&json!([add("", None, card("solo", "یکی"))])))
    );
    // A change that does not pass leaves the last view as it was.
    let bad = json!([{"op": "set", "id": "solo", "props": {"label": "۱۲ مورد"}}]);
    let kept = follow_up(&t, id, vec![show_on_last(bad), text("نشد.")]).await;
    assert_eq!(kept.view, None);
    let results = tool_results(&t, id).await;
    assert_eq!(
        only_error(results.last().unwrap()),
        here("/view/children/0/props/label", "view.fact")
    );
}

#[tokio::test]
async fn an_earlier_view_that_no_longer_passes_is_not_a_base() {
    let _one = ONE.lock().await;
    // Only this test uses the owner `gone2`.
    let totals = ReadDecl {
        name: "gone2.totals",
        label: "شمار",
        shape: Shape::Scalar,
        filters: &[],
        fields: &["count"],
        route: "GET /v1/gone2/totals",
        permission: "signed in",
    };
    view::register_read("gone2", totals).unwrap();
    let decl = leaf(
        "gone2-card",
        Some(("value", "number")),
        Some("gone2.totals"),
    );
    view::register("gone2", decl).unwrap();
    view::offer("gone2", "gone2-card", fits("value", "count")).unwrap();

    let t = setup(vec![]).await;
    let node = json!({"id": "g", "type": "gone2-card",
                      "props": {"label": "شمار", "value": "{{item.count}}"},
                      "bind": {"from": "gone2.totals"}});
    let out = ask(
        &t,
        vec![show(json!([add("", None, node)])), text("این هم شمار.")],
    )
    .await;
    assert!(out.view.is_some());
    let id = out.conversation_id.as_str();

    assert_eq!(view::remove("gone2"), 1);
    assert_eq!(view::remove_reads("gone2"), 1);
    let rename = json!([{"op": "set", "id": "g", "props": {"label": "تازه"}}]);
    let next = follow_up(&t, id, vec![show_on_last(rename), text("نمایی نبود.")]).await;
    assert_eq!(next.view, None);
    let results = tool_results(&t, id).await;
    assert_eq!(
        only_error(results.last().unwrap()),
        here("/on", "view.last")
    );
}

/// Everything the engine keeps of its runs.
async fn journal_dump(t: &T) -> String {
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT input FROM engine_run
         UNION ALL SELECT COALESCE(output, '') || attrs FROM engine_step",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    rows.join("\n")
}

#[tokio::test]
async fn settle_clears_a_view_from_the_journal() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let secret = json!([add("", None, card("now", "SECRET-LABEL"))]);
    let out = ask(&t, vec![show(secret), text("SECRET-REPLY")]).await;
    assert!(out.view.is_some());
    assert!(!format!("{out:?}").contains("SECRET"));
    let dump = journal_dump(&t).await;
    assert!(!dump.contains("SECRET"), "{dump}");
    assert_eq!(
        count(
            &t,
            "SELECT COUNT(*) FROM engine_step WHERE output IS NOT NULL"
        )
        .await,
        0
    );
}

/// The history does not commit the first time, after the changeset is filed:
/// the next message finishes the turn, and its view is worked out again from
/// the journal, with the view of the turn before as its base.
#[tokio::test]
async fn a_turn_finished_later_stores_the_view_it_showed() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let first = ask(&t, vec![show(two_cards()), text("دو کارت گذاشتم.")]).await;
    let id = first.conversation_id.as_str();
    let home: String = sqlx::query_scalar("SELECT id FROM site_page LIMIT 1")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    let edit = json!({"page_id": home, "block_id": "hero", "props": {"title": "تازه"}});
    let rename = json!([{"op": "set", "id": "now", "props": {"label": "همین حالا"}}]);
    let remove = json!([{"op": "remove", "id": "before"}]);
    t.fake.script.lock().unwrap().extend([
        show_on_last(rename),
        call("page__set_block", &edit.to_string()),
        show_on_last(remove),
        text("عوض شد."),
    ]);
    sqlx::query(
        "CREATE TRIGGER no_history BEFORE INSERT ON agent_message
         BEGIN SELECT RAISE(ABORT, 'simulated crash'); END",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    let cut = run_turn_with(&t.deps, &t.agent, Some(id), "عوضش کن", drawing()).await;
    assert!(cut.is_err(), "{cut:?}");
    sqlx::query("DROP TRIGGER no_history")
        .execute(&t.pool)
        .await
        .unwrap();
    t.fake.script.lock().unwrap().push_back(text("باشه."));
    run_turn(&t.deps, &t.agent, Some(id), "ممنون")
        .await
        .unwrap();

    let all = agent::conversation_with_views(&t.pool, &t.owner_sub, id)
        .await
        .unwrap()
        .unwrap();
    let views: Vec<Value> = all.into_iter().filter_map(|(_, v)| v).collect();
    let expected = tree_of(&json!([add("", None, card("now", "همین حالا"))]));
    assert_eq!(views, [tree_of(&two_cards()), expected]);
    assert_eq!(count(&t, "SELECT COUNT(*) FROM changeset").await, 1);
}

/// The view is an extra: when what a run stored for it cannot be read, the
/// turn still ends, with its text and no view.
#[tokio::test]
async fn a_view_that_cannot_be_read_leaves_the_text_reply() {
    let _one = ONE.lock().await;
    let t = setup(vec![]).await;
    let first = ask(&t, vec![text("سلام.")]).await;
    let id = first.conversation_id.as_str();
    // The turn files a page change, so that a cut one is finished later
    // instead of being dropped.
    let home: String = sqlx::query_scalar("SELECT id FROM site_page LIMIT 1")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    let edit = json!({"page_id": home, "block_id": "hero", "props": {"title": "تازه"}});
    t.fake.script.lock().unwrap().extend([
        show(two_cards()),
        call("page__set_block", &edit.to_string()),
        text("دو کارت گذاشتم."),
    ]);
    sqlx::query(
        "CREATE TRIGGER no_history BEFORE INSERT ON agent_message
         BEGIN SELECT RAISE(ABORT, 'simulated crash'); END",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    let cut = run_turn_with(&t.deps, &t.agent, Some(id), "نشان بده", drawing()).await;
    assert!(cut.is_err(), "{cut:?}");
    sqlx::query("DROP TRIGGER no_history")
        .execute(&t.pool)
        .await
        .unwrap();
    let broken = sqlx::query(
        "UPDATE engine_run SET input = json_set(input, '$.views', json('{\"x\": 1}'))
         WHERE json_extract(input, '$.views') IS NOT NULL",
    )
    .execute(&t.pool)
    .await
    .unwrap();
    // The run of the first message was offered views too; it is finished.
    assert!(broken.rows_affected() >= 1);
    t.fake.script.lock().unwrap().push_back(text("باشه."));
    run_turn(&t.deps, &t.agent, Some(id), "ممنون")
        .await
        .unwrap();

    let all = agent::conversation_with_views(&t.pool, &t.owner_sub, id)
        .await
        .unwrap()
        .unwrap();
    assert!(all.iter().all(|(_, view)| view.is_none()));
    let said: Vec<&str> = all.iter().map(|(m, _)| m.content.as_str()).collect();
    assert!(said.contains(&"دو کارت گذاشتم."), "{said:?}");
}
