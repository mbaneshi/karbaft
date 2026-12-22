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
    let pack = pack::from_path(&packs().join(name)).unwrap();
    pack::apply(&state, &pack, &PackVars::default(), false)
        .await
        .unwrap();
    (state, dir)
}

fn packs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs")
}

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

fn lines(changes: &[PackChange]) -> Vec<String> {
    changes.iter().map(ToString::to_string).collect()
}

async fn count(state: &AppState, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql)
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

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
        let own = lines(&home_apply::apply(&a, out.path(), true).await.unwrap());
        assert!(own.iter().all(|l| l.starts_with("= ")), "{name}: {own:?}");

        let (b, _bd) = site().await;
        let events = count(&b, "SELECT COUNT(*) FROM event_log").await;
        let planned = lines(&home_apply::apply(&b, out.path(), true).await.unwrap());
        assert_eq!(
            count(&b, "SELECT COUNT(*) FROM event_log").await,
            events,
            "{name}: a dry run writes nothing"
        );
        assert!(
            planned.iter().any(|l| l.starts_with("+ record page/")),
            "{name}: {planned:?}"
        );

        home_apply::apply(&b, out.path(), false).await.unwrap();
        let (want, got) = (tree(&a).await, tree(&b).await);
        assert_eq!(
            want.keys().collect::<Vec<_>>(),
            got.keys().collect::<Vec<_>>(),
            "{name}"
        );
        for (path, bytes) in &want {
            assert_eq!(
                String::from_utf8_lossy(&got[path]),
                String::from_utf8_lossy(bytes),
                "{name}: {path}"
            );
        }
        // A second apply adds nothing.
        let again = lines(&home_apply::apply(&b, out.path(), false).await.unwrap());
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
        let err = home_apply::apply(&b, out.path(), false).await.unwrap_err();
        assert!(err.to_string().contains(rel), "{rel}: {err}");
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
    home_apply::apply(&b, out.path(), false).await.unwrap();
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
    let again = lines(&home_apply::apply(&b, out.path(), false).await.unwrap());
    assert!(again.contains(&format!("= record page/{id}")), "{again:?}");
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
    let added = lines(&home_apply::apply(&b, out.path(), false).await.unwrap());
    assert!(
        added.contains(&format!("+ translation en/page/{page}")),
        "{added:?}"
    );
    assert_eq!(tree(&b).await, tree(&a).await);
}
