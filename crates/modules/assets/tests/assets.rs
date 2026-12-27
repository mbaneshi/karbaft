//! Assets end to end, on the SDK test kit. Every name and note is invented.

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{Value, json, sqlx};
use karb_module_assets::{Assets, normalise::normalise};

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(Assets)]).await
}

/// Rows for these files; their asset ids.
async fn ensure(s: &TestSite, names: &[&str]) -> Vec<String> {
    let files: Vec<Value> = names
        .iter()
        .map(|n| {
            json!({"object_id": format!("obj-{n}"), "filename": format!("{n}.jpg"),
            "content_type": "image/jpeg"})
        })
        .collect();
    let out = s
        .run("assets.ensure", json!({ "files": files }))
        .await
        .unwrap();
    let items = out["items"].as_array().unwrap();
    items
        .iter()
        .map(|i| i["id"].as_str().unwrap().to_owned())
        .collect()
}

/// The asset row ids of search results, which name files by `object_id`.
async fn ids_of(s: &TestSite, found: &Value) -> Vec<String> {
    let rows = s.list("assets_asset").await;
    let items = found["items"].as_array().unwrap();
    items
        .iter()
        .map(|i| {
            let row = rows
                .iter()
                .find(|r| r["data"]["object_id"] == i["object_id"]);
            row.unwrap()["id"].as_str().unwrap().to_owned()
        })
        .collect()
}

async fn set(s: &TestSite, id: &str, fields: Value) {
    let row = s.get("assets_asset", id).await.unwrap();
    let mut data = row["data"].clone();
    for (k, v) in fields.as_object().unwrap() {
        data[k] = v.clone();
    }
    let input = json!({"id": id, "version": row["version"], "data": data});
    s.run("assets_asset.update", input).await.unwrap();
}

async fn find(s: &TestSite, query: &str, filters: Value) -> Vec<String> {
    let input = json!({"query": query, "filters": filters});
    let out = s.run("assets.search", input).await.unwrap();
    ids_of(s, &out).await
}

async fn count(s: &TestSite, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(s.pool()).await.unwrap()
}

#[tokio::test]
async fn ensure_makes_only_the_missing_rows_and_one_per_file() {
    let s = site().await;
    let first = ensure(&s, &["a", "b"]).await;
    let again = ensure(&s, &["b", "c", "b"]).await;
    assert_eq!(again[0], first[1]);
    assert_eq!(again[2], first[1]);
    assert_eq!(s.list("assets_asset").await.len(), 3);
    let twice = json!({"object_id": "obj-a"});
    let err = s.create("assets_asset", twice).await.unwrap_err();
    assert_eq!(err.code(), "validation.failed", "{err:?}");
}

#[tokio::test]
async fn two_ensures_at_once_leave_one_row() {
    let s = site().await;
    let input = json!({"files": [{"object_id": "obj-x", "filename": "x.jpg"}]});
    let (a, b) = tokio::join!(
        s.run("assets.ensure", input.clone()),
        s.run("assets.ensure", input.clone())
    );
    assert_eq!(a.unwrap()["items"][0]["id"], b.unwrap()["items"][0]["id"]);
    assert_eq!(s.list("assets_asset").await.len(), 1);
}

#[tokio::test]
async fn a_word_finds_a_file_in_persian_english_and_portuguese() {
    let s = site().await;
    let ids = ensure(&s, &["1", "2", "3", "lake-view"]).await;
    set(&s, &ids[0], json!({"alt": "نمای كلينيك و دندان‌ها"})).await;
    set(
        &s,
        &ids[1],
        json!({"title": "Front desk", "tags": "reception"}),
    )
    .await;
    set(&s, &ids[2], json!({"caption": "Recepção da clínica"})).await;
    let all = json!({});
    for (query, at) in [
        ("کلینیک", 0),
        ("دندانها", 0),
        ("دندان", 0),
        ("front", 1),
        ("RECEP", 1),
        ("recepcao", 2),
        ("clínica", 2),
        ("lake", 3),
    ] {
        let found = find(&s, query, all.clone()).await;
        assert!(found.contains(&ids[at]), "{query}: {found:?}");
    }
    assert!(find(&s, "کلینیک front", all.clone()).await.is_empty());
    for odd in ["؟!", "\"", "a OR b*", &"word ".repeat(300)] {
        find(&s, odd, all.clone()).await;
    }
    assert!(find(&s, "  - ? ", all).await.is_empty());
}

#[tokio::test]
async fn filters_narrow_and_archived_files_show_only_when_asked() {
    let s = site().await;
    let ids = ensure(&s, &["a", "b", "c"]).await;
    set(
        &s,
        &ids[0],
        json!({"title": "t", "alt": "a", "tags": "Team، تیم",
        "licence_kind": "own", "group": "g"}),
    )
    .await;
    set(&s, &ids[1], json!({"alt": "only alt"})).await;
    set(&s, &ids[2], json!({"archived": true})).await;
    assert_eq!(find(&s, "", json!({})).await.len(), 2);
    assert_eq!(
        find(&s, "", json!({"archived": true})).await,
        [ids[2].clone()]
    );
    for filters in [
        json!({"tag": "team"}),
        json!({"licence": "own"}),
        json!({"group": "g"}),
    ] {
        assert_eq!(find(&s, "", filters).await, [ids[0].clone()]);
    }
    assert_eq!(
        find(&s, "", json!({"needs_description": true})).await,
        [ids[1].clone()]
    );
    assert!(find(&s, "", json!({"no_alt": true})).await.is_empty());
}

#[tokio::test]
async fn one_change_to_many_is_whole_and_can_be_undone() {
    let s = site().await;
    let names: Vec<String> = (0..50).map(|n| format!("f{n}")).collect();
    let ids = ensure(&s, &names.iter().map(String::as_str).collect::<Vec<_>>()).await;
    set(&s, &ids[0], json!({"tags": "old"})).await;
    let objects: Vec<String> = names.iter().map(|n| format!("obj-{n}")).collect();
    let patch = json!({"tags_add": ["جدید"], "tags_remove": ["OLD"], "archived": true});
    let out = s
        .run(
            "assets.bulk_update",
            json!({"object_ids": objects, "patch": patch}),
        )
        .await
        .unwrap();
    assert_eq!(out["changed"], 50);
    assert_eq!(
        find(&s, "", json!({"archived": true, "tag": "جدید"}))
            .await
            .len(),
        50
    );
    let back = json!({"restore": out["previous"]});
    s.run("assets.bulk_update", back).await.unwrap();
    assert_eq!(
        s.get("assets_asset", &ids[0]).await.unwrap()["data"]["tags"],
        "old"
    );
    assert_eq!(find(&s, "", json!({})).await.len(), 50);

    // One unknown id, or too many, changes nothing.
    let mut bad = objects.clone();
    bad.push("nope".into());
    let input = json!({"object_ids": bad, "patch": {"archived": true}});
    assert!(s.run("assets.bulk_update", input).await.is_err());
    let many: Vec<String> = (0..201).map(|n| n.to_string()).collect();
    let input = json!({"object_ids": many, "patch": {"archived": true}});
    assert!(s.run("assets.bulk_update", input).await.is_err());
    assert_eq!(find(&s, "", json!({})).await.len(), 50);
}

#[tokio::test]
async fn a_consent_note_stays_out_of_events_search_and_an_agents_reach() {
    let s = site().await;
    let ids = ensure(&s, &["p"]).await;
    let secret = "یادداشت-ساختگی-رضایت";
    let input = json!({"object_id": "obj-p", "status": "pending", "note": secret,
        "hosts": ["invented.example"]});
    s.run("assets.set_consent", input.clone()).await.unwrap();
    let got = s
        .run("assets.get_consent", json!({"object_id": "obj-p"}))
        .await
        .unwrap();
    assert_eq!(got["note"], secret);

    let pending = json!({"query": "", "filters": {"consent_status": "pending"}});
    let found = s.run("assets.search", pending).await.unwrap();
    assert_eq!(found["items"][0]["object_id"], "obj-p");
    let one = s
        .run("assets.get", json!({"object_id": "obj-p"}))
        .await
        .unwrap();
    assert!(!one.to_string().contains(secret), "{one}");
    assert!(!found.to_string().contains(secret), "{found}");
    assert!(find(&s, secret, json!({})).await.is_empty());
    let logged = count(
        &s,
        "SELECT COUNT(*) FROM event_log
        WHERE coalesce(after, '') || coalesce(before, '') LIKE '%ساختگی%'",
    )
    .await;
    assert_eq!(logged, 0);

    let agent = s.agent();
    for (name, input) in [
        ("assets.get_consent", json!({"object_id": "obj-p"})),
        ("assets.set_consent", input),
    ] {
        assert!(s.run_as(&agent, name, input).await.is_err(), "{name}");
    }

    // The note goes with the file's description.
    let row = s.get("assets_asset", &ids[0]).await.unwrap();
    let gone = json!({"id": ids[0], "version": row["version"]});
    s.run("assets_asset.delete", gone).await.unwrap();
    assert_eq!(count(&s, "SELECT COUNT(*) FROM assets_consent").await, 0);
    assert_eq!(count(&s, "SELECT COUNT(*) FROM assets_search_row").await, 0);
}

#[tokio::test]
async fn alt_text_and_captions_are_never_logged_and_a_focal_point_is_inside_the_picture() {
    let s = site().await;
    let ids = ensure(&s, &["q"]).await;
    set(
        &s,
        &ids[0],
        json!({"alt": "altwordinvented", "caption": "capwordinvented"}),
    )
    .await;
    let logged = count(
        &s,
        "SELECT COUNT(*) FROM event_log
        WHERE coalesce(after, '') || coalesce(before, '') LIKE '%wordinvented%'",
    )
    .await;
    assert_eq!(logged, 0);
    let out = json!({"object_id": "obj-r", "focal_x": 1.5});
    assert!(s.create("assets_asset", out).await.is_err());
}

#[test]
fn the_normaliser_matches_the_shared_fixture() {
    for line in include_str!("fixtures/normalise.txt").lines() {
        let (typed, wanted) = line.split_once('\t').unwrap();
        assert_eq!(normalise(typed), wanted, "{typed}");
    }
}

/// An agent can read by the file's id, and only what is recorded about it.
#[tokio::test]
async fn an_agent_reads_one_description_and_a_deleted_file_is_forgotten() {
    let s = site().await;
    ensure(&s, &["z"]).await;
    let agent = s.agent();
    let one = s
        .run_as(&agent, "assets.get", json!({"object_id": "obj-z"}))
        .await
        .unwrap();
    assert_eq!(one["data"]["filename"], "z.jpg");
    let gone = json!({"entity_type": "storage_object", "entity_id": "obj-z",
        "event": "storage.deleted", "at": "2026-12-27T09:00:00Z"});
    assert!(
        s.run_as(&agent, "assets.forget", gone.clone())
            .await
            .is_err()
    );
    s.run("assets.forget", gone.clone()).await.unwrap();
    assert!(s.list("assets_asset").await.is_empty());
    assert_eq!(
        s.run("assets.forget", gone).await.unwrap()["removed"],
        false
    );
}
