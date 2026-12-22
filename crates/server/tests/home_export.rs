//! `karb home export` (home design, slice S2): the site's definition as
//! files made for git. The export is the same bytes twice, carries no
//! personal data and no withheld settings group, and touches only the files
//! it owns.

use assert_cmd::Command;
use karb_core::config::Config;
use karb_server::app::{AppState, build_app};
use karb_server::home::{self, Change, RECORD_TYPES, SETTINGS_GROUPS};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

/// Record types of this build that are **not** exported, each with its
/// reason. A new type must be added here or to `home::RECORD_TYPES`: the
/// test below fails until someone decides.
const WITHHELD_TYPES: &[(&str, &str)] = &[
    (
        "availability_override",
        "a staff member's absences and a free note",
    ),
    ("availability_rule", "a staff member's working hours"),
    ("booking", "a visitor's name and mobile"),
    ("crm_activity", "what was said to and by a contact"),
    ("crm_business", "a prospect or customer"),
    ("crm_contact", "a person"),
    ("crm_growth_asset", "sales material tied to prospects"),
    ("crm_opportunity", "a deal with a named party"),
    ("crm_outreach_draft", "a message to a named person"),
    ("crm_outreach_settings", "the sender's contact details"),
    ("fleet_customer_site", "the operator's customers"),
    ("fleet_site_request", "a requester's name and mobile"),
    ("kb_source", "uploaded documents, not reviewed for export"),
    ("lead", "a visitor's name, phone and message"),
    ("provider", "a staff member's name, title and photo"),
    ("provider_service", "tied to a staff member"),
    ("shop_request", "a buyer's name and phone"),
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
    assert_eq!(paths(&dry), ["~ records/faq_item/f1.json"]);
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
    assert_eq!(paths(&changes), ["- records/faq_item/f1.json"]);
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
