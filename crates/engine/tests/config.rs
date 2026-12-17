use chrono::{DateTime, TimeZone, Utc};
use karb_core::auth::Actor;
use karb_core::clock::Clock;
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_engine::schema;
use karb_engine::{ConfigError, ConfigStore, NewRun, RunStore, load_dir};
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
