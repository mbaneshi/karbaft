//! Every dashboard screen a module names, for a waiting count or a missing
//! step, is one the dashboard has. The kernel cannot know the dashboard.

use karb_core::capability::Capabilities;
use karb_core::config::Config;
use karb_core::module::{Module, ModuleBuilder};
use karb_core::sdk::{Missing, WaitingCount, WaitingCounts, Waits};
use karb_core::site::SiteModule;
use karb_server::app::{build_app, build_app_with};
use std::path::Path;

/// Whether this build carries a module that counts what waits.
const COUNTS_BUILT: bool = cfg!(any(
    feature = "leads",
    feature = "appointments",
    feature = "shop",
    feature = "work"
));

/// How many screens an empty site must name: five with every default module;
/// a smaller build names one at least for each such module it has.
fn least() -> usize {
    let built = [
        cfg!(feature = "leads"),
        cfg!(feature = "appointments"),
        cfg!(feature = "shop"),
        cfg!(feature = "licenses"),
        cfg!(feature = "journeys"),
        cfg!(feature = "work"),
    ];
    built.iter().filter(|on| **on).count().min(5)
}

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
    assert!(
        named.len() >= least(),
        "hardly any screen was asked: {named:?}"
    );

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
    fn rights(&self) -> &[&'static str] {
        &["laed:read"]
    }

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

/// What the program logged, for the tests that read it.
#[derive(Clone, Default)]
struct Logs(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Logs {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Logs {
    type Writer = Logs;
    fn make_writer(&'a self) -> Logs {
        self.clone()
    }
}

impl Logs {
    fn listen(&self) -> tracing::subscriber::DefaultGuard {
        let sub = tracing_subscriber::fmt()
            .with_writer(self.clone())
            .with_ansi(false)
            .finish();
        tracing::subscriber::set_default(sub)
    }
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

fn line(href: &'static str, read: &'static str) -> WaitingCount {
    WaitingCount {
        count: 1,
        late: 0,
        oldest: None,
        noun: "mistyped.new",
        short: "mistyped.new",
        late_word: "",
        optional: false,
        href,
        read,
    }
}

/// A right that exists in this build.
const REAL: &str = if cfg!(feature = "leads") {
    "lead:read"
} else {
    "page:read"
};

/// Declares one right; one of its two lines names another.
struct Strays;

struct StraysCount;

#[async_trait::async_trait]
impl WaitingCounts for StraysCount {
    fn rights(&self) -> &[&'static str] {
        &[REAL]
    }

    async fn counts(&self, _day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        Ok(vec![
            line("admin/e/lead", REAL),
            line("admin/e/lead", "laed:read"),
        ])
    }
}

impl Module for Strays {
    fn manifest(&self) -> &'static str {
        "id = \"strays\"\nversion = \"0.1.0\"\nlabel = \"strays\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.waiting(|_db| Waits::counts(StraysCount));
    }
}

#[tokio::test(flavor = "current_thread")]
async fn one_wrong_line_takes_away_only_itself() {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule), Box::new(Strays)];
    modules.extend(karb_modules::all());
    let (_app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let logs = Logs::default();
    let _guard = logs.listen();
    let mut said = std::collections::BTreeMap::new();
    for (module, counts) in state.modules.waiting_counts() {
        said.insert(module, counts.counts("2026-12-28").await.unwrap());
    }
    let strays = said.remove("strays").expect("the wrong module is asked");
    assert_eq!(strays.len(), 1, "its other line stays");
    assert_eq!(strays[0].read, REAL);
    assert!(!COUNTS_BUILT || !said.is_empty());
    assert!(said.values().all(|lines| !lines.is_empty()));
    let text = logs.text();
    assert!(
        text.contains("ERROR") && text.contains("module=strays") && text.contains("laed:read"),
        "{text}"
    );
}

/// A wrong right in a module of this program is red here, not at an owner.
/// Every one of them says its line on an empty store, so each is read.
#[tokio::test(flavor = "current_thread")]
async fn every_built_in_count_uses_only_the_rights_it_declares() {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (_app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    let logs = Logs::default();
    let _guard = logs.listen();
    let counted = state.modules.waiting_counts();
    assert!(!COUNTS_BUILT || !counted.is_empty());
    for (module, counts) in counted {
        let lines = counts.counts("2026-12-28").await.unwrap();
        assert!(
            !lines.is_empty(),
            "{module} says no line: nothing is checked"
        );
    }
    assert!(!logs.text().contains("undeclared right"), "{}", logs.text());
}
