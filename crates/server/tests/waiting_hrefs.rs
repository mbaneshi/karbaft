//! Every dashboard screen a module names, for a waiting count or a missing
//! step, is one the dashboard has. The kernel cannot know the dashboard.

use karb_core::capability::Capabilities;
use karb_core::config::Config;
use karb_core::module::{Module, ModuleBuilder};
use karb_core::sdk::{Missing, WaitingCount, WaitingCounts, Waits};
use karb_core::site::SiteModule;
use karb_server::app::{build_app, build_app_with};
use std::path::Path;

#[tokio::test]
async fn every_screen_a_module_names_is_one_the_dashboard_has() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let mut named = Vec::new();
    for (module, counts) in state.modules.waiting_counts() {
        for line in counts.counts("2026-12-28").await.unwrap() {
            named.push((module.clone(), line.href));
        }
    }
    for (module, readiness) in state.modules.readiness() {
        if let Missing::Step(path) = readiness.missing().await.unwrap() {
            named.push((module, path));
        }
    }
    assert!(named.len() >= 5, "hardly any screen was asked: {named:?}");

    let list = state.modules.list();
    let types: Vec<&str> = list
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["entities"].as_array().unwrap())
        .filter_map(|e| e["type"].as_str())
        .collect();
    let routes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/dashboard/src/routes");
    for (module, href) in named {
        let path = href.split('?').next().unwrap();
        let path = path.trim_start_matches('/');
        let path = path.strip_prefix("admin/").unwrap_or(path);
        let has = match path.strip_prefix("e/") {
            Some(type_) => types.contains(&type_),
            None => routes.join(path).join("+page.svelte").is_file(),
        };
        assert!(
            has,
            "module {module} names {href:?}, and the dashboard has no such screen"
        );
    }
}

/// A module whose count is for a right nobody can hold.
struct Mistyped;

struct MistypedCount;

#[async_trait::async_trait]
impl WaitingCounts for MistypedCount {
    async fn counts(&self, _day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        Ok(vec![WaitingCount {
            count: 0,
            late: 0,
            oldest: None,
            noun: "mistyped.new",
            short: "mistyped.new",
            late_word: "",
            optional: false,
            href: "admin/e/lead",
            read: "laed:read",
        }])
    }
}

impl Module for Mistyped {
    fn manifest(&self) -> &'static str {
        "id = \"mistyped\"\nversion = \"0.1.0\"\nlabel = \"mistyped\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.waiting(|_db| Waits::counts(MistypedCount));
    }
}

#[tokio::test]
async fn the_server_does_not_start_with_a_right_that_does_not_exist() {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule), Box::new(Mistyped)];
    let started = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await;
    let e = format!("{:#}", started.err().expect("the server must not start"));
    assert!(
        e.contains("module mistyped:") && e.contains("\"laed:read\""),
        "{e}"
    );
}
