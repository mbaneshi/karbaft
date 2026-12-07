use ground_core::agent::{AgentDeps, AgentError, Brain, run_turn};
use ground_core::auth::{Actor, create_user};
use ground_core::capability::{
    AiResponse, AiSender, CapabilityError, FakeAi, Message, Role, ToolCall,
};
use ground_core::changeset::Changesets;
use ground_core::command::Commands;
use ground_core::ctx::Ctx;
use ground_core::entity::EntityStore;
use ground_core::events::Bus;
use ground_core::module::{Capabilities, ModuleRegistry};
use ground_core::policy::RolePolicy;
use ground_core::settings::{Registry, SettingsStore, commands::UpdateSettings};
use ground_core::site::SiteModule;
use ground_core::{agent, db};
use serde_json::{Value, json};
use std::sync::Arc;

struct T {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    deps: AgentDeps,
    fake: Arc<FakeAi>,
    agent: Ctx,
    owner_sub: String,
    page_id: String,
}

fn home() -> Value {
    json!({
        "slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [
            {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "سلام"}}]},
        ]}
    })
}

async fn setup(script: Vec<Result<AiResponse, CapabilityError>>) -> T {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let owner = create_user(&pool, "owner", "pw-123456", "admin")
        .await
        .unwrap();
    let bus = Bus::new();
    let mut registry = Registry::new();
    registry.register::<Brain>();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    let modules = ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        pool.clone(),
        &mut registry,
        &mut commands,
        &Capabilities::default(),
        Arc::new(ground_core::clock::SystemClock),
        Arc::new(ground_core::ids::UuidV7),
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
    let changesets = Changesets::new(pool.clone(), page.clone());
    changesets.register_commands(&mut commands);
    let commands = Arc::new(commands);
    changesets.bind(&commands);

    let human = Ctx::system(owner.clone());
    let out = commands
        .run(&human, "page.create", json!({"data": home()}))
        .await
        .unwrap();
    commands
        .run(
            &human,
            "settings.update",
            json!({"group": "brain", "version": 0,
                   "value": {"name": "دفتر نقشه‌برداری آریا", "industry": "", "services": [],
                             "area": "", "hours": "", "tone": "", "audience": "", "faqs": []}}),
        )
        .await
        .unwrap();

    let fake = FakeAi::default();
    fake.script.lock().unwrap().extend(script);
    let fake = Arc::new(fake);
    let deps = AgentDeps::new(
        pool.clone(),
        AiSender::new(vec![fake.clone()]),
        commands,
        changesets,
        settings,
        EntityStore::new(pool.clone(), bus),
        page,
    );
    T {
        _dir: dir,
        pool,
        deps,
        fake,
        agent: Ctx::system(Actor::agent_for(&owner)),
        owner_sub: owner.sub.clone(),
        page_id: out["id"].as_str().unwrap().to_owned(),
    }
}

fn calls(cs: &[(&str, &str)]) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: String::new(),
        tool_calls: cs
            .iter()
            .enumerate()
            .map(|(i, (name, args))| ToolCall {
                id: format!("c{i}"),
                name: (*name).into(),
                arguments: (*args).into(),
            })
            .collect(),
        usage: None,
    })
}

fn call(name: &str, args: &str) -> Result<AiResponse, CapabilityError> {
    calls(&[(name, args)])
}

fn text(s: &str) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: s.into(),
        tool_calls: vec![],
        usage: None,
    })
}

fn set_title(page_id: &str, title: &str) -> String {
    json!({"page_id": page_id, "block_id": "hero", "props": {"title": title}}).to_string()
}

async fn stored_title(t: &T) -> (i64, String) {
    let (v, d): (i64, String) = sqlx::query_as("SELECT version, data FROM site_page WHERE id = ?")
        .bind(&t.page_id)
        .fetch_one(&t.pool)
        .await
        .unwrap();
    let d: Value = serde_json::from_str(&d).unwrap();
    (
        v,
        d["doc"]["sections"][0]["blocks"][0]["props"]["title"]
            .as_str()
            .unwrap()
            .to_owned(),
    )
}

async fn history(t: &T, conversation_id: &str) -> Vec<Message> {
    agent::conversation(&t.pool, &t.owner_sub, conversation_id)
        .await
        .unwrap()
        .expect("the owner's conversation")
}

async fn tool_messages(t: &T, conversation_id: &str) -> Vec<Message> {
    history(t, conversation_id)
        .await
        .into_iter()
        .filter(|m| m.role == Role::Tool)
        .collect()
}

#[tokio::test]
async fn turn_queues_edit_as_changeset_not_applied() {
    let t = setup(vec![]).await;
    t.fake.script.lock().unwrap().extend([
        call("read__page", &json!({"id": t.page_id}).to_string()),
        call("page__set_block", &set_title(&t.page_id, "تیتر تازه")),
        text("تیتر را عوض کردم."),
    ]);
    let out = run_turn(&t.deps, &t.agent, None, "تیتر صفحهٔ اول را عوض کن")
        .await
        .unwrap();
    assert_eq!(out.reply, "تیتر را عوض کردم.");
    let id = out.changeset_id.expect("a changeset");
    assert_eq!(stored_title(&t).await, (1, "سلام".to_owned()));
    let view = t.deps.changesets.get(&id).await.unwrap().unwrap();
    assert_eq!(view.status, "proposed");
    assert_eq!(view.summary, "تیتر را عوض کردم.");
    assert_eq!(view.conversation_id.as_deref(), Some(&*out.conversation_id));
    assert_eq!(
        view.changes[0].after.doc.sections[0].blocks[0].props["title"],
        "تیتر تازه"
    );
    // The read tool really ran: its result carried the stored page.
    let tools = tool_messages(&t, &out.conversation_id).await;
    assert!(tools[0].content.contains("سلام"), "{}", tools[0].content);
    assert_eq!(tools[1].content, "queued for owner approval");
}

#[tokio::test]
async fn versions_are_set_by_the_loop_not_the_model() {
    let t = setup(vec![]).await;
    // Two ops on one page in one turn, with wrong or missing versions.
    let a = json!({"page_id": t.page_id, "version": 99, "block_id": "hero",
                   "props": {"title": "یک"}})
    .to_string();
    let b = set_title(&t.page_id, "دو");
    t.fake.script.lock().unwrap().extend([
        calls(&[("page__set_block", &a), ("page__set_block", &b)]),
        text("دو تغییر."),
    ]);
    let out = run_turn(&t.deps, &t.agent, None, "دو بار عوض کن")
        .await
        .unwrap();
    let view = t
        .deps
        .changesets
        .get(&out.changeset_id.unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(view.ops.len(), 2);
    assert_eq!(view.ops[0].input["version"], 1);
    assert_eq!(view.ops[1].input["version"], 2);
    assert_eq!(
        view.changes[0].after.doc.sections[0].blocks[0].props["title"],
        "دو"
    );
}

#[tokio::test]
async fn turn_includes_brain_and_tools() {
    let t = setup(vec![text("سلام!")]).await;
    run_turn(&t.deps, &t.agent, None, "سلام").await.unwrap();
    let seen = t.fake.seen.lock().unwrap().clone();
    assert_eq!(seen[0].messages[0].role, Role::System);
    assert!(seen[0].messages[0].content.contains("دفتر نقشه‌برداری آریا"));
    let names: Vec<&str> = seen[0].tools.iter().map(|t| t.name.as_str()).collect();
    for n in [
        "read__pages",
        "read__page",
        "read__brain",
        "page__set_block",
    ] {
        assert!(names.contains(&n), "{n} missing from {names:?}");
    }
    assert!(!names.iter().any(|n| n.starts_with("changeset__")));
    // Write tools are only the page ops the changeset preview replays.
    let writes: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| !n.starts_with("read__"))
        .collect();
    for n in &writes {
        assert!(
            [
                "page__set_block",
                "page__add_block",
                "page__update",
                "page__create"
            ]
            .contains(n),
            "{n} is offered but the preview cannot show it"
        );
    }
    for n in ["settings__update", "page__delete", "modules__set_enabled"] {
        assert!(!names.contains(&n), "{n} offered: {names:?}");
    }
    // The loop owns page versions; the model never sees the field.
    let set_block = seen[0]
        .tools
        .iter()
        .find(|t| t.name == "page__set_block")
        .unwrap();
    assert!(set_block.parameters["properties"].get("version").is_none());
}

#[tokio::test]
async fn turn_redacts_owner_phone() {
    let t = setup(vec![]).await;
    t.fake.script.lock().unwrap().extend([
        call("page__set_block", &set_title(&t.page_id, "تماس: [PHONE_1]")),
        text("شماره [PHONE_1] را گذاشتم."),
    ]);
    let out = run_turn(
        &t.deps,
        &t.agent,
        None,
        "شمارهٔ ۰۹۱۲۳۴۵۶۷۸۹ را در تیتر بگذار",
    )
    .await
    .unwrap();
    let seen = t.fake.seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 2);
    for req in seen.iter() {
        let all = serde_json::to_string(req).unwrap();
        for digits in ["912", "۹۱۲", "٩١٢"] {
            assert!(!all.contains(digits), "{digits} leaked: {all}");
        }
        assert!(all.contains("[PHONE_1]"));
    }
    // Restored for the owner: the reply, the queued op and the history.
    assert_eq!(out.reply, "شماره ۰۹۱۲۳۴۵۶۷۸۹ را گذاشتم.");
    let view = t
        .deps
        .changesets
        .get(&out.changeset_id.unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(view.ops[0].input["props"]["title"], "تماس: ۰۹۱۲۳۴۵۶۷۸۹");
    let history = history(&t, &out.conversation_id).await;
    assert!(history.iter().all(|m| {
        !m.content.contains("[PHONE_1]")
            && m.tool_calls
                .iter()
                .all(|c| !c.arguments.contains("[PHONE_1]"))
    }));
}

#[tokio::test]
async fn bad_tool_calls_return_errors_and_continue() {
    let t = setup(vec![]).await;
    let missing_block =
        json!({"page_id": t.page_id, "block_id": "nope", "props": {"title": "x"}}).to_string();
    t.fake.script.lock().unwrap().extend([
        call("page__explode", "{}"),
        call("page__set_block", "not json"),
        call("page__set_block", &missing_block),
        text("نشد."),
    ]);
    let out = run_turn(&t.deps, &t.agent, None, "کاری بکن").await.unwrap();
    assert_eq!(out.reply, "نشد.");
    assert_eq!(out.changeset_id, None);
    let tools = tool_messages(&t, &out.conversation_id).await;
    assert_eq!(tools.len(), 3);
    assert!(tools[0].content.contains("unknown tool"));
    assert!(tools[1].content.contains("arguments must be a JSON object"));
    assert!(
        tools[2].content.contains("block.not_found"),
        "{}",
        tools[2].content
    );
    // Each error went back to the model.
    let seen = t.fake.seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 4);
    assert!(
        seen[3]
            .messages
            .iter()
            .any(|m| m.content.contains("block.not_found"))
    );
}

#[tokio::test]
async fn loop_capped_at_six_calls() {
    let t = setup(vec![]).await;
    t.fake
        .script
        .lock()
        .unwrap()
        .extend((0..10).map(|_| call("page__set_block", &set_title(&t.page_id, "باز"))));
    let out = run_turn(&t.deps, &t.agent, None, "ادامه بده")
        .await
        .unwrap();
    assert_eq!(t.fake.seen.lock().unwrap().len(), 6);
    assert_eq!(
        out.reply,
        "کار را تا همین‌جا آماده کردم؛ پیشنهاد را بررسی کنید."
    );
    // Whatever was queued is still proposed.
    let view = t
        .deps
        .changesets
        .get(&out.changeset_id.unwrap())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(view.ops.len(), 6);
}

#[tokio::test]
async fn ai_unavailable_returns_error_and_queues_nothing() {
    let t = setup(vec![]).await;
    t.fake.script.lock().unwrap().extend([
        call("page__set_block", &set_title(&t.page_id, "x")),
        Err(CapabilityError::Unavailable("down".into())),
    ]);
    let r = run_turn(&t.deps, &t.agent, None, "سلام").await;
    assert!(matches!(r, Err(AgentError::Unavailable(_))), "{r:?}");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM changeset")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn no_provider_is_missing() {
    let mut t = setup(vec![]).await;
    t.deps.ai = AiSender::new(vec![]);
    let r = run_turn(&t.deps, &t.agent, None, "سلام").await;
    assert!(matches!(r, Err(AgentError::Missing)), "{r:?}");
}

#[tokio::test]
async fn turn_event_has_no_text() {
    let t = setup(vec![]).await;
    t.fake.script.lock().unwrap().extend([
        call("page__set_block", &set_title(&t.page_id, "تیتر")),
        text("انجام شد."),
    ]);
    let out = run_turn(&t.deps, &t.agent, None, "تیتر را عوض کن")
        .await
        .unwrap();
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT event, entity_id, after FROM event_log
         WHERE event IN ('changeset.proposed', 'agent.turn') ORDER BY seq",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0, "changeset.proposed");
    // The summary is the reply (chat text): it stays on the changeset row.
    let proposed: Value = serde_json::from_str(&rows[0].2).unwrap();
    assert!(proposed.get("summary").is_none(), "{proposed}");
    assert!(!rows[0].2.contains("انجام شد"), "{}", rows[0].2);
    assert_eq!(proposed["summary_len"], json!("انجام شد.".chars().count()));
    assert_eq!(proposed["id"], json!(out.changeset_id));
    assert_eq!(proposed["ops"][0]["command"], "page.set_block");
    assert_eq!(rows[1].0, "agent.turn");
    assert_eq!(rows[1].1, out.conversation_id);
    let after: Value = serde_json::from_str(&rows[1].2).unwrap();
    assert_eq!(
        after,
        json!({"conversation_id": out.conversation_id, "model_calls": 2, "tool_calls": 1,
               "changeset_id": out.changeset_id})
    );
    assert!(after.get("text").is_none() && after.get("content").is_none());
}

#[tokio::test]
async fn conversation_continues_with_history() {
    let t = setup(vec![text("اول"), text("دوم")]).await;
    let a = run_turn(&t.deps, &t.agent, None, "یک").await.unwrap();
    let b = run_turn(&t.deps, &t.agent, Some(&a.conversation_id), "دو")
        .await
        .unwrap();
    assert_eq!(a.conversation_id, b.conversation_id);
    let seen = t.fake.seen.lock().unwrap().clone();
    let contents: Vec<&str> = seen[1].messages[1..]
        .iter()
        .map(|m| m.content.as_str())
        .collect();
    assert_eq!(contents, ["یک", "اول", "دو"]);
    let history = history(&t, &a.conversation_id).await;
    assert_eq!(history.len(), 4);
}

#[tokio::test]
async fn turns_on_one_conversation_are_serialized() {
    let t = setup(vec![text("صفر"), text("اول"), text("دوم")]).await;
    let first = run_turn(&t.deps, &t.agent, None, "شروع").await.unwrap();
    let id = first.conversation_id.as_str();
    let (a, b) = tokio::join!(
        run_turn(&t.deps, &t.agent, Some(id), "یک"),
        run_turn(&t.deps, &t.agent, Some(id), "دو"),
    );
    a.unwrap();
    b.unwrap();
    // The later turn saw the earlier one's whole exchange.
    let seen = t.fake.seen.lock().unwrap().clone();
    let lens: Vec<usize> = seen.iter().map(|r| r.messages.len()).collect();
    assert_eq!(lens, [2, 4, 6]);
    assert_eq!(history(&t, id).await.len(), 6);
}

#[tokio::test]
async fn conversations_belong_to_their_owner() {
    let t = setup(vec![text("اول"), text("نباید")]).await;
    let a = run_turn(&t.deps, &t.agent, None, "یک").await.unwrap();
    let other = create_user(&t.pool, "other", "pw-123456", "admin")
        .await
        .unwrap();
    let b = Ctx::system(Actor::agent_for(&other));
    // Neither readable nor continuable by someone else, nor by an invented id.
    assert!(
        agent::conversation(&t.pool, &other.sub, &a.conversation_id)
            .await
            .unwrap()
            .is_none()
    );
    for id in [a.conversation_id.as_str(), "made-up"] {
        let r = run_turn(&t.deps, &b, Some(id), "دو").await;
        assert!(matches!(r, Err(AgentError::ConversationNotFound)), "{r:?}");
    }
    let r = run_turn(&t.deps, &t.agent, Some("made-up"), "دو").await;
    assert!(matches!(r, Err(AgentError::ConversationNotFound)), "{r:?}");
    // Nothing reached the model and nothing was added.
    assert_eq!(t.fake.seen.lock().unwrap().len(), 1);
    assert_eq!(history(&t, &a.conversation_id).await.len(), 2);
}

fn priced(s: &str, cost_rial: i64) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: s.into(),
        tool_calls: vec![],
        usage: Some(ground_core::capability::AiUsage {
            prompt_tokens: 800,
            completion_tokens: 200,
            cost_rial: Some(cost_rial),
            model: "gpt-4o-mini".into(),
            provider: String::new(),
        }),
    })
}

async fn fund(t: &T, rial: i64) {
    let ctx = Ctx::system(Actor::system());
    ground_core::wallet::topup(
        &ground_core::wallet::WalletCtx::new(&t.pool, &ctx),
        rial,
        "seed",
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn turn_holds_then_captures_the_reported_cost() {
    let t = setup(vec![]).await;
    fund(&t, 200_000).await;
    t.fake
        .script
        .lock()
        .unwrap()
        .extend([priced("سلام.", 3_000)]);
    run_turn(&t.deps, &t.agent, None, "سلام").await.unwrap();
    let s = ground_core::wallet::status(&t.pool).await.unwrap();
    assert_eq!((s.balance_rial, s.held_rial), (197_000, 0));
    let entries = ground_core::wallet::ledger(&t.pool, None, 10)
        .await
        .unwrap();
    let cap = entries.iter().find(|e| e.kind == "capture").unwrap();
    assert_eq!(cap.amount_rial, 3_000);
    assert_eq!(cap.capability.as_deref(), Some("ai"));
    assert_eq!(cap.provider.as_deref(), Some("fake"));
    assert_eq!(cap.unit.as_deref(), Some("token"));
    assert_eq!(cap.quantity, Some(1000.0));
    assert!(entries.iter().any(|e| e.kind == "hold"));
}

#[tokio::test]
async fn turn_without_funds_is_refused_before_the_model_is_called() {
    let t = setup(vec![]).await;
    fund(&t, 10).await;
    let r = run_turn(&t.deps, &t.agent, None, "سلام").await;
    match r {
        Err(AgentError::InsufficientFunds {
            needed_rial,
            available_rial,
        }) => assert_eq!((needed_rial, available_rial), (50_000, 10)),
        other => panic!("{other:?}"),
    }
    assert!(t.fake.seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn failed_ai_call_releases_its_hold() {
    let t = setup(vec![Err(CapabilityError::Unavailable("down".into()))]).await;
    fund(&t, 100_000).await;
    assert!(run_turn(&t.deps, &t.agent, None, "سلام").await.is_err());
    let s = ground_core::wallet::status(&t.pool).await.unwrap();
    assert_eq!((s.balance_rial, s.held_rial), (100_000, 0));
    let kinds: Vec<String> = ground_core::wallet::ledger(&t.pool, None, 10)
        .await
        .unwrap()
        .into_iter()
        .map(|e| e.kind)
        .collect();
    assert_eq!(kinds, ["release", "hold", "topup"]);
}

#[tokio::test]
async fn free_mode_turn_records_usage_at_zero() {
    let t = setup(vec![priced("سلام.", 3_000)]).await;
    run_turn(&t.deps, &t.agent, None, "سلام").await.unwrap();
    let s = ground_core::wallet::status(&t.pool).await.unwrap();
    assert_eq!(s.mode, "free");
    assert_eq!(s.totals[0].spent_rial, 0);
    assert_eq!(s.totals[0].quantity, 1000.0);
}

#[tokio::test]
async fn no_usage_charges_the_minimum_and_releases_the_rest() {
    let t = setup(vec![text("سلام.")]).await;
    fund(&t, 100_000).await;
    let ctx = Ctx::system(Actor::system());
    ground_core::wallet::set_prices(
        &ground_core::wallet::WalletCtx::new(&t.pool, &ctx),
        &ground_core::wallet::PriceList {
            min_charge_rial: 700,
            ..ground_core::wallet::PriceList::default()
        },
    )
    .await
    .unwrap();
    run_turn(&t.deps, &t.agent, None, "سلام").await.unwrap();
    let s = ground_core::wallet::status(&t.pool).await.unwrap();
    assert_eq!((s.balance_rial, s.held_rial), (99_300, 0));
}

#[tokio::test]
async fn config_prices_take_precedence_in_the_turn() {
    let mut t = setup(vec![text("سلام.")]).await;
    fund(&t, 100_000).await;
    t.deps = t
        .deps
        .clone()
        .with_config_prices(Some(ground_core::wallet::PriceList {
            min_charge_rial: 50,
            ..ground_core::wallet::PriceList::default()
        }));
    run_turn(&t.deps, &t.agent, None, "سلام").await.unwrap();
    let s = ground_core::wallet::status(&t.pool).await.unwrap();
    assert_eq!(s.balance_rial, 99_950);
}
