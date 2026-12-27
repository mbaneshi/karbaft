//! The file library on the real server state: a workflow step can call the
//! search, and a deleted file's description goes with it. Every name is
//! invented.

use karb_core::auth::{self, Actor};
use karb_core::capability::{AiProvider, AiUsage, Capabilities, FakeAi};
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_core::storage::{Kind, Scope};
use karb_engine::gateway::Jitter;
use karb_engine::{
    ApprovalStore, BudgetGuard, ConfigStore, Control, CostModel, EngineDeps, FakeAlertSink,
    Gateway, GuardLimits, Guarded, Journal, RunStore, Runner, load_dir,
};
use karb_server::app::{AppState, build_state};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

const FILES: [(&str, &str); 6] = [
    ("budgets.toml", ""),
    ("routing.toml", "[classes.writer]\nhub = [\"fake\"]\n"),
    (
        "nodes.toml",
        "this_node = \"hub\"\n[roles]\nhub = [\"librarian\"]\n",
    ),
    ("policy.toml", "[tiers]\n\"assets.search\" = \"R0\"\n"),
    (
        "agents/librarian.toml",
        "role = \"librarian\"\nmodel_class = \"writer\"\nnode = \"hub\"\n\
         tools = [\"assets.search\"]\nmax_turns = 1\nper_run_usd = 0.05\n\
         reads_untrusted = true\nreads_sensitive = false\n",
    ),
    (
        "workflows/find_files.toml",
        "name = \"find_files\"\nrole = \"librarian\"\npack = \"site\"\n\
         max_turns = 0\nbudget_usd = 0.0\n[[steps]]\nkind = \"command\"\n\
         command = \"assets.search\"\ninput = { query = \"{{input.word}}\" }\n",
    ),
];

struct Free;

impl CostModel for Free {
    fn estimate(&self) -> i64 {
        0
    }
    fn charge(&self, _: Option<&AiUsage>) -> (i64, Option<i64>) {
        (0, None)
    }
}

async fn run(state: &AppState, ctx: &Ctx, name: &str, input: Value) -> Value {
    state
        .commands
        .run(ctx, name, input)
        .await
        .unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// A booted site with the workflow above and a signed-up owner.
async fn site(dir: &std::path::Path) -> (AppState, Ctx) {
    let engine = dir.join("engine");
    for (name, text) in FILES {
        let path = engine.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let state = build_state(Config::minimal(dir), modules, Capabilities::default())
        .await
        .unwrap();
    // Made at run time; nothing signs in with it.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let pw = format!("pw-{}-{now}", std::process::id());
    let owner = auth::create_user(&state.pool, "owner", &pw, "admin")
        .await
        .unwrap();
    (state, Ctx::system(owner))
}

#[tokio::test]
async fn a_workflow_step_searches_the_files_with_the_owners_rights() {
    let dir = tempfile::tempdir().unwrap();
    let (state, owner) = site(dir.path()).await;
    let files = json!({"files": [{"object_id": "obj-1", "filename": "lakeview.jpg",
        "content_type": "image/jpeg"}]});
    run(&state, &owner, "assets.ensure", files).await;
    let on = json!({"name": "find_files", "on": true});
    run(&state, &owner, "engine.workflow.set", on).await;
    let mut job = Ctx::system(Actor::job(&["engine:run"]));
    job.cause = Some("once:test".into());
    let input = json!({"workflow": "find_files", "input": {"word": "lakeview"}, "key": "k"});
    let started = run(&state, &job, "engine.run.start", input).await;
    assert_eq!(started["started"], true, "{started}");

    let (cfg, _) = load_dir(&dir.path().join("engine")).unwrap();
    let (pool, clock) = (state.pool.clone(), state.clock.clone());
    let sink = Arc::new(FakeAlertSink::default());
    let jitter: Jitter = Arc::new(|_| std::time::Duration::ZERO);
    let ai: Arc<dyn AiProvider> = Arc::new(Guarded::new(
        Arc::new(FakeAi::default()),
        clock.clone(),
        sink.clone(),
        jitter,
        GuardLimits::from(&cfg.budgets),
    ));
    let journal = Journal::new(pool.clone(), clock.clone());
    let runner = Runner::new(EngineDeps {
        runs: RunStore::new(pool.clone(), clock.clone()),
        journal: journal.clone(),
        approvals: ApprovalStore::new(state.proposals.clone(), pool.clone()),
        budgets: BudgetGuard::new(
            pool.clone(),
            clock.clone(),
            cfg.budgets.clone(),
            sink.clone(),
        ),
        control: Control::new(pool.clone(), clock.clone()),
        gateway: Arc::new(Gateway::new(
            cfg.routing.clone(),
            &cfg.nodes.this_node,
            BTreeMap::from([("fake".to_owned(), ai)]),
        )),
        commands: state.commands.clone(),
        configs: ConfigStore::new(pool.clone(), clock.clone()),
        owner: Actor::system(),
        clock,
        ids: state.ids.clone(),
        sink,
        pool: pool.clone(),
        cost: Arc::new(Free),
        gate: state.agent.gate.clone(),
    });
    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    let id = karb_engine::RunId(started["run_id"].as_str().unwrap().to_owned());
    let steps = journal.steps(&id).await.unwrap();
    let out = serde_json::to_string(&steps[0].output).unwrap();
    assert!(out.contains("obj-1"), "{out}");
}

#[tokio::test]
async fn a_deleted_files_description_goes_with_it() {
    let dir = tempfile::tempdir().unwrap();
    let (state, owner) = site(dir.path()).await;
    let job = Ctx::system(Actor::job(&["subscription:system"]));
    // The first pass of the scan only takes its bearings.
    run(&state, &job, "subscription.scan", json!({})).await;

    let file = state
        .files
        .storage
        .put_small(
            &owner,
            "site",
            Kind::File,
            "invented.txt",
            "text/plain",
            b"invented".to_vec(),
        )
        .await
        .unwrap();
    let files = json!({"files": [{"object_id": file.id, "filename": "invented.txt"}]});
    run(&state, &owner, "assets.ensure", files).await;
    state
        .files
        .storage
        .delete(&owner, &file.id, Scope::All)
        .await
        .unwrap();
    run(&state, &job, "subscription.scan", json!({})).await;
    while state.jobs.run_due().await.unwrap() > 0 {}

    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM assets_assets_asset")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}
