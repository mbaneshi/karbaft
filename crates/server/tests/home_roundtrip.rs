//! A site's export is also a pack (K1 task 2): export site A, apply it into
//! an empty site B, export B, and the two trees are the same files.

use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_server::app::{AppState, build_app};
use karb_server::pack::{self, PackChange, PackVars};
use karb_server::{home, home_apply};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

async fn site() -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    (state, dir)
}

/// A site with one of the repository's packs on it, which fills pages,
/// settings and, for a business with bookings, rows that point at rows.
async fn packed(name: &str) -> (AppState, tempfile::TempDir) {
    let (state, dir) = site().await;
    let mut pack = pack::from_path(&packs().join(name)).unwrap();
    // A demonstration pack is taken as any other here, as `demo_packs.rs` does.
    pack.demo_only = false;
    pack::apply(&state, &pack, &PackVars::default(), false)
        .await
        .unwrap();
    (state, dir)
}

fn packs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs")
}

#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
fn every_pack() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(packs())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").is_file())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

async fn tree(state: &AppState) -> BTreeMap<String, Vec<u8>> {
    home::tree(state).await.unwrap()
}

async fn same_files(a: &AppState, b: &AppState, name: &str) {
    let (want, got) = (tree(a).await, tree(b).await);
    let only = |x: &BTreeMap<String, Vec<u8>>, y: &BTreeMap<String, Vec<u8>>| {
        x.keys()
            .filter(|k| !y.contains_key(*k))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        (only(&want, &got), only(&got, &want)),
        (vec![], vec![]),
        "{name}: files only in the first, only in the second"
    );
    for (path, bytes) in &want {
        assert_eq!(
            String::from_utf8_lossy(&got[path]),
            String::from_utf8_lossy(bytes),
            "{name}: {path}"
        );
    }
}

fn lines(changes: &[PackChange]) -> Vec<String> {
    changes.iter().map(ToString::to_string).collect()
}

async fn apply(state: &AppState, dir: &Path, dry_run: bool) -> Vec<PackChange> {
    home_apply::apply(state, dir, dry_run, false)
        .await
        .unwrap()
        .changes
}

async fn count(state: &AppState, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql)
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

/// The packs need the modules of a default build.
#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
#[tokio::test]
async fn an_export_applied_into_an_empty_site_exports_the_same_files() {
    let names = every_pack();
    assert!(names.len() >= 8, "{names:?}");
    for name in &names {
        let (a, _ad) = packed(name).await;
        let out = tempfile::tempdir().unwrap();
        home::export(&a, out.path(), false).await.unwrap();
        assert!(home_apply::is_export(out.path()));

        // A site's own tree adds nothing to it.
        let own = lines(&apply(&a, out.path(), true).await);
        assert!(own.iter().all(|l| l.starts_with("= ")), "{name}: {own:?}");

        let (b, _bd) = site().await;
        let events = count(&b, "SELECT COUNT(*) FROM event_log").await;
        let planned = lines(&apply(&b, out.path(), true).await);
        assert_eq!(
            count(&b, "SELECT COUNT(*) FROM event_log").await,
            events,
            "{name}: a dry run writes nothing"
        );
        assert!(
            planned.iter().any(|l| l.starts_with("+ record page/")),
            "{name}: {planned:?}"
        );
        apply(&b, out.path(), false).await;
        same_files(&a, &b, name).await;
        // A second apply adds nothing.
        let again = lines(&apply(&b, out.path(), false).await);
        assert!(
            again.iter().all(|l| l.starts_with("= ")),
            "{name}: {again:?}"
        );
    }
}

fn put(dir: &Path, rel: &str, v: &Value) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, serde_json::to_vec(v).unwrap()).unwrap();
}

#[tokio::test]
async fn what_an_export_may_not_write_is_refused_before_any_write() {
    let (a, _ad) = packed("professional").await;
    for (rel, value) in [
        ("settings/notify.json", json!({"phone": "0"})),
        ("settings/brain.json", json!({})),
        (
            "records/lead/x1.json",
            json!({"id": "x1", "type": "lead", "data": {}}),
        ),
        (
            "records/page/x1.json",
            json!({"id": "x2", "type": "page", "data": {}}),
        ),
        (
            "records/page/x1.json",
            json!({"id": "x1", "type": "post", "data": {}}),
        ),
    ] {
        let out = tempfile::tempdir().unwrap();
        home::export(&a, out.path(), false).await.unwrap();
        put(out.path(), rel, &value);
        let (b, _bd) = site().await;
        let events = count(&b, "SELECT COUNT(*) FROM event_log").await;
        let err = home_apply::apply(&b, out.path(), false, true)
            .await
            .unwrap_err();
        assert!(format!("{err:#}").contains(rel), "{rel}: {err}");
        assert_eq!(
            count(&b, "SELECT COUNT(*) FROM event_log").await,
            events,
            "{rel}"
        );
    }
}

#[tokio::test]
async fn a_row_the_owner_deleted_is_not_brought_back_and_an_edit_is_kept() {
    let (a, _ad) = packed("professional").await;
    let out = tempfile::tempdir().unwrap();
    home::export(&a, out.path(), false).await.unwrap();
    let (b, _bd) = site().await;
    apply(&b, out.path(), false).await;
    let (id, version): (String, i64) =
        sqlx::query_as("SELECT id, version FROM site_page ORDER BY id LIMIT 1")
            .fetch_one(&b.pool)
            .await
            .unwrap();
    let mut ctx = Ctx::system(karb_core::auth::Actor::system());
    ctx.actor.perms = vec!["page:write".into()];
    b.commands
        .run(&ctx, "page.delete", json!({"id": id, "version": version}))
        .await
        .unwrap();
    let again = lines(&apply(&b, out.path(), false).await);
    let want = format!("= record page/{id} (deleted here)");
    assert!(again.contains(&want), "{again:?}");
    let gone = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM site_page WHERE id = ?")
        .bind(&id)
        .fetch_one(&b.pool)
        .await
        .unwrap();
    assert_eq!(gone, 0);
}

/// Publishes an English text for every translatable field of one record.
async fn translate(state: &AppState, target_type: &str, target_id: &str) {
    let mut conn = state.pool.acquire().await.unwrap();
    let base = karb_core::translation::base_fields(&mut conn, target_type, target_id)
        .await
        .unwrap();
    drop(conn);
    let fields: BTreeMap<String, String> = base
        .iter()
        .map(|(path, _)| (path.clone(), "English".to_owned()))
        .collect();
    let mut actor = karb_core::auth::Actor::system();
    actor.perms = vec!["translation:write".into()];
    let input = json!({"target_type": target_type, "target_id": target_id, "lang": "en",
        "fields": fields, "published": true});
    state
        .commands
        .run(&Ctx::system(actor), "translation.set", input)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_published_translation_round_trips() {
    let (a, _ad) = packed("professional").await;
    let mut actor = karb_core::auth::Actor::system();
    actor.perms = vec!["settings:write".into()];
    let (_, version) = a.settings.get("languages").await.unwrap();
    let input = json!({"group": "languages", "value": {"base": "fa", "enabled": ["en"]},
        "version": version});
    a.commands
        .run(&Ctx::system(actor), "settings.update", input)
        .await
        .unwrap();
    let page: String = sqlx::query_scalar("SELECT id FROM site_page ORDER BY id LIMIT 1")
        .fetch_one(&a.pool)
        .await
        .unwrap();
    translate(&a, "page", &page).await;
    translate(&a, "settings", "site").await;

    let out = tempfile::tempdir().unwrap();
    home::export(&a, out.path(), false).await.unwrap();
    let (b, _bd) = site().await;
    let added = lines(&apply(&b, out.path(), false).await);
    assert!(
        added.contains(&format!("+ translation en/page/{page}")),
        "{added:?}"
    );
    same_files(&a, &b, "translated").await;
}

/// A fresh export of `state` in its own directory.
async fn exported(state: &AppState) -> tempfile::TempDir {
    let out = tempfile::tempdir().unwrap();
    home::export(state, out.path(), false).await.unwrap();
    out
}

async fn events(state: &AppState) -> i64 {
    count(state, "SELECT COUNT(*) FROM event_log").await
}

async fn run_as(state: &AppState, perm: &str, command: &str, input: Value) {
    let mut actor = karb_core::auth::Actor::system();
    actor.perms = vec![perm.into()];
    state
        .commands
        .run(&Ctx::system(actor), command, input)
        .await
        .unwrap();
}

/// The professional pack with one question added by hand, its module on.
async fn with_a_question() -> (AppState, tempfile::TempDir) {
    let (a, dir) = packed("professional").await;
    let on = json!({"module": "faq", "enabled": true});
    run_as(&a, "modules:write", "modules.set_enabled", on).await;
    let row = json!({"question": "س", "answer": "ج", "position": 1, "published": true});
    run_as(
        &a,
        "faq_item:write",
        "faq_item.create",
        json!({"data": row}),
    )
    .await;
    (a, dir)
}

/// A site with English on and its first page and site name translated.
async fn translated() -> (AppState, tempfile::TempDir, String) {
    let (a, dir) = packed("professional").await;
    let (_, version) = a.settings.get("languages").await.unwrap();
    let input = json!({"group": "languages", "value": {"base": "fa", "enabled": ["en"]},
        "version": version});
    run_as(&a, "settings:write", "settings.update", input).await;
    let page: String = sqlx::query_scalar("SELECT id FROM site_page ORDER BY id LIMIT 1")
        .fetch_one(&a.pool)
        .await
        .unwrap();
    translate(&a, "page", &page).await;
    (a, dir, page)
}

#[tokio::test]
async fn the_translation_of_a_skipped_page_is_skipped_and_said_in_both_modes() {
    let (a, _ad, page) = translated().await;
    let out = exported(&a).await;
    // The same pack on another site: the same addresses under other ids.
    let (b, _bd) = packed("professional").await;
    let (_, version) = b.settings.get("languages").await.unwrap();
    let input = json!({"group": "languages", "value": {"base": "fa", "enabled": ["en"]},
        "version": version});
    run_as(&b, "settings:write", "settings.update", input).await;
    let planned = lines(&apply(&b, out.path(), true).await);
    let done = lines(&apply(&b, out.path(), false).await);
    assert_eq!(planned, done, "a dry run says what the run does");
    let want = format!("= translation en/page/{page} (what it translates is not on this site)");
    assert!(done.contains(&want), "{done:?}");
    // And again: it does not fail on the retry either.
    apply(&b, out.path(), false).await;
}

#[tokio::test]
async fn a_bad_row_writes_nothing_at_all() {
    let (a, _ad) = packed("professional").await;
    let out = exported(&a).await;
    let rel = std::fs::read_dir(out.path().join("records/page"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .file_name();
    let rel = format!("records/page/{}", rel.to_str().unwrap());
    let id = rel.rsplit('/').next().unwrap().trim_end_matches(".json");
    put(
        out.path(),
        &rel,
        &json!({"id": id, "type": "page", "data": {"slug": "x"}}),
    );
    let (b, _bd) = site().await;
    let before = (events(&b).await, b.modules.list());
    for dry_run in [true, false] {
        let err = home_apply::apply(&b, out.path(), dry_run, true)
            .await
            .unwrap_err();
        let text = format!("{err:#}");
        assert!(text.starts_with("nothing was written"), "{text}");
        assert!(text.contains(&rel), "{text}");
        assert_eq!((events(&b).await, b.modules.list()), before);
        let left: Vec<_> = std::fs::read_dir(_bd.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .filter(|n| n.to_string_lossy().starts_with("rehearsal-"))
            .collect();
        assert!(left.is_empty(), "the copy is removed: {left:?}");
    }
}

#[tokio::test]
async fn a_module_that_ends_off_is_said_in_both_modes() {
    let (a, _ad) = with_a_question().await;
    let input = json!({"module": "faq", "enabled": false});
    run_as(&a, "modules:write", "modules.set_enabled", input).await;
    let out = exported(&a).await;
    let (b, _bd) = site().await;
    let planned = lines(&apply(&b, out.path(), true).await);
    let done = lines(&apply(&b, out.path(), false).await);
    assert_eq!(planned, done);
    assert!(
        done.iter()
            .any(|l| l.ends_with("module faq off (on only while its rows were made)")),
        "{done:?}"
    );
    assert!(!b.modules.is_enabled("faq"));
    let table = &b.modules.entity("faq_item").unwrap().table;
    let rows: i64 =
        sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
            .fetch_one(&b.pool)
            .await
            .unwrap();
    assert!(rows > 0);
}

#[tokio::test]
async fn a_deleted_translation_stays_deleted_and_a_module_switched_back_on_is_named() {
    let (a, _ad, page) = translated().await;
    let out = exported(&a).await;
    let (b, _bd) = site().await;
    apply(&b, out.path(), false).await;
    let input = json!({"target_type": "page", "target_id": page, "lang": "en"});
    run_as(&b, "translation:write", "translation.delete", input).await;
    let again = lines(&apply(&b, out.path(), false).await);
    let want = format!("= translation en/page/{page} (deleted here)");
    assert!(again.contains(&want), "{again:?}");

    // A module the owner switched off is switched on again, as a pack does,
    // and the dry run names it.
    let input = json!({"module": "leads", "enabled": false});
    run_as(&b, "modules:write", "modules.set_enabled", input).await;
    let planned = lines(&apply(&b, out.path(), true).await);
    assert!(
        planned.contains(&"+ module leads on".to_owned()),
        "{planned:?}"
    );
    assert!(!b.modules.is_enabled("leads"), "a dry run switches nothing");
}

/// Writes the list again after a test changed the tree.
fn relist(dir: &Path, change: impl FnOnce(&mut Value)) {
    let path = dir.join("MANIFEST.json");
    let mut list: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    change(&mut list);
    std::fs::write(path, serde_json::to_vec(&list).unwrap()).unwrap();
}

async fn refusal(dir: &Path, edited: bool) -> String {
    let (b, _bd) = site().await;
    let before = events(&b).await;
    let err = home_apply::apply(&b, dir, false, edited).await.unwrap_err();
    assert_eq!(events(&b).await, before);
    format!("{err:#}")
}

#[tokio::test]
async fn an_incomplete_or_changed_export_is_refused_in_one_sentence() {
    let (a, _ad) = packed("professional").await;
    let theme = "settings/theme.json";

    let out = exported(&a).await;
    std::fs::remove_file(out.path().join(theme)).unwrap();
    for edited in [false, true] {
        assert!(
            refusal(out.path(), edited)
                .await
                .contains("is listed in MANIFEST.json but missing")
        );
    }

    let out = exported(&a).await;
    std::fs::write(out.path().join("records/page/x.json.tmp"), "{").unwrap();
    assert!(
        refusal(out.path(), false)
            .await
            .contains("is not listed in MANIFEST.json")
    );
    assert!(
        refusal(out.path(), true)
            .await
            .contains("not a file an export writes")
    );

    let out = exported(&a).await;
    std::fs::write(out.path().join(".export-in-progress"), "").unwrap();
    assert!(refusal(out.path(), true).await.contains("did not finish"));

    let out = exported(&a).await;
    relist(out.path(), |list| list["format"] = json!(2));
    assert!(
        refusal(out.path(), true)
            .await
            .contains("format this version does not know")
    );

    let out = exported(&a).await;
    std::fs::remove_file(out.path().join("MANIFEST.json")).unwrap();
    assert!(home_apply::is_export(out.path()));
    assert!(refusal(out.path(), true).await.contains("export again"));

    let out = exported(&a).await;
    let mut value: Value =
        serde_json::from_slice(&std::fs::read(out.path().join(theme)).unwrap()).unwrap();
    value["motion"] = json!("none");
    put(out.path(), theme, &value);
    let text = refusal(out.path(), false).await;
    assert!(text.contains("changed since the export"), "{text}");
    let (b, _bd) = site().await;
    let report = home_apply::apply(&b, out.path(), true, true).await.unwrap();
    assert_eq!(
        report.differs,
        [format!("{theme} changed since the export")]
    );
}

#[tokio::test]
async fn what_a_newer_version_wrote_is_refused_and_not_dropped() {
    let (a, _ad) = packed("professional").await;

    let out = exported(&a).await;
    let path = out.path().join("modules.json");
    let mut modules: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    modules
        .as_array_mut()
        .unwrap()
        .push(json!({"id": "tomorrow", "enabled": true}));
    put(out.path(), "modules.json", &modules);
    assert!(
        refusal(out.path(), true)
            .await
            .contains("module `tomorrow`")
    );

    let out = exported(&a).await;
    let rel = "settings/theme.json";
    let mut value: Value =
        serde_json::from_slice(&std::fs::read(out.path().join(rel)).unwrap()).unwrap();
    value["tomorrow"] = json!(1);
    put(out.path(), rel, &value);
    let text = refusal(out.path(), true).await;
    assert!(text.contains(rel) && text.contains("tomorrow"), "{text}");

    let (a, _ad) = with_a_question().await;
    let out = exported(&a).await;
    let name = std::fs::read_dir(out.path().join("records/faq_item"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .file_name();
    let rel = format!("records/faq_item/{}", name.to_str().unwrap());
    let mut value: Value =
        serde_json::from_slice(&std::fs::read(out.path().join(&rel)).unwrap()).unwrap();
    value["data"]["tomorrow"] = json!(1);
    put(out.path(), &rel, &value);
    let text = refusal(out.path(), true).await;
    assert!(text.contains(&rel) && text.contains("tomorrow"), "{text}");
}

#[tokio::test]
async fn a_flag_an_export_would_ignore_is_refused() {
    let (a, _ad) = packed("professional").await;
    let out = exported(&a).await;
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("site.toml");
    let data = format!(
        "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
        dir.path().join("data")
    );
    std::fs::write(&config, data).unwrap();
    let output = assert_cmd::Command::cargo_bin("karb")
        .unwrap()
        .args(["pack", "apply", "--primary", "#1F3A5F", "--config"])
        .arg(&config)
        .arg("--pack")
        .arg(out.path())
        .output()
        .unwrap();
    assert!(!output.status.success());
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("do not apply to a site export"), "{said}");
    assert!(!dir.path().join("data").exists(), "no site was opened");
}

#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
async fn apply_salon(state: &AppState) -> Vec<String> {
    let mut pack = pack::from_path(&packs().join("salon")).unwrap();
    pack.demo_only = false;
    lines(
        &pack::apply(state, &pack, &PackVars::default(), false)
            .await
            .unwrap(),
    )
}

/// The id the salon pack's seed `key` was made under.
#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
async fn seeded(state: &AppState, key: &str) -> String {
    sqlx::query_scalar("SELECT entity_id FROM pack_seed WHERE pack_id <> 'home' AND key = ?")
        .bind(key)
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

/// Deletes a row as the owner would.
#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
async fn delete(state: &AppState, type_: &str, table: &'static str, id: &str) {
    let version: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT version FROM {table} WHERE id = ?"
    )))
    .bind(id)
    .fetch_one(&state.pool)
    .await
    .unwrap();
    let mut ctx = Ctx::system(karb_core::auth::Actor::system());
    ctx.actor.perms = vec!["*:*".into()];
    state
        .commands
        .run(
            &ctx,
            &format!("{type_}.delete"),
            json!({"id": id, "version": version}),
        )
        .await
        .unwrap();
}

#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
async fn has(state: &AppState, table: &str, id: &str) -> bool {
    let sql = format!("SELECT COUNT(*) FROM {table} WHERE id = ?");
    let n: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(&state.pool)
        .await
        .unwrap();
    n > 0
}

/// A service the owner deleted stays deleted after a restore, also when the
/// pack the site was built from is applied again; and the pack does not put
/// its sample staff into the rebuilt business.
#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
#[tokio::test]
async fn a_pack_applied_after_a_restore_brings_back_nothing_the_owner_deleted() {
    let (a, _ad) = packed("salon").await;
    let cut = seeded(&a, "cut").await;
    let links: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM appointments_provider_service WHERE json_extract(data, '$.service') = ?",
    )
    .bind(&cut)
    .fetch_all(&a.pool)
    .await
    .unwrap();
    for link in links {
        delete(
            &a,
            "provider_service",
            "appointments_provider_service",
            &link,
        )
        .await;
    }
    delete(&a, "service", "appointments_service", &cut).await;
    let out = tempfile::tempdir().unwrap();
    later_export(&a, out.path()).await;
    let (b, _bd) = site().await;
    apply(&b, out.path(), false).await;

    let done = apply_salon(&b).await;
    assert!(!has(&b, "appointments_service", &cut).await, "{done:?}");
    let services = count(&b, "SELECT COUNT(*) FROM appointments_service").await;
    assert_eq!(services, 5, "{done:?}");
    // Nor the sample staff, whom the home does not carry.
    let staff = count(&b, "SELECT COUNT(*) FROM appointments_provider").await;
    assert_eq!(staff, 0, "{done:?}");
}

/// How the pack treats a deleted page, with no restore involved: pages are
/// added by address and have no ledger, so it comes back. Written down here
/// because the restore cannot change it.
#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
#[tokio::test]
async fn a_deleted_pack_page_comes_back_on_any_later_apply() {
    let (a, _ad) = packed("salon").await;
    let sql = "SELECT COUNT(*) FROM site_page WHERE json_extract(data, '$.slug') = 'gallery'";
    let id: String = sqlx::query_scalar(
        "SELECT id FROM site_page WHERE json_extract(data, '$.slug') = 'gallery'",
    )
    .fetch_one(&a.pool)
    .await
    .unwrap();
    delete(&a, "page", "site_page", &id).await;
    apply_salon(&a).await;
    assert_eq!(count(&a, sql).await, 1);
}

/// What happens to booking on a site rebuilt from its home alone: the
/// services are there, nobody to book, and the report says what to enter.
/// With one person, one service of theirs and one rule, times appear.
#[cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]
#[tokio::test]
async fn a_rebuilt_salon_takes_no_booking_until_staff_and_hours_are_entered() {
    let (a, _ad) = packed("salon").await;
    let out = tempfile::tempdir().unwrap();
    home::export(&a, out.path(), false).await.unwrap();
    let (b, _bd) = site().await;
    let report = home_apply::apply(&b, out.path(), false, false)
        .await
        .unwrap();
    let said = report.to_enter.join("\n");
    assert!(said.contains("working hours"), "{said}");
    assert!(said.contains("an owner account"), "{said}");

    let cut = sqlx::query_scalar::<_, String>(
        "SELECT id FROM appointments_service WHERE json_extract(data, '$.name') = 'کوتاهی مو'",
    )
    .fetch_one(&b.pool)
    .await
    .unwrap();
    let mut ctx = Ctx::system(karb_core::auth::Actor::system());
    ctx.actor.perms = vec!["*:*".into()];
    let slots = async |input: Value| {
        b.commands
            .run(&ctx, "appointment.find_slots", input)
            .await
            .unwrap()
    };
    let none = slots(json!({"service": cut})).await;
    assert_eq!(none["services"].as_array().unwrap().len(), 6);
    assert_eq!(none["providers"], json!([]));
    assert_eq!(none["empty_note"], true, "{none}");

    let create = async |type_: &str, data: Value| {
        b.commands
            .run(&ctx, &format!("{type_}.create"), json!({ "data": data }))
            .await
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let location = sqlx::query_scalar::<_, String>("SELECT id FROM appointments_location")
        .fetch_one(&b.pool)
        .await
        .unwrap();
    let who = create(
        "provider",
        json!({"name": "همکار آزمایشی", "title": "مو", "location": location}),
    )
    .await;
    create("provider_service", json!({"provider": who, "service": cut})).await;
    for weekday in ["sat", "sun", "mon", "tue", "wed", "thu", "fri"] {
        create(
            "availability_rule",
            json!({"provider": who, "weekday": weekday, "start": "10:00", "end": "18:00"}),
        )
        .await;
    }
    let some = slots(json!({"service": cut, "provider": who})).await;
    assert_eq!(some["empty_note"], false, "{some}");
    assert!(!some["days"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn a_home_in_another_currency_is_refused_and_nothing_is_written() {
    let (a, _ad) = packed("professional").await;
    let out = tempfile::tempdir().unwrap();
    later_export(&a, out.path()).await;
    put(out.path(), "currency.json", &json!({"code": "EUR"}));
    let (b, _bd) = site().await;
    let events = count(&b, "SELECT COUNT(*) FROM event_log").await;
    for dry_run in [true, false] {
        let err = home_apply::apply(&b, out.path(), dry_run, true)
            .await
            .unwrap_err();
        assert!(format!("{err:#}").contains("EUR"), "{err:#}");
    }
    assert_eq!(count(&b, "SELECT COUNT(*) FROM event_log").await, events);
}

/// A picture is named by the home and not carried: the rebuild lists it.
#[tokio::test]
async fn a_picture_the_site_does_not_have_is_named() {
    let (a, _ad) = packed("professional").await;
    let mut ctx = Ctx::system(karb_core::auth::Actor::system());
    ctx.actor.perms = vec!["*:*".into()];
    let on = json!({"module": "faq", "enabled": true});
    a.commands
        .run(&ctx, "modules.set_enabled", on)
        .await
        .unwrap();
    a.commands
        .run(
            &ctx,
            "faq_item.create",
            json!({"data": {"question": "q", "answer": "![x](/media/invented-picture)", "position": 1,
                "published": true}}),
        )
        .await
        .unwrap();
    let out = tempfile::tempdir().unwrap();
    home::export(&a, out.path(), false).await.unwrap();
    let (b, _bd) = site().await;
    for dry_run in [true, false] {
        let report = home_apply::apply(&b, out.path(), dry_run, false)
            .await
            .unwrap();
        assert!(
            report
                .to_enter
                .iter()
                .any(|l| l.contains("invented-picture")),
            "{:?}",
            report.to_enter
        );
    }
}

/// An export as the release that writes the two new files makes it.
async fn later_export(state: &AppState, dir: &Path) {
    home::export_writing(state, dir, false, true).await.unwrap();
    assert!(dir.join("currency.json").is_file());
}

/// The trap a step back sets: the older program writes the same folder again,
/// lists only what it wrote and leaves alone what it does not know. The home
/// must still rebuild a site. Red once the two files are written: turn
/// `home::WRITES_CURRENCY_AND_LEDGER` on only when no release a site may go
/// back to is older than the one that reads them.
#[tokio::test]
async fn a_home_written_again_after_a_step_back_still_rebuilds() {
    let (a, _ad) = packed("professional").await;
    let out = tempfile::tempdir().unwrap();
    home::export(&a, out.path(), false).await.unwrap();
    // What the older program leaves: its own list, which has neither file,
    // and whatever else was in the folder.
    let older = tempfile::tempdir().unwrap();
    home::export_writing(&a, older.path(), false, false)
        .await
        .unwrap();
    std::fs::copy(
        older.path().join("MANIFEST.json"),
        out.path().join("MANIFEST.json"),
    )
    .unwrap();
    let (b, _bd) = site().await;
    let report = home_apply::apply(&b, out.path(), false, false)
        .await
        .unwrap();
    let said = report.to_enter.join("\n");
    assert!(said.contains("check the currency"), "{said}");
    assert!(said.contains("may come back"), "{said}");
}

/// What a later release writes is read, and its own export takes it away
/// again while this release writes neither.
#[tokio::test]
async fn the_later_files_are_read_and_not_written() {
    let (a, _ad) = packed("professional").await;
    let out = tempfile::tempdir().unwrap();
    later_export(&a, out.path()).await;
    let (b, _bd) = site().await;
    let report = home_apply::apply(&b, out.path(), false, false)
        .await
        .unwrap();
    let said = report.to_enter.join("\n");
    assert!(!said.contains("check the currency"), "{said}");
    home::export(&a, out.path(), false).await.unwrap();
    for file in ["currency.json", "pack_ledger.json"] {
        assert!(!out.path().join(file).exists(), "{file}");
    }
}
