//! The genome export (cell slice C1): what it holds, what it never holds,
//! that the same state gives the same bytes, and that a tree seeds an
//! empty site through `pack apply`.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use karb_core::{
    auth::create_user, config::Config, ctx::Ctx, module::Capabilities, module::Module,
    site::SiteModule,
};
use karb_server::{
    app::{AppState, build_app_with},
    genome::{self, Genome},
    pack::{self, PackVars},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

async fn site() -> (AppState, Ctx, tempfile::TempDir) {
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
    let owner = Ctx::system(
        create_user(&state.pool, "admin", "a long enough password 1", "admin")
            .await
            .unwrap(),
    );
    (state, owner, dir)
}

async fn apply(state: &AppState, name: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packs")
        .join(name);
    let p = pack::from_path(&dir).unwrap();
    let vars = PackVars {
        business_name: Some("نمونهٔ کاربافت".into()),
        city: Some("شیراز".into()),
        ..Default::default()
    };
    pack::apply(state, &p, &vars, false)
        .await
        .unwrap_or_else(|e| panic!("{name}: {e:#}"));
}

async fn run(state: &AppState, owner: &Ctx, command: &str, input: Value) -> Value {
    state
        .commands
        .run(owner, command, input)
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

fn count(g: &Genome, prefix: &str) -> usize {
    g.files.keys().filter(|p| p.starts_with(prefix)).count()
}

/// The contents under a folder, sorted, without the file names (a record's
/// id is new on every site).
fn contents(g: &Genome, prefix: &str) -> Vec<String> {
    let mut out: Vec<String> = g
        .files
        .iter()
        .filter(|(p, _)| p.starts_with(prefix))
        .map(|(_, b)| String::from_utf8(b.clone()).unwrap())
        .collect();
    out.sort();
    out
}

#[tokio::test]
async fn the_tree_holds_the_shape_and_two_exports_are_the_same_bytes() {
    let (state, _owner, _d) = site().await;
    apply(&state, "dental").await;
    let a = genome::collect(&state).await.unwrap();
    let b = genome::collect(&state).await.unwrap();
    assert_eq!(a, b);

    for file in [
        "cell.toml",
        "cell.lock",
        "settings/theme.json",
        "settings/site.json",
    ] {
        assert!(a.files.contains_key(file), "no {file}: {:?}", a.summary());
    }
    assert!(count(&a, "pages/") > 0, "{:?}", a.summary());
    assert!(count(&a, "seed/service/") > 0, "{:?}", a.summary());
    for (path, bytes) in &a.files {
        assert!(genome::path_ok(path), "{path}");
        if path.ends_with(".json") {
            let v: Value = serde_json::from_slice(bytes).unwrap();
            assert_eq!(&genome::canonical(&v), bytes, "{path} is not canonical");
        }
    }
    let cell: toml::Table =
        toml::from_str(std::str::from_utf8(&a.files["cell.toml"]).unwrap()).unwrap();
    assert_eq!(cell["format"].as_integer(), Some(genome::FORMAT));
    assert_eq!(cell["name"].as_str(), Some("نمونهٔ کاربافت"));
    let modules = cell["modules"].as_array().unwrap();
    assert!(modules.iter().any(|m| m.as_str() == Some("appointments")));
}

#[tokio::test]
async fn nothing_about_a_person_and_no_owner_phone_reaches_the_tree() {
    let (state, owner, _d) = site().await;
    apply(&state, "dental").await;
    let before = genome::collect(&state).await.unwrap();

    run(
        &state,
        &owner,
        "lead.create",
        json!({"data": {"name": "MARKER-NAME-7341", "phone": "09127340001",
            "message": "MARKER-MESSAGE-7341", "consent": true, "page": "x", "status": "new"}}),
    )
    .await;
    let (_, version) = state.settings.get("notify").await.unwrap();
    run(
        &state,
        &owner,
        "settings.update",
        json!({"group": "notify", "version": version,
            "value": {"sms_phone": "09127340002", "bale_chat_id": "MARKER-CHAT-7341"}}),
    )
    .await;

    let after = genome::collect(&state).await.unwrap();
    for (path, bytes) in &after.files {
        let text = String::from_utf8_lossy(bytes);
        for marker in ["MARKER-", "0912734", "admin"] {
            assert!(!text.contains(marker), "{path} holds {marker}");
        }
    }
    // A lead and the owner's phone are not shape: only the lock moved.
    let moved: Vec<&String> = after
        .files
        .iter()
        .filter(|(p, b)| before.files.get(*p) != Some(b))
        .map(|(p, _)| p)
        .collect();
    assert_eq!(moved, [genome::LOCK]);
    assert_eq!(before.files.len(), after.files.len());
}

#[test]
fn every_record_type_and_settings_group_is_on_exactly_one_list() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (state, _owner, _d) = rt.block_on(site());
    let on = |list: &[(&str, &str)], name: &str| list.iter().any(|(n, _)| *n == name);

    let listed = state.modules.list();
    let mut seen = 0;
    for module in listed.as_array().unwrap() {
        for e in module["entities"].as_array().unwrap() {
            let type_ = e["type"].as_str().unwrap();
            let (in_, out) = (on(genome::TYPES_IN, type_), on(genome::TYPES_OUT, type_));
            assert!(
                in_ != out,
                "record type `{type_}`: put it on TYPES_IN or TYPES_OUT in genome.rs, with its reason"
            );
            let def = state.modules.entity(type_).unwrap();
            if in_ {
                assert_eq!(
                    def.retention_days, None,
                    "{type_} is kept for a limited time"
                );
                assert!(def.intake_fields.is_empty(), "{type_} takes visitor input");
            }
            seen += 1;
        }
        for group in module["settings"].as_array().into_iter().flatten() {
            let group = group.as_str().or_else(|| group["group"].as_str()).unwrap();
            assert!(
                on(genome::SETTINGS_IN, group) != on(genome::SETTINGS_OUT, group),
                "settings group `{group}`: put it on SETTINGS_IN or SETTINGS_OUT in genome.rs"
            );
        }
    }
    assert!(seen > 10, "only {seen} record types were checked");
    let schemas = state.registry.schemas();
    let groups = schemas["groups"].as_array().unwrap();
    assert!(
        groups.len() >= 5,
        "only {} settings groups were checked",
        groups.len()
    );
    for group in groups.iter().map(|g| g["group"].as_str().unwrap()) {
        assert!(
            on(genome::SETTINGS_IN, group) != on(genome::SETTINGS_OUT, group),
            "settings group `{group}`: put it on SETTINGS_IN or SETTINGS_OUT in genome.rs"
        );
    }
}

#[tokio::test]
async fn a_changed_page_changes_one_file_and_a_deleted_one_leaves_the_tree() {
    let (state, owner, dir) = site().await;
    apply(&state, "professional").await;
    let out = dir.path().join("genome");
    let first = genome::collect(&state).await.unwrap();
    genome::write(&out, &first).unwrap();
    assert!(genome::check(&out, &first).unwrap().is_empty());

    let made = run(
        &state,
        &owner,
        "page.create",
        json!({"data": {"slug": "extra", "title": "صفحهٔ تازه", "published": false,
            "doc": {"sections": []}}}),
    )
    .await;
    let id = made["id"].as_str().unwrap().to_owned();
    let second = genome::collect(&state).await.unwrap();
    assert_eq!(
        genome::check(&out, &second).unwrap(),
        [format!("+ pages/{id}.json")]
    );
    genome::write(&out, &second).unwrap();
    assert!(out.join(format!("pages/{id}.json")).is_file());

    run(
        &state,
        &owner,
        "page.delete",
        json!({"id": id, "version": 1}),
    )
    .await;
    let third = genome::collect(&state).await.unwrap();
    assert_eq!(
        genome::check(&out, &third).unwrap(),
        [format!("- pages/{id}.json")]
    );
    genome::write(&out, &third).unwrap();
    assert!(!out.join(format!("pages/{id}.json")).exists());
    assert_eq!(genome::read_tree(&out).unwrap(), third.files);
}

#[tokio::test]
async fn a_tree_seeds_an_empty_site_with_the_same_shape() {
    for name in ["professional", "dental"] {
        let (state, _owner, dir) = site().await;
        apply(&state, name).await;
        let first = genome::collect(&state).await.unwrap();
        let out = dir.path().join("genome");
        genome::write(&out, &first).unwrap();

        let (fresh, _o, _d2) = site().await;
        let (p, _notes) = genome::read(&out, &fresh.modules).unwrap();
        pack::apply(&fresh, &p, &PackVars::default(), false)
            .await
            .unwrap_or_else(|e| panic!("{name}: {e:#}"));
        let second = genome::collect(&fresh).await.unwrap();

        for folder in ["settings/", "pages/", "posts/", "pieces/", "plans/"] {
            assert_eq!(
                contents(&first, folder),
                contents(&second, folder),
                "{name}: {folder}"
            );
        }
        assert_eq!(
            first.files["cell.toml"], second.files["cell.toml"],
            "{name}"
        );
        // Seed rows get new ids, and so do the fields that point at them:
        // the same number of rows of each type must arrive.
        let per_type = |g: &Genome| -> BTreeMap<String, usize> {
            let mut m = BTreeMap::new();
            for p in g.files.keys().filter(|p| p.starts_with("seed/")) {
                *m.entry(p.split('/').nth(1).unwrap().to_owned())
                    .or_default() += 1;
            }
            m
        };
        assert_eq!(per_type(&first), per_type(&second), "{name}");
        // A second apply of the same tree adds nothing.
        let again = pack::apply(&fresh, &p, &PackVars::default(), false)
            .await
            .unwrap();
        assert!(
            again
                .iter()
                .all(|c| matches!(c, pack::PackChange::Kept { .. })),
            "{name}: {again:?}"
        );
    }
}

#[tokio::test]
async fn engine_files_are_copied_by_name_and_a_stray_file_is_reported() {
    let (state, _owner, dir) = site().await;
    let engine = dir.path().join("engine");
    std::fs::create_dir_all(engine.join("agents")).unwrap();
    std::fs::write(engine.join("routing.toml"), "default = \"local\"\n").unwrap();
    std::fs::write(engine.join("agents/helper.toml"), "name = \"helper\"\n").unwrap();
    std::fs::write(engine.join("agents/notes.txt"), "MARKER-STRAY").unwrap();
    std::fs::write(engine.join("secrets.toml"), "MARKER-STRAY").unwrap();
    let g = genome::collect(&state).await.unwrap();
    assert_eq!(g.files["engine/routing.toml"], b"default = \"local\"\n");
    assert!(g.files.contains_key("engine/agents/helper.toml"));
    assert!(
        !g.files
            .keys()
            .any(|p| p.contains("notes") || p.contains("secrets"))
    );
    assert!(
        g.notes.iter().any(|n| n.contains("notes.txt")),
        "{:?}",
        g.notes
    );
    assert!(
        !g.files
            .values()
            .any(|b| String::from_utf8_lossy(b).contains("MARKER-STRAY"))
    );
}
