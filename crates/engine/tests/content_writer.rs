//! The content writer's engine files (`crates/modules/content/engine/`)
//! load as a site would hold them, and keep their promises: published rows
//! only, one filing command for the model, a person for every draft.
//!
//! The commands they name are not all in the server yet, so the registry
//! here is a table of their names and autonomy.

use karb_core::command::Autonomy;
use karb_engine::{EngineConfig, RiskTier, StepDef, check_against_registry, load_dir};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const FILE_IT: &str = "content.post.publish_new";

fn shipped() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../modules/content/engine")
}

fn copy_toml(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let (path, name) = (entry.path(), entry.file_name());
        if path.is_dir() {
            copy_toml(&path, &to.join(name));
        } else if path.extension().is_some_and(|e| e == "toml") {
            std::fs::copy(&path, to.join(name)).unwrap();
        }
    }
}

/// The shipped files as they are, and the three files every site has of its
/// own.
fn config() -> EngineConfig {
    let tmp = tempfile::tempdir().unwrap();
    copy_toml(&shipped(), tmp.path());
    for (name, text) in [
        ("budgets.toml", ""),
        ("routing.toml", "[classes.writer]\nhub = [\"fake\"]\n"),
        (
            "nodes.toml",
            "this_node = \"hub\"\n[roles]\nhub = [\"content_writer\"]\n",
        ),
    ] {
        std::fs::write(tmp.path().join(name), text).unwrap();
    }
    load_dir(tmp.path()).unwrap().0
}

#[test]
fn the_files_load_and_match_the_commands_autonomy() {
    let cfg = config();
    let autonomy: BTreeMap<String, Autonomy> = cfg.agents["content_writer"]
        .tools
        .iter()
        .map(|t| {
            let a = if t == FILE_IT {
                Autonomy::Ask
            } else {
                Autonomy::Auto
            };
            (t.clone(), a)
        })
        .collect();
    check_against_registry(&cfg, &autonomy).unwrap();
}

#[test]
fn the_role_files_drafts_and_writes_nothing_else() {
    let cfg = config();
    let role = &cfg.agents["content_writer"];
    assert_eq!(
        role.tools,
        [
            "content.draft.brief",
            "shop_product.find",
            "service.find",
            "faq_item.find",
            FILE_IT,
        ]
    );
    assert!(!role.reads_sensitive);
    assert_eq!(cfg.policy.tiers[FILE_IT], RiskTier::R3);
    assert!(cfg.policy.internal_writes.is_empty());
}

#[test]
fn each_workflow_reads_public_rows_and_offers_the_model_one_tool() {
    let cfg = config();
    let tools = &cfg.agents["content_writer"].tools;
    assert_eq!(cfg.workflows.len(), 2);
    for (name, subject) in [
        ("content_post_product", "shop_product.find"),
        ("content_post_service", "service.find"),
    ] {
        let w = &cfg.workflows[name];
        assert_eq!(w.model_tools(tools), [FILE_IT], "{name}");
        assert_eq!(w.approval_ttl_hours, Some(7 * 24), "{name}");
        assert_eq!(w.input_keys(), ["request", "subject"], "{name}");
        let steps = w
            .fixed_steps(&json!({"request": "r1", "subject": "نام"}))
            .unwrap();
        let commands: Vec<&str> = steps.iter().map(|s| s.command.as_str()).collect();
        assert_eq!(
            commands,
            ["content.draft.brief", subject, "faq_item.find"],
            "{name}"
        );
        // The record type says which rows are public; no flag is named here.
        assert_eq!(steps[1].input["where"], json!({"name": "نام"}), "{name}");
        assert_eq!(steps[1].input["rows"], "public", "{name}");
        assert_eq!(
            steps[1].stop_unless.as_deref(),
            Some("/items/0/data/name"),
            "{name}"
        );
        assert_eq!(steps[2].input["rows"], "public", "{name}");
        assert!(matches!(w.steps.last(), Some(StepDef::Model { .. })));
    }
    assert!(cfg.prompts["content_post"].contains("content__post__publish_new"));
}
