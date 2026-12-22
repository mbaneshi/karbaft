//! A cell's repository (#808, ADR 0808): the export, a repository read as a
//! pack, and an outside change that arrives as one changeset.
#![cfg(all(feature = "leads", feature = "appointments"))]

use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    ctx::Ctx,
    module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use karb_server::pack::{self, PackChange, PackVars};
use karb_server::repo::{self, Tree};
use serde_json::{Value, json};
use std::sync::Arc;

/// Every boot loads the process-wide piece library from its own database:
/// the tests of this file run one at a time.
static ONE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Site {
    state: AppState,
    admin: Ctx,
    _dir: tempfile::TempDir,
}

impl Site {
    async fn run(&self, command: &str, input: Value) -> Value {
        self.state
            .commands
            .run(&self.admin, command, input)
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"))
    }
}

/// A site with every module and nothing saved yet.
async fn empty_site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (_app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let secret = format!("p{}-{:x}", std::process::id(), dir.path().as_os_str().len());
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &secret, "admin")
            .await
            .unwrap(),
    );
    Site {
        state,
        admin,
        _dir: dir,
    }
}

/// A site with the built-in starter pack applied.
async fn seeded_site() -> Site {
    let site = empty_site().await;
    let p = pack::by_name("professional").unwrap();
    pack::apply(&site.state, &p, &PackVars::default(), false)
        .await
        .unwrap();
    site
}

fn file(tree: &Tree, path: &str) -> Value {
    serde_json::from_slice(
        tree.0
            .get(path)
            .unwrap_or_else(|| panic!("no {path} in {:?}", tree.0.keys().collect::<Vec<_>>())),
    )
    .unwrap()
}

fn set(tree: &mut Tree, path: &str, v: &Value) {
    tree.0.insert(path.into(), repo::canonical(v).unwrap());
}

/// The path of some exported page.
fn a_page(tree: &Tree) -> String {
    tree.0
        .keys()
        .find(|p| p.starts_with("pages/"))
        .expect("the starter pack has a page")
        .clone()
}

async fn proposed(site: &Site) -> usize {
    site.state
        .changesets
        .list(Some("proposed"))
        .await
        .unwrap()
        .len()
}

#[tokio::test]
async fn the_same_state_exports_the_same_bytes_and_a_second_write_changes_nothing() {
    let _one = ONE.lock().await;
    let site = seeded_site().await;
    let first = repo::export(&site.state).await.unwrap();
    let second = repo::export(&site.state).await.unwrap();
    assert_eq!(first, second);
    assert!(first.0.contains_key("cell.json") && first.0.contains_key("theme.json"));
    assert!(first.0.keys().any(|p| p.starts_with("pages/")));
    for (path, bytes) in &first.0 {
        let text = std::str::from_utf8(bytes).unwrap();
        assert!(text.ends_with('\n'), "{path}");
        let v: Value = serde_json::from_str(text).unwrap();
        assert_eq!(&repo::canonical(&v).unwrap(), bytes, "{path} is canonical");
    }

    let out = tempfile::tempdir().unwrap();
    let changed = repo::write(&first, out.path()).unwrap();
    assert_eq!(changed.written.len(), first.0.len());
    assert!(repo::write(&first, out.path()).unwrap().is_empty());
    assert_eq!(repo::read_tree(out.path()).unwrap(), first);
}

#[tokio::test]
async fn a_write_removes_what_the_tree_no_longer_has_and_keeps_dot_names() {
    let _one = ONE.lock().await;
    let site = seeded_site().await;
    let tree = repo::export(&site.state).await.unwrap();
    let out = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(out.path().join(".git")).unwrap();
    std::fs::write(out.path().join(".git/HEAD"), "ref").unwrap();
    std::fs::create_dir_all(out.path().join("pages")).unwrap();
    std::fs::write(out.path().join("pages/gone.json"), "{}\n").unwrap();
    let changed = repo::write(&tree, out.path()).unwrap();
    assert_eq!(changed.removed, ["pages/gone.json"]);
    assert!(out.path().join(".git/HEAD").exists());
}

#[tokio::test]
async fn every_settings_group_is_on_one_of_the_two_reviewed_lists() {
    let _one = ONE.lock().await;
    let site = empty_site().await;
    // The registry lists the groups a settings screen shows; `languages` is
    // not shown there and is on the exported list by hand.
    let schemas = site.state.registry.schemas();
    let groups: Vec<&str> = schemas["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["group"].as_str().unwrap())
        .collect();
    assert!(groups.len() >= 5, "{groups:?}");
    for group in groups {
        let exported = repo::EXPORTED_GROUPS.contains(&group);
        let kept = repo::NOT_EXPORTED_GROUPS.contains(&group);
        assert!(
            exported ^ kept,
            "settings group {group:?} must be on exactly one of repo::EXPORTED_GROUPS and \
             repo::NOT_EXPORTED_GROUPS: decide whether it may leave the database"
        );
    }
}

#[tokio::test]
async fn what_stays_in_the_database_is_in_no_exported_file() {
    let _one = ONE.lock().await;
    let site = seeded_site().await;
    let phone = "09121112233";
    let chat = "chat-7391";
    site.run(
        "settings.update",
        json!({"group": "notify", "value": {"sms_phone": phone, "bale_chat_id": chat}, "version": 0}),
    )
    .await;
    let (mut value, version) = site.state.settings.get("site").await.unwrap();
    value["logo_file"] = json!("file-4417");
    site.run(
        "settings.update",
        json!({"group": "site", "value": value, "version": version}),
    )
    .await;

    let tree = repo::export(&site.state).await.unwrap();
    assert!(tree.0.contains_key("settings/site.json"));
    for (path, bytes) in &tree.0 {
        let text = String::from_utf8_lossy(bytes);
        for secret in [phone, &phone[1..], chat, "file-4417"] {
            assert!(!text.contains(secret), "{path} holds {secret}");
        }
        assert!(!path.contains("notify") && !path.contains("/ai."), "{path}");
    }
}

#[tokio::test]
async fn a_repository_is_a_pack_and_export_after_apply_is_a_fixed_point() {
    let _one = ONE.lock().await;
    let a = seeded_site().await;
    let tree_a = repo::export(&a.state).await.unwrap();
    let out = tempfile::tempdir().unwrap();
    repo::write(&tree_a, out.path()).unwrap();

    // On the site it came from, the repository adds nothing.
    let as_pack = pack::from_path(out.path()).unwrap();
    let plan = pack::apply(&a.state, &as_pack, &PackVars::default(), true)
        .await
        .unwrap();
    let added: Vec<String> = plan
        .iter()
        .filter(|c| matches!(c, PackChange::Added { .. }))
        .map(ToString::to_string)
        .collect();
    assert!(added.is_empty(), "{added:?}");
    assert_eq!(repo::export(&a.state).await.unwrap(), tree_a);
    drop(a);

    // On an empty site it rebuilds the same state.
    let b = empty_site().await;
    pack::apply(&b.state, &as_pack, &PackVars::default(), false)
        .await
        .unwrap();
    let tree_b = repo::export(&b.state).await.unwrap();
    assert_eq!(repo::diff(&tree_a, &tree_b), Vec::<String>::new());
    assert_eq!(tree_a, tree_b);
}

#[tokio::test]
async fn a_tree_equal_to_the_site_proposes_nothing() {
    let _one = ONE.lock().await;
    let site = seeded_site().await;
    let tree = repo::export(&site.state).await.unwrap();
    let report = repo::import(&site.state, &tree, "test").await.unwrap();
    assert_eq!(report, repo::ImportReport::default());
    assert_eq!(proposed(&site).await, 0);
}

#[tokio::test]
async fn a_changed_page_a_new_page_and_a_changed_theme_arrive_as_one_changeset() {
    let _one = ONE.lock().await;
    let site = seeded_site().await;
    let before = repo::export(&site.state).await.unwrap();
    let mut want = before.clone();

    let path = a_page(&want);
    let mut page = file(&want, &path);
    let slug = page["slug"].as_str().unwrap().to_owned();
    page["title"] = json!("عنوان تازه از مخزن");
    set(&mut want, &path, &page);

    let mut fresh = page.clone();
    fresh["slug"] = json!("from-repo");
    fresh["title"] = json!("صفحهٔ تازه");
    set(&mut want, "pages/from-repo.json", &fresh);

    let mut theme = file(&want, "theme.json");
    assert_ne!(theme["accent"], json!("#336699"));
    theme["accent"] = json!("#336699");
    set(&mut want, "theme.json", &theme);

    let report = repo::import(&site.state, &want, "commit abc123")
        .await
        .unwrap();
    let id = report.changeset.clone().expect("a changeset");
    assert_eq!(
        report.proposed,
        [
            format!("~ page {slug}"),
            "+ page from-repo".into(),
            "~ theme".into()
        ]
    );
    assert!(report.left_out.is_empty(), "{:?}", report.left_out);

    // Proposed only: the site has not changed, and the proposer is the
    // repository, holding no permission of its own.
    assert_eq!(repo::export(&site.state).await.unwrap(), before);
    let view = site.state.changesets.get(&id).await.unwrap().unwrap();
    assert_eq!(view.status, "proposed");
    assert_eq!(view.proposed_by, repo::REPO_ACTOR);
    assert!(view.summary.contains("commit abc123"));
    assert_eq!(view.ops.len(), 3);

    // The approver executes it, and the site then equals the files.
    site.run("changeset.approve", json!({"id": id})).await;
    let after = repo::export(&site.state).await.unwrap();
    assert_eq!(repo::diff(&after, &want), Vec::<String>::new());
    let again = repo::import(&site.state, &want, "commit abc123")
        .await
        .unwrap();
    assert_eq!(again.changeset, None);
}

#[tokio::test]
async fn a_change_that_fails_the_checks_proposes_nothing() {
    let _one = ONE.lock().await;
    let site = seeded_site().await;
    let mut want = repo::export(&site.state).await.unwrap();
    let path = a_page(&want);
    let mut page = file(&want, &path);
    // A second page with a slug the site reserves.
    page["slug"] = json!("admin");
    set(&mut want, "pages/admin.json", &page);
    let e = repo::import(&site.state, &want, "test").await.unwrap_err();
    assert!(e.to_string().contains("does not pass the checks"), "{e:#}");
    assert_eq!(proposed(&site).await, 0);
}

#[tokio::test]
async fn what_is_not_imported_is_reported_and_never_applied() {
    let _one = ONE.lock().await;
    let site = seeded_site().await;
    let (value, version) = site.state.settings.get("site").await.unwrap();
    site.run(
        "settings.update",
        json!({"group": "site", "value": value, "version": version}),
    )
    .await;
    let before = repo::export(&site.state).await.unwrap();
    let mut want = before.clone();
    let path = a_page(&want);
    let slug = file(&want, &path)["slug"].as_str().unwrap().to_owned();
    want.0.remove(&path);
    let mut site_settings = file(&want, "settings/site.json");
    site_settings["name"] = json!("نام دیگر");
    set(&mut want, "settings/site.json", &site_settings);

    let report = repo::import(&site.state, &want, "test").await.unwrap();
    assert_eq!(report.changeset, None);
    assert!(report.proposed.is_empty());
    assert_eq!(report.left_out.len(), 2, "{:?}", report.left_out);
    assert!(report.left_out[0].starts_with(&format!("- page {slug}")));
    assert!(report.left_out[1].starts_with("~ settings site"));
    assert_eq!(repo::export(&site.state).await.unwrap(), before);
}

#[tokio::test]
async fn a_page_that_changed_since_the_proposal_cannot_be_approved_over() {
    let _one = ONE.lock().await;
    let site = seeded_site().await;
    let mut want = repo::export(&site.state).await.unwrap();
    let path = a_page(&want);
    let mut page = file(&want, &path);
    page["title"] = json!("از مخزن");
    set(&mut want, &path, &page);
    let id = repo::import(&site.state, &want, "test")
        .await
        .unwrap()
        .changeset
        .unwrap();

    // Someone saves the same page in the dashboard meanwhile.
    let view = site.state.changesets.get(&id).await.unwrap().unwrap();
    let op = &view.ops[0].input;
    let mut theirs = op["data"].clone();
    theirs["title"] = json!("از داشبورد");
    site.run(
        "page.update",
        json!({"id": op["id"], "version": op["version"], "data": theirs}),
    )
    .await;

    let refused = site
        .state
        .commands
        .run(&site.admin, "changeset.approve", json!({"id": id}))
        .await;
    assert!(refused.is_err(), "{refused:?}");
    let now = repo::export(&site.state).await.unwrap();
    assert_eq!(file(&now, &path)["title"], json!("از داشبورد"));
}
