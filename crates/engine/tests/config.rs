use chrono::{DateTime, TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::clock::Clock;
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_engine::schema;
use karb_engine::{ConfigError, ConfigStore, NewRun, RunStore, StepDef, WorkflowDef, load_dir};
use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct FixedClock(DateTime<Utc>);

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/config")
}

/// Copy the fixture into a temp dir so a test can edit it.
fn copy_fixture() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    fn cp(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for e in std::fs::read_dir(from).unwrap() {
            let e = e.unwrap();
            let dst = to.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                cp(&e.path(), &dst);
            } else {
                std::fs::copy(e.path(), dst).unwrap();
            }
        }
    }
    cp(&fixture(), tmp.path());
    tmp
}

fn clock() -> Arc<FixedClock> {
    Arc::new(FixedClock(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    ))
}

#[test]
fn loads_fixture_and_hash_is_stable() {
    let (cfg, h1) = load_dir(&fixture()).unwrap();
    let (_, h2) = load_dir(&fixture()).unwrap();
    assert_eq!(h1, h2);
    assert_eq!(h1.as_str().len(), 64);
    assert_eq!(cfg.agents.len(), 2);
    assert_eq!(cfg.agents["drafter"].node, "hub");
    assert_eq!(cfg.budgets.per_run_usd, 0.3);
    // omitted keys take the documented defaults
    assert_eq!(cfg.budgets.per_role_day_usd, 2.0);
    assert_eq!(cfg.budgets.alert_percents, vec![50, 80, 100]);
    assert_eq!(cfg.budgets.run_lease_secs, 60);
    assert_eq!(cfg.budgets.approval_ttl_hours, 24);
    assert_eq!(
        cfg.routing.classes["writer"]["hub"],
        vec!["avalai", "local"]
    );
}

#[test]
fn hash_changes_when_any_file_changes() {
    let tmp = copy_fixture();
    let (_, before) = load_dir(tmp.path()).unwrap();
    let p = tmp.path().join("budgets.toml");
    let mut s = std::fs::read_to_string(&p).unwrap();
    s.push_str("max_turns = 31\n");
    std::fs::write(&p, s).unwrap();
    let (cfg, after) = load_dir(tmp.path()).unwrap();
    assert_eq!(cfg.budgets.max_turns, 31);
    assert_ne!(before, after);
}

#[test]
fn unknown_field_is_rejected_without_quoting_value() {
    let tmp = copy_fixture();
    let p = tmp.path().join("budgets.toml");
    let mut s = std::fs::read_to_string(&p).unwrap();
    s.push_str("api_token = \"sk-live-SECRET-1234\"\n");
    std::fs::write(&p, s).unwrap();
    let err = load_dir(tmp.path()).unwrap_err();
    let text = format!("{err} / {err:?}");
    assert!(!text.contains("SECRET"), "{text}");
    assert!(text.contains("budgets.toml"), "{text}");
    assert!(text.contains("api_token"), "{text}");

    // a type error on a known key must not quote the value either
    std::fs::write(&p, "max_turns = \"sk-live-SECRET-1234\"\n").unwrap();
    let text = format!("{:?}", load_dir(tmp.path()).unwrap_err());
    assert!(!text.contains("SECRET"), "{text}");
    assert!(text.contains("max_turns"), "{text}");
}

#[test]
fn rule_of_two_violation_rejected() {
    let tmp = copy_fixture();
    let p = tmp.path().join("agents/drafter.toml");
    let s = std::fs::read_to_string(&p)
        .unwrap()
        .replace("reads_untrusted = false", "reads_untrusted = true");
    std::fs::write(&p, s).unwrap();
    match load_dir(tmp.path()).unwrap_err() {
        ConfigError::RuleOfTwo { role } => assert_eq!(role, "drafter"),
        e => panic!("wrong error: {e}"),
    }
}

#[test]
fn untiered_tool_rejected() {
    let tmp = copy_fixture();
    let p = tmp.path().join("agents/researcher.toml");
    let s = std::fs::read_to_string(&p)
        .unwrap()
        .replace("[\"read_kb\"]", "[\"read_kb\", \"mystery\"]");
    std::fs::write(&p, s).unwrap();
    match load_dir(tmp.path()).unwrap_err() {
        ConfigError::UntieredTool { role, tool } => {
            assert_eq!(role, "researcher");
            assert_eq!(tool, "mystery");
        }
        e => panic!("wrong error: {e}"),
    }
}

#[test]
fn duplicate_role_rejected() {
    let tmp = copy_fixture();
    std::fs::copy(
        tmp.path().join("agents/drafter.toml"),
        tmp.path().join("agents/drafter2.toml"),
    )
    .unwrap();
    assert!(matches!(
        load_dir(tmp.path()).unwrap_err(),
        ConfigError::DuplicateRole { .. }
    ));
}

#[tokio::test]
async fn running_run_keeps_its_pinned_config() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    schema::setup(&pool).await.unwrap();
    let clock = clock();
    let configs = ConfigStore::new(pool.clone(), clock.clone());
    let runs = RunStore::new(pool.clone(), clock.clone());
    let ctx = Ctx {
        lang: None,
        actor: Actor::system(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    };

    let (a, hash_a) = load_dir(&fixture()).unwrap();
    configs.pin(&hash_a, &a).await.unwrap();
    let id = runs
        .create(
            &ctx,
            NewRun {
                role: "drafter".into(),
                pack: "p".into(),
                config_hash: hash_a.as_str().to_string(),
                code_version: "v".into(),
                input: json!({}),
                max_turns: 30,
                budget_usd_micros: 300_000,
            },
        )
        .await
        .unwrap();

    // B arrives after the run started.
    let tmp = copy_fixture();
    let p = tmp.path().join("budgets.toml");
    let mut s = std::fs::read_to_string(&p).unwrap();
    s.push_str("max_turns = 99\n");
    std::fs::write(&p, s).unwrap();
    let (b, hash_b) = load_dir(tmp.path()).unwrap();
    configs.pin(&hash_b, &b).await.unwrap();
    configs.pin(&hash_b, &a).await.unwrap(); // first write wins

    let row = runs.get(&id).await.unwrap().unwrap();
    let pinned = ConfigStore::get(&configs, &karb_engine::ConfigHash(row.config_hash))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(pinned, a);
    assert_eq!(pinned.budgets.max_turns, 30);
    assert_eq!(configs.get(&hash_b).await.unwrap().unwrap(), b);
}

#[test]
fn stray_files_are_ignored_by_loader_and_hash() {
    let (_, clean) = load_dir(&fixture()).unwrap();
    let tmp = copy_fixture();
    std::fs::write(tmp.path().join(".DS_Store"), [0xff, 0xfe, 0x00, 0x80]).unwrap();
    std::fs::write(tmp.path().join("agents/.hidden.toml"), "not toml {{").unwrap();
    std::fs::write(tmp.path().join("agents/foo.toml.bak"), "role = 'x'").unwrap();
    std::fs::write(tmp.path().join("agents/.foo.toml.swp"), [0xff, 0xfe]).unwrap();
    std::fs::create_dir(tmp.path().join(".git")).unwrap();
    std::fs::write(tmp.path().join(".git/HEAD"), [0xff, 0xfe]).unwrap();
    std::fs::write(tmp.path().join("README"), [0xff, 0xfe]).unwrap();
    let (cfg, h) = load_dir(tmp.path()).unwrap();
    assert_eq!(h, clean);
    assert_eq!(cfg.agents.len(), 2);
}

#[test]
fn zero_run_lease_is_rejected() {
    let tmp = copy_fixture();
    let p = tmp.path().join("budgets.toml");
    let mut s = std::fs::read_to_string(&p).unwrap();
    s.push_str("run_lease_secs = 0\n");
    std::fs::write(&p, s).unwrap();
    match load_dir(tmp.path()).unwrap_err() {
        ConfigError::Zero { file, key } => {
            assert_eq!(file, "budgets.toml");
            assert_eq!(key, "run_lease_secs");
        }
        e => panic!("wrong error: {e}"),
    }
}

#[test]
fn zero_approval_ttl_is_rejected() {
    let tmp = copy_fixture();
    let p = tmp.path().join("budgets.toml");
    let mut s = std::fs::read_to_string(&p).unwrap();
    s.push_str("approval_ttl_hours = 0\n");
    std::fs::write(&p, s).unwrap();
    match load_dir(tmp.path()).unwrap_err() {
        ConfigError::Zero { file, key } => {
            assert_eq!(file, "budgets.toml");
            assert_eq!(key, "approval_ttl_hours");
        }
        e => panic!("wrong error: {e}"),
    }
}

#[test]
fn agent_file_missing_a_data_flag_is_rejected() {
    for flag in ["reads_untrusted", "reads_sensitive"] {
        let tmp = copy_fixture();
        let p = tmp.path().join("agents/drafter.toml");
        let s: String = std::fs::read_to_string(&p)
            .unwrap()
            .lines()
            .filter(|l| !l.starts_with(flag))
            .map(|l| format!("{l}\n"))
            .collect();
        std::fs::write(&p, s).unwrap();
        let err = load_dir(tmp.path()).unwrap_err();
        let text = format!("{err} / {err:?}");
        assert!(text.contains("agents/drafter.toml"), "{text}");
        assert!(text.contains(flag), "{text}");
        // names the file and the field, quotes no value
        for value in ["writer", "draft-post", "read_kb", "hub"] {
            assert!(!text.contains(value), "{text}");
        }
    }
}

#[test]
fn r3_tool_missing_from_outbound_list_still_counts_as_outbound() {
    let tmp = copy_fixture();
    std::fs::write(
        tmp.path().join("policy.toml"),
        "outbound_tools = []\n[tiers]\nread_kb = \"R0\"\nsend_message = \"R3\"\n",
    )
    .unwrap();
    let p = tmp.path().join("agents/drafter.toml");
    let s = std::fs::read_to_string(&p)
        .unwrap()
        .replace("reads_untrusted = false", "reads_untrusted = true");
    std::fs::write(&p, s).unwrap();
    match load_dir(tmp.path()).unwrap_err() {
        ConfigError::RuleOfTwo { role } => assert_eq!(role, "drafter"),
        e => panic!("wrong error: {e}"),
    }
}

#[test]
fn outbound_tool_without_a_tier_is_rejected() {
    let tmp = copy_fixture();
    std::fs::write(
        tmp.path().join("policy.toml"),
        "outbound_tools = [\"send_message\", \"send_mesage\"]\n\
         [tiers]\nread_kb = \"R0\"\nsend_message = \"R3\"\n",
    )
    .unwrap();
    let err = load_dir(tmp.path()).unwrap_err();
    let text = format!("{err}");
    assert!(text.contains("policy.toml"), "{text}");
    assert!(text.contains("`send_mesage`"), "{text}");
}

/// The fixture with `drafter` reading untrusted and sensitive data, and the
/// given policy file.
fn drafter_reads_both(policy: &str) -> tempfile::TempDir {
    let tmp = copy_fixture();
    std::fs::write(tmp.path().join("policy.toml"), policy).unwrap();
    let p = tmp.path().join("agents/drafter.toml");
    let s = std::fs::read_to_string(&p)
        .unwrap()
        .replace("reads_untrusted = false", "reads_untrusted = true");
    std::fs::write(&p, s).unwrap();
    tmp
}

#[test]
fn a_role_reading_untrusted_and_sensitive_may_hold_an_internal_write() {
    let tmp = drafter_reads_both(
        "internal_writes = [\"send_message\"]\n[tiers]\nread_kb = \"R0\"\nsend_message = \"R3\"\n",
    );
    let (cfg, _) = load_dir(tmp.path()).unwrap();
    assert!(cfg.policy.internal_writes.contains("send_message"));
}

#[test]
fn an_r3_tool_that_is_not_listed_still_counts_as_outbound() {
    let tmp = drafter_reads_both(
        "internal_writes = [\"read_kb\"]\n[tiers]\nread_kb = \"R0\"\nsend_message = \"R3\"\n",
    );
    assert!(matches!(
        load_dir(tmp.path()).unwrap_err(),
        ConfigError::RuleOfTwo { role } if role == "drafter"
    ));
}

#[test]
fn a_tool_cannot_be_both_outbound_and_internal() {
    let tmp = drafter_reads_both(
        "outbound_tools = [\"send_message\"]\ninternal_writes = [\"send_message\"]\n\
         [tiers]\nread_kb = \"R0\"\nsend_message = \"R3\"\n",
    );
    assert!(matches!(
        load_dir(tmp.path()).unwrap_err(),
        ConfigError::OutboundAndInternal { tool } if tool == "send_message"
    ));
}

#[test]
fn an_internal_write_needs_a_tier() {
    let tmp = drafter_reads_both(
        "internal_writes = [\"file_note\"]\n[tiers]\nread_kb = \"R0\"\nsend_message = \"R3\"\n",
    );
    assert!(matches!(
        load_dir(tmp.path()).unwrap_err(),
        ConfigError::UntieredInternalWrite { tool, .. } if tool == "file_note"
    ));
}

#[test]
fn a_policy_file_without_the_list_still_loads() {
    let (cfg, _) = load_dir(&fixture()).unwrap();
    assert!(cfg.policy.internal_writes.is_empty());
    assert!(cfg.workflows.is_empty() && cfg.prompts.is_empty());
}

const RULE: &str = r#"name = "follow_up"
role = "drafter"
pack = "leads"
max_turns = 2
budget_usd = 0.05

[[steps]]
kind = "command"
command = "read_kb"
input = { lead = "{{input.lead_id}}", depth = 2 }
stop_unless = "/due"

[[steps]]
kind = "model"
prompt = "follow_up"
"#;

fn with_workflow(text: &str) -> tempfile::TempDir {
    let tmp = copy_fixture();
    std::fs::create_dir_all(tmp.path().join("workflows")).unwrap();
    std::fs::create_dir_all(tmp.path().join("prompts")).unwrap();
    std::fs::write(tmp.path().join("workflows/follow_up.toml"), text).unwrap();
    std::fs::write(
        tmp.path().join("prompts/follow_up.toml"),
        "text = \"Draft one short follow-up.\"\n",
    )
    .unwrap();
    tmp
}

#[test]
fn a_workflow_file_loads_into_the_config() {
    use karb_engine::StepDef;
    let tmp = with_workflow(RULE);
    let (cfg, _) = load_dir(tmp.path()).unwrap();
    let w = &cfg.workflows["follow_up"];
    assert_eq!((w.role.as_str(), w.max_turns), ("drafter", 2));
    assert_eq!(
        w.steps,
        [
            StepDef::Command {
                command: "read_kb".into(),
                input: json!({"lead": "{{input.lead_id}}", "depth": 2}),
                stop_unless: Some("/due".into()),
            },
            StepDef::Model {
                prompt: "follow_up".into(),
                tools: None,
            },
        ]
    );
    assert_eq!(cfg.prompts["follow_up"], "Draft one short follow-up.");
    assert_eq!(w.input_keys(), ["lead_id"]);
    // Only a string that is exactly one placeholder is filled.
    let fixed = w.fixed_steps(&json!({"lead_id": "L1"})).unwrap();
    assert_eq!(fixed.len(), 1);
    assert_eq!(fixed[0].input, json!({"lead": "L1", "depth": 2}));
    assert!(w.fixed_steps(&json!({})).is_none());
}

#[test]
fn the_folder_hash_changes_when_a_workflow_or_a_prompt_changes() {
    let tmp = with_workflow(RULE);
    let (_, before) = load_dir(tmp.path()).unwrap();
    std::fs::write(
        tmp.path().join("workflows/follow_up.toml"),
        RULE.replace("max_turns = 2", "max_turns = 3"),
    )
    .unwrap();
    let (_, after) = load_dir(tmp.path()).unwrap();
    assert_ne!(before, after);
    std::fs::write(
        tmp.path().join("prompts/follow_up.toml"),
        "text = \"Another prompt.\"\n",
    )
    .unwrap();
    assert_ne!(after, load_dir(tmp.path()).unwrap().1);
}

#[test]
fn each_bad_workflow_names_its_problem_and_quotes_nothing() {
    let rule_only = RULE
        .split("[[steps]]\nkind = \"model\"")
        .next()
        .unwrap()
        .to_owned();
    let cases: Vec<(&str, String)> = vec![
        (
            "name",
            RULE.replace("\"follow_up\"\nrole", "\"other\"\nrole"),
        ),
        (
            "unknown_role",
            RULE.replace("\"drafter\"", "\"ghost-role\""),
        ),
        (
            "command_not_in_role",
            RULE.replace("\"read_kb\"", "\"wire_money\""),
        ),
        (
            "placeholder",
            RULE.replace("{{input.lead_id}}", "id {{input.lead_id}}"),
        ),
        (
            "placeholder",
            RULE.replace("{{input.lead_id}}", "{{secret}}"),
        ),
        ("pointer", RULE.replace("\"/due\"", "\"due\"")),
        (
            "empty",
            "name = \"follow_up\"\nrole = \"drafter\"\npack = \"leads\"\nsteps = []\n".into(),
        ),
        (
            "model_step",
            format!("{RULE}\n[[steps]]\nkind = \"command\"\ncommand = \"read_kb\"\n"),
        ),
        (
            "model_tool_not_in_role",
            RULE.replace(
                "prompt = \"follow_up\"",
                "prompt = \"follow_up\"\ntools = [\"wire_money\"]",
            ),
        ),
        (
            "unknown_prompt",
            RULE.replace("prompt = \"follow_up\"", "prompt = \"missing\""),
        ),
        ("turns", RULE.replace("max_turns = 2", "max_turns = 0")),
        (
            "budget",
            RULE.replace("budget_usd = 0.05", "budget_usd = 0.0"),
        ),
        (
            "budget",
            RULE.replace("budget_usd = 0.05", "budget_usd = 9.0"),
        ),
        // More than the role allows, though the site would allow it.
        (
            "budget",
            RULE.replace("budget_usd = 0.05", "budget_usd = 0.25"),
        ),
        ("turns", RULE.replace("max_turns = 2", "max_turns = 25")),
        (
            "budget",
            rule_only.replace("budget_usd = 0.05", "budget_usd = -1.0"),
        ),
    ];
    for (want, text) in cases {
        let tmp = with_workflow(&text);
        let err = load_dir(tmp.path()).unwrap_err();
        match &err {
            ConfigError::Workflow { file, problem } => {
                assert_eq!(*problem, want);
                assert_eq!(file, "workflows/follow_up.toml");
            }
            other => panic!("{want}: {other:?}"),
        }
        let shown = err.to_string();
        for value in ["ghost-role", "wire_money", "secret", "missing", "leads"] {
            assert!(!shown.contains(value), "{shown}");
        }
    }
    // A rule needs no turns and no budget.
    let tmp = with_workflow(
        &rule_only
            .replace("max_turns = 2\n", "")
            .replace("budget_usd = 0.05\n", ""),
    );
    let (cfg, _) = load_dir(tmp.path()).unwrap();
    assert_eq!(cfg.workflows["follow_up"].prompt(), None);
}

#[tokio::test]
async fn a_config_pinned_before_workflows_existed_still_reads() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    schema::setup(&pool).await.unwrap();
    let (cfg, _) = load_dir(&fixture()).unwrap();
    let mut body = serde_json::to_value(&cfg).unwrap();
    let old = body.as_object_mut().unwrap();
    old.remove("workflows");
    old.remove("prompts");
    old["policy"]
        .as_object_mut()
        .unwrap()
        .remove("internal_writes");
    sqlx::query("INSERT INTO engine_config_version (hash, body, loaded_at) VALUES ('old', ?, 'x')")
        .bind(body.to_string())
        .execute(&pool)
        .await
        .unwrap();
    let read = ConfigStore::new(pool, clock())
        .get(&karb_engine::ConfigHash("old".into()))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read, cfg);
}

/// The model step's tools: the ones it names, else the role's that no fixed
/// step uses. An empty list offers none.
#[test]
fn the_model_step_names_its_tools_or_takes_the_rest() {
    let workflow = |tools: Option<Vec<String>>| WorkflowDef {
        name: "w".into(),
        role: "r".into(),
        pack: "p".into(),
        max_turns: 2,
        budget_usd: 0.1,
        approval_ttl_hours: None,
        steps: vec![
            StepDef::Command {
                command: "look".into(),
                input: json!({}),
                stop_unless: None,
            },
            StepDef::Model {
                prompt: "draft".into(),
                tools,
            },
        ],
    };
    let role = ["look".to_owned(), "file".to_owned()];
    assert_eq!(workflow(None).model_tools(&role), ["file"]);
    assert_eq!(
        workflow(Some(vec!["look".into()])).model_tools(&role),
        ["look"]
    );
    assert!(workflow(Some(Vec::new())).model_tools(&role).is_empty());
}
