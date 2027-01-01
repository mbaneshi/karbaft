//! `karb home export` (home design, slice S2): the site's definition as
//! files made for git. The export is the same bytes twice, carries no
//! personal data and no withheld settings group, and touches only the files
//! it owns.

use assert_cmd::Command;
use karb_core::auth::Actor;
use karb_core::clock::SystemClock;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::module_db::Read;
use karb_server::app::{AppState, build_app};
use karb_server::home::{self, Change, RECORD_TYPES, SETTINGS_GROUPS};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

/// Record types of this build that are **not** exported, each with its
/// reason. A new type must be added here or to `home::RECORD_TYPES`: the
/// test below fails until someone decides.
const WITHHELD_TYPES: &[(&str, &str)] = &[
    (
        "tool",
        "no visitor reads it: it is the business's own stock",
    ),
    ("loan", "who has a tool, and their phone"),
    ("tool_request", "a visitor's name and phone"),
    (
        "availability_override",
        "a staff member's absences and a free note",
    ),
    ("availability_rule", "a staff member's working hours"),
    ("booking", "a visitor's name and mobile"),
    (
        "channel_profile",
        "where the owner's posts are sent, with an internal note on tone",
    ),
    ("channels_message", "what customers and the business wrote"),
    (
        "channels_thread",
        "who a business talks to, by phone or Bale",
    ),
    ("crm_activity", "what was said to and by a contact"),
    ("crm_business", "a prospect or customer"),
    ("crm_contact", "a person"),
    ("crm_growth_asset", "sales material tied to prospects"),
    (
        "crm_offer_reply",
        "a client's answer to an offer made to them",
    ),
    ("crm_opportunity", "a deal with a named party"),
    ("crm_outreach_draft", "a message to a named person"),
    ("crm_outreach_settings", "the sender's contact details"),
    ("crm_site_audit", "an audit of a prospect's website"),
    ("fleet_customer_site", "the operator's customers"),
    ("fleet_demo", "the operator's public demos"),
    ("fleet_site_request", "a requester's name and mobile"),
    ("kb_source", "uploaded documents, not reviewed for export"),
    ("lead", "a visitor's name, phone and message"),
    ("provider", "a staff member's name, title and photo"),
    ("provider_service", "tied to a staff member"),
    (
        "resource_unit",
        "its label can be a staff member's name, like a provider's",
    ),
    ("shop_order", "a buyer's name, mobile and address"),
    (
        "shop_payment_claim",
        "a buyer's word about a payment: card digits or a tracking number",
    ),
    ("shop_request", "a buyer's name and phone"),
    (
        "charges_building",
        "the owner's own property and tenants' business",
    ),
    (
        "charges_unit",
        "the owner's own property and tenants' business",
    ),
    ("charges_tenant", "a tenant's name and phone"),
    ("charges_lease", "who rents what, and for how much"),
    (
        "shop_settings",
        "the owner's bank card number and the name on it",
    ),
    (
        "studio_composition",
        "drafts of social pictures, not what the site shows",
    ),
    ("work_task", "a task's free text may name a person"),
];

/// Settings groups that are **not** exported, each with its reason.
const WITHHELD_GROUPS: &[(&str, &str)] = &[
    ("ai", "provider choices kept with the operator"),
    (
        "brain",
        "an internal profile: tone, audience, notes on services",
    ),
    ("control_room", "the operator's fleet settings"),
    ("notify", "the owner's alert targets"),
    (
        "task_rules",
        "which tasks the owner asks for; nothing a visitor sees",
    ),
];

async fn site() -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    (state, dir)
}

/// Puts one row of `type_` straight into its table.
async fn put_row(state: &AppState, type_: &str, id: &str, data: Value) {
    let def = state.modules.entity(type_).expect("type in this build");
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO {} (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, '', '2026-12-22T00:00:00Z', '2026-12-22T00:00:00Z')",
        def.table
    )))
    .bind(id)
    .bind(data.to_string())
    .execute(&state.pool)
    .await
    .unwrap();
}

async fn put_setting(state: &AppState, group: &str, value: Value) {
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES (?, ?, 1)
           ON CONFLICT("group") DO UPDATE SET value = excluded.value"#,
    )
    .bind(group)
    .bind(value.to_string())
    .execute(&state.pool)
    .await
    .unwrap();
}

/// Every file under `dir`, relative path to bytes.
fn read_all(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, at: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let rel = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(rel, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

fn paths(changes: &[Change]) -> Vec<String> {
    changes.iter().map(ToString::to_string).collect()
}

#[tokio::test]
async fn a_second_export_changes_nothing_and_writes_nothing() {
    let (state, _d) = site().await;
    put_row(
        &state,
        "faq_item",
        "f1",
        json!({"question": "ساعت کار؟", "answer": "۹ تا ۱۷", "published": true}),
    )
    .await;
    let out = tempfile::tempdir().unwrap();

    let first = home::export(&state, out.path(), false).await.unwrap();
    assert!(paths(&first).contains(&"+ records/faq_item/f1.json".to_owned()));
    assert!(paths(&first).contains(&"+ HEAD.json".to_owned()));
    assert!(paths(&first).contains(&"+ modules.json".to_owned()));
    let before = read_all(out.path());

    // The event log moves (a lead arrives); the definition does not.
    sqlx::query(
        "INSERT INTO event_log (id, at, entity_type, entity_id, event, prev_hash, hash)
         SELECT 'x-' || COALESCE(MAX(seq), 0), '2026-12-22T00:00:01Z', 'lead', 'l1', 'lead.created',
                COALESCE((SELECT hash FROM event_log ORDER BY seq DESC LIMIT 1), ''), 'moved'
         FROM event_log",
    )
    .execute(&state.pool)
    .await
    .unwrap();

    let second = home::export(&state, out.path(), false).await.unwrap();
    assert_eq!(second, vec![], "an unchanged site exports no change");
    assert_eq!(
        read_all(out.path()),
        before,
        "and not one byte is rewritten"
    );
}

#[tokio::test]
async fn a_change_rewrites_its_file() {
    let (state, _d) = site().await;
    put_row(
        &state,
        "faq_item",
        "f1",
        json!({"question": "q", "answer": "a", "published": true}),
    )
    .await;
    let out = tempfile::tempdir().unwrap();
    home::export(&state, out.path(), false).await.unwrap();

    let def = state.modules.entity("faq_item").unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE {} SET data = ? WHERE id = 'f1'",
        def.table
    )))
    .bind(json!({"question": "q", "answer": "b", "published": true}).to_string())
    .execute(&state.pool)
    .await
    .unwrap();

    let dry = home::export(&state, out.path(), true).await.unwrap();
    assert_eq!(
        paths(&dry),
        ["~ records/faq_item/f1.json", "~ MANIFEST.json"]
    );
    let file = out.path().join("records/faq_item/f1.json");
    assert!(
        std::fs::read_to_string(&file).unwrap().contains("\"a\""),
        "a dry run writes nothing"
    );

    let real = home::export(&state, out.path(), false).await.unwrap();
    assert_eq!(real, dry);
    let text = std::fs::read_to_string(&file).unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        v,
        json!({"id": "f1", "type": "faq_item", "data": {"question": "q", "answer": "b", "published": true}})
    );
    assert!(
        text.find("\"data\"").unwrap() < text.find("\"id\"").unwrap()
            && text.find("\"answer\"").unwrap() < text.find("\"question\"").unwrap(),
        "keys are sorted: {text}"
    );
}

#[tokio::test]
async fn personal_data_and_withheld_settings_never_reach_the_tree() {
    let (state, _d) = site().await;
    // `lead` is absent from a build without the leads module; `crm_contact`
    // is in every build.
    let mut seeded = 0;
    for type_ in ["lead", "crm_contact"] {
        if state.modules.entity(type_).is_some() {
            put_row(
                &state,
                type_,
                "l1",
                json!({"name": "نام-محرمانه", "phone": "09120000000", "message": "پیام-محرمانه"}),
            )
            .await;
            seeded += 1;
        }
    }
    assert!(seeded > 0, "no personal type in this build to test with");
    put_setting(&state, "notify", json!({"phone": "09129999999"})).await;
    put_setting(&state, "site", json!({"name": "کلینیک نمونه"})).await;
    // A group no list has ever seen is not exported either.
    put_setting(&state, "zz_unlisted", json!({"token": "09129999999"})).await;

    let tree = home::tree(&state).await.unwrap();
    assert!(tree.contains_key("settings/site.json"));
    assert!(!tree.contains_key("settings/notify.json"));
    assert!(
        tree.keys().all(|p| !p.contains("lead")),
        "{:?}",
        tree.keys()
    );
    for (path, bytes) in &tree {
        let text = String::from_utf8_lossy(bytes);
        let planted = ["نام-محرمانه", "09120000000", "پیام-محرمانه", "09129999999"];
        for (n, planted) in planted.iter().enumerate() {
            assert!(!text.contains(*planted), "{path} holds planted value {n}");
        }
    }
}

#[tokio::test]
async fn a_key_the_build_does_not_have_reaches_no_file() {
    let (state, _d) = site().await;
    let page = json!({"title": "t", "slug": "about", "published": true, "later": "mark-1"});
    put_row(&state, "page", "p1", page).await;
    put_setting(&state, "site", json!({"name": "n", "later": "mark-2"})).await;

    let tree = home::tree(&state).await.unwrap();
    assert!(tree.contains_key("records/page/p1.json"));
    assert!(tree.contains_key("settings/site.json"));
    for (path, bytes) in &tree {
        let text = String::from_utf8_lossy(bytes);
        assert!(!text.contains("mark-"), "{path}");
    }
}

#[tokio::test]
async fn a_removed_row_removes_its_file_and_foreign_files_stay() {
    let (state, _d) = site().await;
    put_row(
        &state,
        "faq_item",
        "f1",
        json!({"question": "q", "answer": "a", "published": true}),
    )
    .await;
    let out = tempfile::tempdir().unwrap();
    home::export(&state, out.path(), false).await.unwrap();

    std::fs::create_dir_all(out.path().join(".git")).unwrap();
    std::fs::write(out.path().join(".git/config"), "[core]\n").unwrap();
    std::fs::write(out.path().join("home.toml"), "kind = \"business\"\n").unwrap();

    let def = state.modules.entity("faq_item").unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!("DELETE FROM {}", def.table)))
        .execute(&state.pool)
        .await
        .unwrap();

    let changes = home::export(&state, out.path(), false).await.unwrap();
    assert_eq!(
        paths(&changes),
        ["- records/faq_item/f1.json", "~ MANIFEST.json"]
    );
    assert!(
        !out.path().join("records/faq_item").exists(),
        "the empty directory goes too"
    );
    assert!(out.path().join(".git/config").exists());
    assert!(out.path().join("home.toml").exists());
}

#[tokio::test]
async fn an_id_cannot_write_outside_its_directory() {
    let (state, _d) = site().await;
    put_row(
        &state,
        "faq_item",
        "../../escape",
        json!({"question": "q", "answer": "a", "published": true}),
    )
    .await;
    let tree = home::tree(&state).await.unwrap();
    assert!(
        tree.contains_key("records/faq_item/%2E.%2F..%2Fescape.json"),
        "{:?}",
        tree.keys()
    );
    assert!(tree.keys().all(|p| !p.split('/').any(|part| part == "..")));
}

#[tokio::test]
async fn every_type_and_group_of_the_build_is_exported_or_withheld_by_name() {
    let (state, _d) = site().await;
    let list = state.modules.list();
    for module in list.as_array().unwrap() {
        for entity in module["entities"].as_array().unwrap() {
            let type_ = entity["type"].as_str().unwrap();
            let exported = RECORD_TYPES.contains(&type_);
            let withheld = WITHHELD_TYPES.iter().any(|(t, _)| *t == type_);
            assert!(
                exported != withheld,
                "decide for record type `{type_}`: add it to home::RECORD_TYPES or to WITHHELD_TYPES (never both)"
            );
            if exported {
                let def = state.modules.entity(type_).unwrap();
                assert!(
                    def.retention_days.is_none() && def.intake_fields.is_empty(),
                    "`{type_}` holds personal data and is on the export list"
                );
            }
        }
        for group in module["settings"].as_array().unwrap() {
            let group = group["group"].as_str().unwrap();
            let exported = SETTINGS_GROUPS.contains(&group);
            let withheld = WITHHELD_GROUPS.iter().any(|(g, _)| *g == group);
            assert!(
                exported != withheld,
                "decide for settings group `{group}`: add it to home::SETTINGS_GROUPS or to WITHHELD_GROUPS (never both)"
            );
        }
    }
}

#[tokio::test]
async fn the_command_prints_each_change_and_then_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("site.toml");
    std::fs::write(
        &cfg,
        format!(
            "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
            dir.path().join("data")
        ),
    )
    .unwrap();
    let karb = || Command::cargo_bin("karb").unwrap();
    karb()
        .args(["migrate", "--config"])
        .arg(&cfg)
        .assert()
        .success();
    let out = dir.path().join("repo");

    let first = karb()
        .args(["home", "export", "--config"])
        .arg(&cfg)
        .arg("--dir")
        .arg(&out)
        .assert()
        .success();
    let text = String::from_utf8(first.get_output().stdout.clone()).unwrap();
    assert!(text.contains("+ modules.json"), "{text}");
    assert!(text.contains("+ HEAD.json"), "{text}");
    assert!(out.join("definitions/page.json").is_file());

    let second = karb()
        .args(["home", "export", "--config"])
        .arg(&cfg)
        .arg("--dir")
        .arg(&out)
        .assert()
        .success();
    assert_eq!(
        String::from_utf8(second.get_output().stdout.clone()).unwrap(),
        ""
    );
}

#[tokio::test]
async fn a_directory_that_is_not_an_earlier_export_is_left_alone() {
    let (state, _d) = site().await;
    let out = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(out.path().join("settings")).unwrap();
    std::fs::write(out.path().join("settings/mine.json"), "{}\n").unwrap();

    let err = home::export(&state, out.path(), false).await.unwrap_err();
    assert!(err.to_string().contains("not an earlier export"), "{err}");
    assert_eq!(
        read_all(out.path()).len(),
        1,
        "nothing was written or removed"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn a_symbolic_link_in_the_directory_is_refused() {
    let (state, _d) = site().await;
    let out = tempfile::tempdir().unwrap();
    home::export(&state, out.path(), false).await.unwrap();
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("victim.json");
    std::fs::write(&target, "keep\n").unwrap();
    std::os::unix::fs::symlink(&target, out.path().join("definitions/link.json")).unwrap();

    let err = home::export(&state, out.path(), false).await.unwrap_err();
    assert!(err.to_string().contains("symbolic link"), "{err}");
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "keep\n");
}

#[tokio::test]
async fn drafts_and_internal_notes_stay_home() {
    let (state, _d) = site().await;
    put_row(
        &state,
        "faq_item",
        "live",
        json!({"question": "q", "answer": "a", "published": true}),
    )
    .await;
    put_row(
        &state,
        "faq_item",
        "draft",
        json!({"question": "q", "answer": "a", "published": false}),
    )
    .await;
    put_row(
        &state,
        "faq_item",
        "unmarked",
        json!({"question": "q", "answer": "a"}),
    )
    .await;
    put_setting(&state, "brain", json!({"tone": "internal-tone"})).await;
    let with_note = state.modules.entity("redirects_rule").is_some();
    if with_note {
        put_row(
            &state,
            "redirects_rule",
            "r1",
            json!({"from": "/old", "to": "/new", "note": "internal-note"}),
        )
        .await;
    }

    let tree = home::tree(&state).await.unwrap();
    assert!(tree.contains_key("records/faq_item/live.json"));
    assert!(!tree.contains_key("records/faq_item/draft.json"));
    assert!(!tree.contains_key("records/faq_item/unmarked.json"));
    assert!(!tree.contains_key("settings/brain.json"));
    if with_note {
        let rule = String::from_utf8(tree["records/redirects_rule/r1.json"].clone()).unwrap();
        assert!(rule.contains("/old") && !rule.contains("note"), "{rule}");
    }
}

async fn put_translation(state: &AppState, type_: &str, id: &str, lang: &str, published: bool) {
    sqlx::query(
        "INSERT INTO translation
             (target_type, target_id, lang, data, published, updated_at, updated_by)
         VALUES (?, ?, ?, '{}', ?, '2026-12-22T00:00:00Z', 'test')",
    )
    .bind(type_)
    .bind(id)
    .bind(lang)
    .bind(published)
    .execute(&state.pool)
    .await
    .unwrap();
}

#[cfg(unix)]
#[tokio::test]
async fn a_temporary_name_is_never_followed() {
    let (state, _d) = site().await;
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("victim");
    std::fs::write(&target, "keep\n").unwrap();
    let out = tempfile::tempdir().unwrap();
    for name in ["modules.json.tmp", "HEAD.json.tmp", "MANIFEST.json.tmp"] {
        std::os::unix::fs::symlink(&target, out.path().join(name)).unwrap();
    }

    home::export(&state, out.path(), false).await.unwrap();

    assert_eq!(std::fs::read_to_string(&target).unwrap(), "keep\n");
    for name in ["modules.json", "HEAD.json", "MANIFEST.json"] {
        let meta = std::fs::symlink_metadata(out.path().join(name)).unwrap();
        assert!(meta.is_file(), "{name} is a regular file");
    }
}

#[cfg(unix)]
#[tokio::test]
async fn a_link_at_the_progress_marker_is_refused() {
    let (state, _d) = site().await;
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("victim");
    std::fs::write(&target, "keep\n").unwrap();
    let out = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(&target, out.path().join(".export-in-progress")).unwrap();

    let err = home::export(&state, out.path(), false).await.unwrap_err();
    assert!(err.to_string().contains("symbolic link"), "{err}");
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "keep\n");
}

#[tokio::test]
async fn an_interrupted_first_export_can_be_run_again() {
    let (state, _d) = site().await;
    put_row(
        &state,
        "faq_item",
        "f1",
        json!({"question": "q", "answer": "a", "published": true}),
    )
    .await;
    let out = tempfile::tempdir().unwrap();
    // A directory in the way of the last file stops the run just before it.
    let in_the_way = out.path().join("HEAD.json.tmp");
    std::fs::create_dir(&in_the_way).unwrap();
    home::export(&state, out.path(), false).await.unwrap_err();
    assert!(out.path().join("records/faq_item/f1.json").is_file());
    assert!(!out.path().join("HEAD.json").exists());
    std::fs::remove_dir(&in_the_way).unwrap();
    // As a kill between the write and the rename would leave it.
    std::fs::write(out.path().join("records/faq_item/f1.json.tmp"), "half").unwrap();

    home::export(&state, out.path(), false).await.unwrap();

    assert!(out.path().join("HEAD.json").is_file());
    assert!(!out.path().join("records/faq_item/f1.json.tmp").exists());
    assert!(!out.path().join(".export-in-progress").exists());
}

#[tokio::test]
async fn record_files_of_a_type_this_build_does_not_have_are_kept() {
    let (state, _d) = site().await;
    let out = tempfile::tempdir().unwrap();
    home::export(&state, out.path(), false).await.unwrap();
    // As a newer binary, with one more record type, would have written them.
    let kept = [
        "definitions/zz_newer.json",
        "records/zz_newer/a.json",
        "translations/en/zz_newer/a.json",
    ];
    for rel in kept {
        let path = out.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "{}\n").unwrap();
    }

    let changes = home::export(&state, out.path(), false).await.unwrap();

    assert_eq!(paths(&changes), ["~ MANIFEST.json"]);
    for rel in kept {
        assert!(out.path().join(rel).is_file(), "{rel}");
    }
    assert_manifest_matches(out.path());
}

#[tokio::test]
async fn rows_that_point_at_something_unpublished_stay_home() {
    let (state, _d) = site().await;
    let has = |t: &str| state.modules.entity(t).is_some();
    for (id, slug, published) in [
        ("p1", "live", true),
        ("p2", "secret", false),
        ("p3", "home", true),
    ] {
        put_row(
            &state,
            "page",
            id,
            json!({"slug": slug, "title": "t", "doc": {}, "published": published}),
        )
        .await;
    }
    for (id, slug, published) in [("n1", "news", true), ("n2", "soon", false)] {
        put_row(
            &state,
            "post",
            id,
            json!({"slug": slug, "title": "t", "body": "b", "published": published}),
        )
        .await;
    }
    // `(type, id, data, exported)`
    let mut rows: Vec<(&str, &str, Value, bool)> = vec![];
    if has("shop_product") {
        for (id, published) in [("c1", true), ("c2", false)] {
            put_row(
                &state,
                "shop_category",
                id,
                json!({"slug": id, "name": "n", "published": published}),
            )
            .await;
        }
        for (id, category, published, exported) in [
            ("shown", "c1", true, true),
            ("draft", "c1", false, false),
            ("hidden-category", "c2", true, false),
        ] {
            let data =
                json!({"slug": id, "name": "n", "category": category, "published": published});
            rows.push(("shop_product", id, data, exported));
        }
    }
    if has("seo_meta") {
        for (id, address, canonical, exported) in [
            ("s-live", "/live", "", true),
            ("s-home", "/", "", true),
            ("s-blog", "/blog/news", "", true),
            ("s-module", "/products", "", true),
            ("s-page", "/Secret/", "", false),
            ("s-encoded", "/%73ecret", "", false),
            ("s-lang", "/en/secret", "", false),
            ("s-post", "/blog/soon", "", false),
            ("s-alias", "/old/secret", "", false),
            ("s-canonical", "/live-2", "/secret", false),
            ("s-full", "/live-3", "http://localhost:8080/secret", false),
            // Without the shop nobody can say, and nothing new is written.
            ("s-product", "/products/draft", "", false),
        ] {
            let mut data = json!({"address": address, "title": "t", "canonical": canonical});
            if id == "s-full" {
                let base = state.config.base_url.as_str().trim_end_matches('/');
                data["canonical"] = json!(format!("{base}/secret"));
            }
            rows.push(("seo_meta", id, data, exported));
        }
    }
    if has("alias") {
        for (id, path, kind, target, exported) in [
            ("a-live", "/old/live", "page", "live", true),
            ("a-post", "/old/news", "post", "news", true),
            ("a-page", "/old/secret", "page", "secret", false),
            ("a-draft", "/old/soon", "post", "soon", false),
            ("a-none", "/old/gone", "page", "no-such", false),
            ("a-address", "/secret", "page", "live", false),
        ] {
            let data = json!({"path": path, "kind": kind, "target": target});
            rows.push(("alias", id, data, exported));
        }
    }
    if has("redirects_rule") {
        for (id, from, to, kind, exported) in [
            ("r-ok", "/was", "/live", "moved", true),
            ("r-module", "/was-shop", "/products", "moved", true),
            ("r-wild", "/articles/*", "/blog/*", "moved", true),
            ("r-gone", "/dead", "", "gone", true),
            ("r-to", "/was-secret", "/secret", "moved", false),
            ("r-from", "/blog/soon", "/live", "moved", false),
            ("r-chain", "/first", "/was-secret", "moved", false),
        ] {
            let data = json!({"from": from, "to": to, "kind": kind});
            rows.push(("redirects_rule", id, data, exported));
        }
    }
    for (type_, id, data, _) in &rows {
        put_row(&state, type_, id, data.clone()).await;
    }

    let tree = home::tree(&state).await.unwrap();
    for (type_, id, _, exported) in &rows {
        assert_eq!(
            tree.contains_key(&format!("records/{type_}/{id}.json")),
            *exported,
            "{type_} {id}"
        );
    }
}

#[tokio::test]
async fn inactive_rows_and_what_points_at_them_stay_home() {
    let (state, _d) = site().await;
    if state.modules.entity("service").is_none() {
        return;
    }
    put_row(&state, "location", "l1", json!({"name": "n"})).await;
    put_row(
        &state,
        "resource_pool",
        "rp",
        json!({"name": "n", "location": "l1"}),
    )
    .await;
    put_row(
        &state,
        "resource_unit",
        "u1",
        json!({"pool": "rp", "label": "برچسب-کارمند", "active": true}),
    )
    .await;
    for (id, active) in [("on", true), ("off", false)] {
        put_row(
            &state,
            "service",
            id,
            json!({"name": "n", "location": "l1", "active": active}),
        )
        .await;
        put_row(
            &state,
            "service_requirement",
            id,
            json!({"service": id, "pool": "rp", "quantity": 1}),
        )
        .await;
    }

    let tree = home::tree(&state).await.unwrap();
    for rel in [
        "records/service/on.json",
        "records/service_requirement/on.json",
        "records/resource_pool/rp.json",
    ] {
        assert!(tree.contains_key(rel), "{rel}");
    }
    assert!(!tree.contains_key("records/service/off.json"));
    assert!(!tree.contains_key("records/service_requirement/off.json"));
    assert!(tree.keys().all(|p| !p.contains("resource_unit")));
}

#[tokio::test]
async fn an_exported_type_refers_only_to_exported_types() {
    let (state, _d) = site().await;
    for type_ in RECORD_TYPES {
        let Some(def) = state.modules.entity(type_) else {
            continue;
        };
        for (field, schema) in def.schema["properties"].as_object().unwrap() {
            if let Some(target) = schema["x-ref"].as_str() {
                assert!(
                    RECORD_TYPES.contains(&target),
                    "`{type_}.{field}` points at `{target}`, which is not exported"
                );
            }
        }
    }
}

#[tokio::test]
async fn the_rows_of_a_switched_off_module_are_kept() {
    let (state, _d) = site().await;
    put_row(
        &state,
        "faq_item",
        "f1",
        json!({"question": "q", "answer": "a", "published": true}),
    )
    .await;
    let mut actor = Actor::system();
    actor.perms = vec!["modules:write".into()];
    let ctx = Ctx {
        lang: None,
        actor,
        clock: Arc::new(SystemClock),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    state
        .commands
        .run(
            &ctx,
            "modules.set_enabled",
            json!({"module": "faq", "enabled": false}),
        )
        .await
        .unwrap();
    assert!(!state.modules.is_enabled("faq"));

    let tree = home::tree(&state).await.unwrap();
    assert!(tree.contains_key("records/faq_item/f1.json"));
}

#[tokio::test]
async fn only_published_translations_of_exported_rows_are_exported() {
    let (state, _d) = site().await;
    for (id, published) in [("p1", true), ("p2", false)] {
        put_row(
            &state,
            "page",
            id,
            json!({"slug": id, "title": "t", "doc": {}, "published": published}),
        )
        .await;
    }
    put_translation(&state, "page", "p1", "en", true).await;
    put_translation(&state, "page", "p1", "ar", false).await;
    put_translation(&state, "page", "p2", "en", true).await;
    put_translation(&state, "page", "no-such-row", "en", true).await;

    let tree = home::tree(&state).await.unwrap();
    let translations: Vec<&str> = tree
        .keys()
        .map(String::as_str)
        .filter(|p| p.starts_with("translations/"))
        .collect();
    assert_eq!(translations, ["translations/en/page/p1.json"]);
}

#[tokio::test]
async fn an_export_writes_no_event() {
    let (state, _d) = site().await;
    let head = || async {
        sqlx::query_as::<_, (i64, String)>(
            "SELECT seq, hash FROM event_log ORDER BY seq DESC LIMIT 1",
        )
        .fetch_optional(&state.pool)
        .await
        .unwrap()
    };
    let before = head().await;
    let out = tempfile::tempdir().unwrap();

    home::export(&state, out.path(), false).await.unwrap();

    assert_eq!(head().await, before);
}

#[tokio::test]
async fn a_published_product_in_an_unpublished_category_stays_home() {
    let (state, _d) = site().await;
    if state.modules.entity("shop_product").is_none() {
        return;
    }
    put_row(
        &state,
        "shop_category",
        "c1",
        json!({"slug": "c1", "name": "n", "published": false}),
    )
    .await;
    put_row(
        &state,
        "shop_product",
        "s1",
        json!({"slug": "s1", "name": "n", "category": "c1", "published": true}),
    )
    .await;
    put_translation(&state, "shop_product", "s1", "en", true).await;

    let tree = home::tree(&state).await.unwrap();

    assert!(
        tree.keys()
            .all(|p| !p.ends_with("/s1.json") && !p.ends_with("/c1.json")),
        "{:?}",
        tree.keys()
    );
}

#[tokio::test]
async fn an_unpublished_translation_keeps_its_address_home() {
    let (state, _d) = site().await;
    if state.modules.entity("seo_meta").is_none()
        || state.modules.entity("redirects_rule").is_none()
    {
        return;
    }
    for (id, slug) in [("h", "home"), ("p1", "about")] {
        put_row(
            &state,
            "page",
            id,
            json!({"slug": slug, "title": "t", "doc": {}, "published": true}),
        )
        .await;
    }
    put_row(
        &state,
        "post",
        "n1",
        json!({"slug": "news", "title": "t", "body": "b", "published": true}),
    )
    .await;
    put_translation(&state, "page", "p1", "en", true).await;
    put_translation(&state, "page", "p1", "ar", false).await;
    for (id, address) in [
        ("s-en", "/en/about"),
        ("s-ar", "/ar/about"),
        ("s-post", "/en/blog/news"),
        ("s-base", "/about"),
    ] {
        put_row(&state, "seo_meta", id, json!({"address": address})).await;
    }
    for (id, to) in [("r-page", "/ar/about"), ("r-post", "/en/blog/news")] {
        let data = json!({"from": format!("/was-{id}"), "to": to, "kind": "moved"});
        put_row(&state, "redirects_rule", id, data).await;
    }
    let exported = |tree: &BTreeMap<String, Vec<u8>>| -> Vec<String> {
        tree.keys()
            .filter_map(|p| {
                p.strip_prefix("records/seo_meta/")
                    .or_else(|| p.strip_prefix("records/redirects_rule/"))
            })
            .map(|f| f.trim_end_matches(".json").to_owned())
            .collect()
    };

    // Switched off after it had translations: old addresses redirect, so
    // only the SEO rows stay home.
    let tree = home::tree(&state).await.unwrap();
    assert_eq!(exported(&tree), ["r-page", "r-post", "s-base", "s-en"]);

    // Switched on but not live yet: every untranslated address answers 404.
    put_setting(&state, "languages", json!({"enabled": ["ar", "en"]})).await;
    let tree = home::tree(&state).await.unwrap();
    assert_eq!(exported(&tree), ["s-base", "s-en"]);

    // Arabic goes live: its untranslated page address now sends the visitor
    // to the base page, so the redirect to it stays; the SEO row does not.
    put_translation(&state, "page", "h", "ar", true).await;
    put_translation(&state, "settings", "site", "ar", true).await;
    put_translation(&state, "settings", "chrome", "ar", true).await;
    let tree = home::tree(&state).await.unwrap();
    assert_eq!(exported(&tree), ["r-page", "s-base", "s-en"]);
}

/// The stored rows of the real types: what each lacks decides whether it
/// leaves.
#[tokio::test]
async fn a_row_whose_state_or_parent_is_unknown_stays_home() {
    let (state, _d) = site().await;
    if state.modules.entity("service").is_none() {
        return;
    }
    put_row(&state, "location", "l1", json!({"name": "n"})).await;
    // `(id, data, exported)`
    let services = [
        // No `active`: the site reads it as active.
        ("plain", json!({"name": "n", "location": "l1"}), true),
        (
            "null-active",
            json!({"name": "n", "location": "l1", "active": null}),
            false,
        ),
        ("no-location", json!({"name": "n"}), false),
        (
            "null-location",
            json!({"name": "n", "location": null}),
            false,
        ),
        ("odd-location", json!({"name": "n", "location": 1}), false),
    ];
    for (id, data, _) in &services {
        put_row(&state, "service", id, data.clone()).await;
    }

    let tree = home::tree(&state).await.unwrap();

    for (id, _, exported) in &services {
        assert_eq!(
            tree.contains_key(&format!("records/service/{id}.json")),
            *exported,
            "{id}"
        );
    }
}

/// The manifest names every other file in `dir`, each with its SHA-256.
fn assert_manifest_matches(dir: &Path) {
    let mut on_disk = read_all(dir);
    let manifest = on_disk.remove("MANIFEST.json").expect("MANIFEST.json");
    let manifest: Value = serde_json::from_slice(&manifest).unwrap();
    let files: BTreeMap<String, String> = on_disk
        .iter()
        .map(|(path, bytes)| {
            let hex = Sha256::digest(bytes)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            (path.clone(), hex)
        })
        .collect();
    assert_eq!(
        manifest,
        json!({"format": 1, "count": files.len(), "files": files})
    );
}

#[tokio::test]
async fn the_manifest_lists_every_file_with_its_hash() {
    let (state, _d) = site().await;
    put_row(
        &state,
        "faq_item",
        "f1",
        json!({"question": "q", "answer": "a", "published": true}),
    )
    .await;
    let out = tempfile::tempdir().unwrap();

    let changes = home::export(&state, out.path(), false).await.unwrap();

    assert_eq!(
        paths(&changes).last().map(String::as_str),
        Some("+ MANIFEST.json")
    );
    assert!(out.path().join("HEAD.json").is_file());
    assert_manifest_matches(out.path());
}

#[tokio::test]
async fn the_manifest_is_written_after_everything_else() {
    let (state, _d) = site().await;
    let out = tempfile::tempdir().unwrap();
    let in_the_way = out.path().join("MANIFEST.json.tmp");
    std::fs::create_dir(&in_the_way).unwrap();

    home::export(&state, out.path(), false).await.unwrap_err();

    assert!(out.path().join("HEAD.json").is_file());
    assert!(!out.path().join("MANIFEST.json").exists());
    std::fs::remove_dir(&in_the_way).unwrap();
    home::export(&state, out.path(), false).await.unwrap();
    assert!(!out.path().join(".export-in-progress").exists());
    assert_manifest_matches(out.path());
}

#[tokio::test]
async fn an_earlier_export_without_a_manifest_gets_one() {
    let (state, _d) = site().await;
    let out = tempfile::tempdir().unwrap();
    home::export(&state, out.path(), false).await.unwrap();
    std::fs::remove_file(out.path().join("MANIFEST.json")).unwrap();
    // A head that differs from the log's: only another change rewrites it.
    std::fs::write(out.path().join("HEAD.json"), "{}\n").unwrap();
    let before = read_all(out.path());

    let dry = home::export(&state, out.path(), true).await.unwrap();
    assert_eq!(paths(&dry), ["+ MANIFEST.json"]);
    assert_eq!(read_all(out.path()), before, "a dry run writes nothing");

    let real = home::export(&state, out.path(), false).await.unwrap();
    assert_eq!(real, dry);
    assert_manifest_matches(out.path());
    assert_eq!(
        home::export(&state, out.path(), false).await.unwrap(),
        vec![]
    );
}

#[tokio::test]
async fn a_manifest_alone_does_not_make_an_earlier_export() {
    let (state, _d) = site().await;
    let out = tempfile::tempdir().unwrap();
    home::export(&state, out.path(), false).await.unwrap();
    std::fs::remove_file(out.path().join("HEAD.json")).unwrap();
    let before = read_all(out.path());

    let err = home::export(&state, out.path(), false).await.unwrap_err();

    assert!(err.to_string().contains("not an earlier export"), "{err}");
    assert_eq!(read_all(out.path()), before);
}

#[cfg(unix)]
#[tokio::test]
async fn a_link_at_the_manifest_is_refused() {
    let (state, _d) = site().await;
    let out = tempfile::tempdir().unwrap();
    home::export(&state, out.path(), false).await.unwrap();
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("victim");
    std::fs::write(&target, "keep\n").unwrap();
    std::fs::remove_file(out.path().join("MANIFEST.json")).unwrap();
    std::os::unix::fs::symlink(&target, out.path().join("MANIFEST.json")).unwrap();

    let err = home::export(&state, out.path(), false).await.unwrap_err();

    assert!(err.to_string().contains("symbolic link"), "{err}");
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "keep\n");
}

/// Without the shop in the build nobody can say whether a product is
/// published: a file that names one, or leads to one, stays as it is, with the
/// manifest's word for it, and no new one is written. With the shop, the
/// product decides.
#[tokio::test]
async fn a_file_that_names_a_product_is_left_alone_without_the_shop() {
    let (state, _d) = site().await;
    let has = |t: &str| state.modules.entity(t).is_some();
    if !has("redirects_rule") {
        return;
    }
    let shop = has("shop_product");
    let out = tempfile::tempdir().unwrap();
    home::export(&state, out.path(), false).await.unwrap();
    let at = |id: &str| out.path().join(format!("records/redirects_rule/{id}.json"));
    let old = |id: &str, to: &str| {
        let data = json!({"from": format!("/{id}"), "to": to, "kind": "gone"});
        json!({"id": id, "type": "redirects_rule", "data": data}).to_string()
    };
    std::fs::create_dir_all(at("x").parent().unwrap()).unwrap();
    // Written by another build: of a row still there, and of one deleted here.
    std::fs::write(at("kept"), old("kept", "/products/teapot")).unwrap();
    std::fs::write(at("deleted"), old("deleted", "/en/products/teapot")).unwrap();
    std::fs::write(at("plain"), old("plain", "/live")).unwrap();
    for (id, to) in [
        ("kept", "/products/teapot"),
        ("new", "/products/teapot"),
        ("leads", "/kept"),
        ("list", "/products"),
        ("wild", "/products/*"),
    ] {
        let data = json!({"from": format!("/{id}"), "to": to, "kind": "moved"});
        put_row(&state, "redirects_rule", id, data).await;
    }
    for _ in 0..2 {
        home::export(&state, out.path(), false).await.unwrap();
        for (id, there) in [
            ("kept", true),
            ("deleted", !shop),
            ("plain", false),
            ("new", shop),
            ("leads", shop),
            ("list", true),
            ("wild", true),
        ] {
            assert_eq!(at(id).is_file(), there, "{id}, shop: {shop}");
        }
        let text = std::fs::read_to_string(at("kept")).unwrap();
        assert_eq!(text == old("kept", "/products/teapot"), !shop, "{text}");
        assert_manifest_matches(out.path());
    }
    assert!(
        home::export(&state, out.path(), true)
            .await
            .unwrap()
            .is_empty()
    );
}

/// The shop answers for its products whether it is switched on or off.
#[tokio::test]
async fn a_switched_off_shop_still_says_what_is_unpublished() {
    let (state, _d) = site().await;
    if state.modules.entity("shop_product").is_none() {
        return;
    }
    for (id, published) in [("c1", true), ("c2", false)] {
        let data = json!({"slug": id, "name": "n", "published": published});
        put_row(&state, "shop_category", id, data).await;
    }
    for (id, category, published) in [
        ("shown", "c1", true),
        ("draft", "c1", false),
        ("away", "c2", true),
        ("alone", "gone", true),
    ] {
        let data = json!({"slug": id, "name": "n", "category": category, "published": published});
        put_row(&state, "shop_product", id, data).await;
    }
    for on in [true, false] {
        let switch = json!({"module": "shop", "enabled": on});
        let ctx = Ctx::system(Actor::job(&["modules:write"]));
        let done = state.commands.run(&ctx, "modules.set_enabled", switch);
        done.await.unwrap();
        let mut read = Read::begin(&state.read_pool).await.unwrap();
        let reads = state.modules.screen_reads();
        let told = reads
            .ask_as_host(&mut read, "shop.unpublished", json!({}))
            .await;
        let told = told.unwrap().unwrap();
        let mut told: Vec<(String, bool)> = told["products"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| (p["slug"].as_str().unwrap().into(), p["unpublished"] == true))
            .collect();
        told.sort();
        let want = [
            ("alone", false),
            ("away", true),
            ("draft", true),
            ("shown", false),
        ];
        assert_eq!(told, want.map(|(s, u)| (s.to_owned(), u)), "on: {on}");
        let none = reads.ask_as_host(&mut read, "nobody.here", json!({})).await;
        assert!(none.unwrap().is_none());
        let narrowed = reads.ask_as_host(&mut read, "shop.unpublished", json!({"slug": "a"}));
        assert!(narrowed.await.is_err());
        assert!(
            reads
                .ask_as_host(&mut read, "shop.made_up", json!({}))
                .await
                .is_err()
        );
    }
}
