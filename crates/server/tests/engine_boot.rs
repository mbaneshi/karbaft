//! The agent engine at boot: its commands are always registered, and its
//! tick runs only when `<data_dir>/engine/` holds a valid config. A missing
//! or broken config never stops the server.

use karb_core::config::{AiConfig, Config};
use karb_server::app::{AppState, build_app};
use std::path::Path;

const ENGINE_COMMANDS: [&str; 9] = [
    "engine.approval.decide",
    "engine.approval.list",
    "engine.budget.raise_today",
    "engine.hold_outbox",
    "engine.pause_agents",
    "engine.pause_role",
    "engine.run.start",
    "engine.workflow.list",
    "engine.workflow.set",
];

fn write(dir: &Path, name: &str, text: &str) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn valid_engine_config(data_dir: &Path) {
    let dir = data_dir.join("engine");
    write(&dir, "budgets.toml", "per_run_usd = 0.3\n");
    write(
        &dir,
        "routing.toml",
        "[classes.writer]\nhub = [\"avalai\"]\n",
    );
    write(
        &dir,
        "nodes.toml",
        "this_node = \"hub\"\n[roles]\nhub = [\"drafter\"]\n",
    );
    write(
        &dir,
        "policy.toml",
        "[tiers]\n\"knowledge.search\" = \"R3\"\n",
    );
    write(
        &dir,
        "agents/drafter.toml",
        "role = \"drafter\"\nmodel_class = \"writer\"\ntools = [\"knowledge.search\"]\n\
         max_turns = 20\nper_run_usd = 0.2\nnode = \"hub\"\n\
         reads_untrusted = false\nreads_sensitive = false\n",
    );
}

async fn boot(data_dir: &Path) -> AppState {
    let (_app, state) = build_app(Config::minimal(data_dir)).await.unwrap();
    state
}

/// Boots with an AvalAI `[[ai]]` entry, so the balance runway watch has a
/// provider. Port 1 refuses at once: the test never reaches AvalAI.
async fn boot_with_avalai(data_dir: &Path) -> AppState {
    let mut config = Config::minimal(data_dir);
    config.ai = vec![AiConfig {
        id: "avalai".into(),
        api_base: "https://api.avalai.ir:1/v1".parse().unwrap(),
        model: "m".into(),
        token: None,
        timeout_secs: 1,
        local: false,
    }];
    let (_app, state) = build_app(config).await.unwrap();
    state
}

fn has_engine_commands(state: &AppState) -> bool {
    let list = state.commands.list();
    let names: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["name"].as_str())
        .collect();
    ENGINE_COMMANDS.iter().all(|n| names.contains(n))
}

async fn pinned_configs(state: &AppState) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM engine_config_version")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn boots_without_an_engine_config() {
    let dir = tempfile::tempdir().unwrap();
    let state = boot(dir.path()).await;
    assert!(has_engine_commands(&state));
    assert_eq!(pinned_configs(&state).await, 0);
    assert!(!state.tasks.is_started("engine-tick"));
}

#[tokio::test]
async fn boots_with_a_valid_engine_config_and_starts_the_tick() {
    let dir = tempfile::tempdir().unwrap();
    valid_engine_config(dir.path());
    let state = boot(dir.path()).await;
    assert!(has_engine_commands(&state));
    assert_eq!(pinned_configs(&state).await, 1);
    assert!(state.tasks.is_started("engine-tick"));
}

#[tokio::test]
async fn boots_with_a_broken_engine_config_and_leaves_the_engine_off() {
    let dir = tempfile::tempdir().unwrap();
    valid_engine_config(dir.path());
    write(
        &dir.path().join("engine"),
        "budgets.toml",
        "per_run_usd = \"not a number\"\n",
    );
    let state = boot(dir.path()).await;
    assert!(has_engine_commands(&state));
    assert_eq!(pinned_configs(&state).await, 0);
    assert!(!state.tasks.is_started("engine-tick"));
}

/// Rewrites the role's tool and tier, leaving the rest of the valid config.
fn use_tool(data_dir: &Path, tool: &str) {
    let dir = data_dir.join("engine");
    write(
        &dir,
        "policy.toml",
        &format!("[tiers]\n\"{tool}\" = \"R3\"\n"),
    );
    write(
        &dir,
        "agents/drafter.toml",
        &format!(
            "role = \"drafter\"\nmodel_class = \"writer\"\ntools = [\"{tool}\"]\n\
             max_turns = 20\nper_run_usd = 0.2\nnode = \"hub\"\n\
             reads_untrusted = false\nreads_sensitive = false\n"
        ),
    );
}

#[tokio::test]
async fn engine_naming_an_unregistered_tool_does_not_start() {
    let dir = tempfile::tempdir().unwrap();
    valid_engine_config(dir.path());
    use_tool(dir.path(), "no.such.command");
    let state = boot(dir.path()).await;
    assert!(has_engine_commands(&state));
    assert!(!state.tasks.is_started("engine-tick"));
}

#[tokio::test]
async fn engine_tiering_a_never_command_below_r4_does_not_start() {
    let dir = tempfile::tempdir().unwrap();
    valid_engine_config(dir.path());
    use_tool(dir.path(), "outbox.retry");
    let state = boot(dir.path()).await;
    assert!(has_engine_commands(&state));
    assert!(!state.tasks.is_started("engine-tick"));
}

/// #237: a config the registry refuses stops the engine tick, but not the
/// balance runway watch, so a config mistake cannot silence the alert.
#[tokio::test]
async fn balance_watch_runs_when_the_registry_refuses_the_engine_config() {
    let dir = tempfile::tempdir().unwrap();
    valid_engine_config(dir.path());
    use_tool(dir.path(), "no.such.command");
    let state = boot_with_avalai(dir.path()).await;
    assert!(!state.tasks.is_started("engine-tick"));
    assert!(state.tasks.is_started("balance-watch"));
}

#[tokio::test]
async fn balance_watch_runs_beside_a_started_engine() {
    let dir = tempfile::tempdir().unwrap();
    valid_engine_config(dir.path());
    let state = boot_with_avalai(dir.path()).await;
    assert!(state.tasks.is_started("engine-tick"));
    assert!(state.tasks.is_started("balance-watch"));
}

#[tokio::test]
async fn no_balance_watch_without_an_avalai_provider() {
    let dir = tempfile::tempdir().unwrap();
    valid_engine_config(dir.path());
    let state = boot(dir.path()).await;
    assert!(!state.tasks.is_started("balance-watch"));
}
