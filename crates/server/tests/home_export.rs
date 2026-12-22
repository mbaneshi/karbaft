//! The home as a repository: a site's definitions leave as a pack-shaped
//! tree, and applying that tree to a fresh site gives a site that exports
//! the same tree.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use karb_core::{config::Config, module::Capabilities, module::Module, site::SiteModule};
use karb_server::{
    app::{AppState, build_app_with},
    home::{self, HomeChange},
    pack::{self, PackVars},
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

async fn site() -> (AppState, tempfile::TempDir) {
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
    (state, dir)
}

fn pack_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packs")
        .join(name)
}

async fn seeded(pack_at: &Path) -> (AppState, tempfile::TempDir) {
    let (state, dir) = site().await;
    let pack = pack::from_path(pack_at).unwrap();
    pack::apply(&state, &pack, &PackVars::default(), false)
        .await
        .unwrap();
    (state, dir)
}

/// Every file under `dir`, by its path from `dir`.
fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, at: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let name = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                out.insert(name, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

#[tokio::test]
async fn an_export_applied_to_a_fresh_site_exports_the_same_tree() {
    for name in ["dental", "engineering", "mobile-shop"] {
        let (first, _d1) = seeded(&pack_dir(name)).await;
        let out1 = tempfile::tempdir().unwrap();
        let export = home::export(&first, "home").await.unwrap();
        assert!(export.notes.is_empty(), "{name}: {:?}", export.notes);
        home::write(out1.path(), &export).unwrap();

        let text = std::fs::read_to_string(out1.path().join("pack.json")).unwrap();
        assert!(
            !text.contains("/media/"),
            "{name}: a stored media address is left in pack.json"
        );
        assert!(!export.pack.pages.is_empty(), "{name}: no page exported");

        let (second, _d2) = seeded(out1.path()).await;
        let out2 = tempfile::tempdir().unwrap();
        home::write(out2.path(), &home::export(&second, "home").await.unwrap()).unwrap();

        let (a, b) = (tree(out1.path()), tree(out2.path()));
        assert_eq!(
            a.keys().collect::<Vec<_>>(),
            b.keys().collect::<Vec<_>>(),
            "{name}: the two trees hold different files"
        );
        assert_eq!(
            String::from_utf8_lossy(&a["pack.json"]),
            String::from_utf8_lossy(&b["pack.json"]),
            "{name}: pack.json differs after a round trip"
        );
        for (file, bytes) in &a {
            assert!(
                bytes == &b[file],
                "{name}: {file} differs after a round trip"
            );
        }
    }
}

#[tokio::test]
async fn an_unchanged_site_rewrites_nothing_and_a_change_shows_as_one_file() {
    let (state, _d) = seeded(&pack_dir("dental")).await;
    let out = tempfile::tempdir().unwrap();
    let first = home::write(out.path(), &home::export(&state, "home").await.unwrap()).unwrap();
    assert!(first.iter().all(|c| matches!(c, HomeChange::Wrote(_))));

    let again = home::write(out.path(), &home::export(&state, "home").await.unwrap()).unwrap();
    assert_eq!(again.len(), first.len());
    assert!(
        again.iter().all(|c| matches!(c, HomeChange::Kept(_))),
        "{again:?}"
    );

    // The owner renames the site: only pack.json changes.
    let mut actor = karb_core::auth::Actor::system();
    actor.perms = vec!["settings:write".into()];
    let ctx = karb_core::ctx::Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let (mut value, version) = state.settings.get("site").await.unwrap();
    value["name"] = "نام تازه".into();
    state
        .commands
        .run(
            &ctx,
            "settings.update",
            serde_json::json!({"group": "site", "value": value, "version": version}),
        )
        .await
        .unwrap();
    let after = home::write(out.path(), &home::export(&state, "home").await.unwrap()).unwrap();
    let wrote: Vec<_> = after
        .iter()
        .filter(|c| !matches!(c, HomeChange::Kept(_)))
        .collect();
    assert_eq!(wrote, vec![&HomeChange::Wrote("pack.json".into())]);
    let text = std::fs::read_to_string(out.path().join("pack.json")).unwrap();
    assert!(text.contains("نام تازه"));
}

#[tokio::test]
async fn no_row_of_a_business_reaches_the_tree() {
    // The dental pack seeds a clinic's rows (a location, providers, services).
    let (state, _d) = seeded(&pack_dir("dental")).await;
    let seeded_rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM pack_seed")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert!(
        seeded_rows > 0,
        "the pack seeds rows, or this test proves nothing"
    );
    let export = home::export(&state, "home").await.unwrap();
    assert!(export.pack.seed.is_empty());
    let json: serde_json::Value = serde_json::from_str(&export.pack_json().unwrap()).unwrap();
    assert!(json.get("seed").is_none());
}

#[tokio::test]
async fn a_file_the_export_dropped_is_removed_and_a_foreign_directory_is_refused() {
    let (state, _d) = seeded(&pack_dir("dental")).await;
    let export = home::export(&state, "home").await.unwrap();

    let out = tempfile::tempdir().unwrap();
    home::write(out.path(), &export).unwrap();
    std::fs::write(out.path().join("media/old.png"), b"stale").unwrap();
    std::fs::write(out.path().join("README.md"), b"mine").unwrap();
    let changes = home::write(out.path(), &export).unwrap();
    assert!(changes.contains(&HomeChange::Removed("media/old.png".into())));
    assert!(!out.path().join("media/old.png").exists());
    assert!(
        out.path().join("README.md").exists(),
        "a file outside the export is kept"
    );

    // An authored pack is never overwritten, nor its pictures removed.
    let authored = tempfile::tempdir().unwrap();
    for entry in ["pack.json", "media"] {
        let (from, to) = (pack_dir("dental").join(entry), authored.path().join(entry));
        if from.is_dir() {
            std::fs::create_dir(&to).unwrap();
            for f in std::fs::read_dir(&from).unwrap() {
                let f = f.unwrap();
                std::fs::copy(f.path(), to.join(f.file_name())).unwrap();
            }
        } else {
            std::fs::copy(&from, &to).unwrap();
        }
    }
    let before = tree(authored.path());
    let err = home::write(authored.path(), &export)
        .unwrap_err()
        .to_string();
    assert!(err.contains("holds another pack"), "{err}");
    assert!(
        before == tree(authored.path()),
        "an authored pack was changed"
    );

    // Nor is anything written through a link.
    #[cfg(unix)]
    {
        let elsewhere = tempfile::tempdir().unwrap();
        std::fs::write(elsewhere.path().join("keep.png"), b"keep").unwrap();
        let linked = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(elsewhere.path(), linked.path().join("media")).unwrap();
        assert!(home::write(linked.path(), &export).is_err());
        assert!(elsewhere.path().join("keep.png").exists());
    }

    let foreign = tempfile::tempdir().unwrap();
    std::fs::write(foreign.path().join("notes.txt"), b"x").unwrap();
    let err = home::write(foreign.path(), &export)
        .unwrap_err()
        .to_string();
    assert!(err.contains("not this home's export"), "{err}");
    assert!(!foreign.path().join("pack.json").exists());

    // A fresh repository is an empty directory as far as an export goes.
    let repo = tempfile::tempdir().unwrap();
    std::fs::create_dir(repo.path().join(".git")).unwrap();
    home::write(repo.path(), &export).unwrap();
    assert!(repo.path().join("pack.json").is_file());
}

/// Runs `name` as an actor holding `perms`.
async fn run(
    state: &AppState,
    perms: &[&str],
    name: &str,
    input: serde_json::Value,
) -> serde_json::Value {
    let mut actor = karb_core::auth::Actor::system();
    actor.perms = perms.iter().map(|p| (*p).to_owned()).collect();
    let ctx = karb_core::ctx::Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    state.commands.run(&ctx, name, input).await.unwrap()
}

#[tokio::test]
async fn a_private_file_and_the_logo_never_reach_the_tree() {
    use karb_core::storage::{Kind, SITE_SUBJECT};
    let (state, _d) = seeded(&pack_dir("dental")).await;
    let ctx = karb_core::ctx::Ctx {
        lang: None,
        actor: karb_core::auth::Actor::system(),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    };
    let secret = b"a visitor's upload".to_vec();
    let store = &state.files.storage;
    // Someone's own file, and a site file that is not public media.
    let theirs = store
        .put_small(
            &ctx,
            "visitor-1",
            Kind::File,
            "scan.pdf",
            "application/pdf",
            secret.clone(),
        )
        .await
        .unwrap();
    let private = store
        .put_small(
            &ctx,
            SITE_SUBJECT,
            Kind::File,
            "contract.pdf",
            "application/pdf",
            secret.clone(),
        )
        .await
        .unwrap();

    // A post that points at both, and a site whose logo is a stored file.
    let body = format!("[a](/media/{}) [b](/media/{})", theirs.id, private.id);
    run(
        &state,
        &["post:write"],
        "post.create",
        serde_json::json!({"data": {"slug": "leak", "title": "t", "body": body, "published": false, "published_at": null}}),
    )
    .await;
    let (mut site, version) = state.settings.get("site").await.unwrap();
    site["logo_file"] = private.id.clone().into();
    run(
        &state,
        &["settings:write"],
        "settings.update",
        serde_json::json!({"group": "site", "value": site, "version": version}),
    )
    .await;

    let export = home::export(&state, "home").await.unwrap();
    assert!(
        export.media.values().all(|bytes| *bytes != secret),
        "a file that is not the site's public media was exported"
    );
    assert!(
        !export
            .media
            .keys()
            .any(|n| n.contains("scan") || n.contains("contract"))
    );
    let post = export.pack.posts.iter().find(|p| p.slug == "leak").unwrap();
    assert_eq!(post.body, body, "the references are kept as stored");
    assert!(export.pack.site.as_ref().unwrap().logo_file.is_none());
    let notes = export.notes.join("\n");
    assert_eq!(
        notes.matches("not a media file of the site").count(),
        2,
        "{notes}"
    );
    assert!(notes.contains("site logo"), "{notes}");
    for word in [
        theirs.id.as_str(),
        private.id.as_str(),
        "scan.pdf",
        "contract.pdf",
    ] {
        assert!(!notes.contains(word), "a note names a file");
    }
}
