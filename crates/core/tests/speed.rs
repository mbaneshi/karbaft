//! How a record's lists are read: which of them walk the index by the time of
//! creation, and how long each takes on a big table.
//!
//! The times: `cargo test --release -p karb-core --test speed -- --ignored --nocapture`

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{Entity, Find, Module, ModuleBuilder, Value, json, sqlx};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Serialize, Deserialize, JsonSchema)]
struct Card {
    name: String,
    phone: String,
    state: String,
}

impl Entity for Card {
    const TYPE: &'static str = "card";
    const LABEL: &'static str = "کارت";
    const LABEL_PLURAL: &'static str = "کارت‌ها";
    const TITLE_FIELD: &'static str = "name";
    const AUDIT_VALUES: &'static [&'static str] = &[];
}

struct Cards;

impl Module for Cards {
    fn manifest(&self) -> &'static str {
        "id = \"cards\"\nversion = \"0.1.0\"\nlabel = \"c\"\nkernel = \">=0.0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Card>();
    }
}

/// `n` made-up cards, one in a thousand open, a minute after each other.
async fn cards(n: i64) -> TestSite {
    let site = TestSite::new(vec![Box::new(Cards)]).await;
    sqlx::query(
        "WITH RECURSIVE k(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM k WHERE i + 1 < ?1)
         INSERT INTO cards_card (id, data, version, search_key, created_at, updated_at)
         SELECT printf('%08x-%016x', i, abs(random())),
                json_object('name', 'نمونه ' || i, 'phone', printf('0912%07d', i),
                            'state', CASE i % 1000 WHEN 0 THEN 'open' ELSE 'done' END,
                            'note', printf('%.200c', 'x')),
                1, 'نمونه ' || i,
                strftime('%Y-%m-%dT%H:%M:%fZ', '2024-01-01', '+' || i || ' minutes'),
                strftime('%Y-%m-%dT%H:%M:%fZ', '2024-01-01', '+' || i || ' minutes')
         FROM k",
    )
    .bind(n)
    .execute(site.pool())
    .await
    .unwrap();
    site
}

fn lists() -> Vec<(&'static str, Find)> {
    let state = |s: &str| Find::all().eq("state", s);
    let since = |t: &str| Find::all().ge("created_at", t);
    vec![
        ("the first 50", Find::all().limit(50)),
        ("the last 50", Find::all().descending().limit(50)),
        ("all", Find::all()),
        ("created since, a few", since("2024-05-18")),
        (
            "created since, the last 50",
            since("2024-01-02").descending().limit(50),
        ),
        ("one field, nothing found, 50", state("none").limit(50)),
        (
            "one field, nothing found, the last 50",
            state("none").descending().limit(50),
        ),
        ("one field, nothing found, all", state("none")),
        (
            "one field, one in a thousand, 50",
            state("open").descending().limit(50),
        ),
        (
            "one field, nearly every row, 50",
            state("done").descending().limit(50),
        ),
        ("one field, nearly every row, all", state("done")),
    ]
}

#[tokio::test]
#[ignore = "a measurement"]
async fn how_long_each_list_takes() {
    let site = cards(200_000).await;
    let time = async |find: &Find| {
        let mut took = Vec::new();
        for _ in 0..5 {
            let mut read = site.read_as("cards").await;
            let at = Instant::now();
            let rows = read.records().find_as::<Value>("card", find).await.unwrap();
            took.push((at.elapsed().as_secs_f64() * 1000.0, rows.len()));
        }
        took.sort_by(|a, b| a.0.total_cmp(&b.0));
        took[2]
    };
    for (name, find) in lists() {
        let (ms, rows) = time(&find).await;
        println!("{name:40} {ms:9.1} ms {rows:7} rows");
    }
}

/// Only a list with no other condition walks the index: a search that finds
/// nothing would walk all of it, and take longer than without one.
#[tokio::test]
async fn a_search_does_not_walk_the_index_by_time() {
    let site = cards(3_000).await;
    let plan = async |sql: &str| {
        let sql = format!("EXPLAIN QUERY PLAN {sql}");
        let rows: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .fetch_all(site.pool())
            .await
            .unwrap();
        let rows: Vec<String> = rows.into_iter().map(|r| r.3).collect();
        rows.join("; ")
    };
    let list = "SELECT id FROM cards_card WHERE 1";
    let walked = plan(&format!(
        "{list} ORDER BY created_at DESC, id DESC LIMIT 50"
    ))
    .await;
    assert!(walked.contains("cards_card_created_at"), "{walked}");
    assert!(!walked.contains("TEMP B-TREE"), "{walked}");
    let by = "ORDER BY +created_at DESC, id DESC LIMIT 50";
    let searched = plan(&format!(
        "{list} AND json_extract(data, '$.state') = 'x' {by}"
    ))
    .await;
    assert!(!searched.contains("created_at"), "{searched}");
    // The same rows in the same order, whichever way they are read.
    let mut read = site.read_as("cards").await;
    let mut records = read.records();
    let all = records.find("card", &Find::all()).await.unwrap();
    let done = Find::all().eq("state", "done");
    let done = records.find("card", &done).await.unwrap();
    let is_done = |r: &&Value| r["data"]["state"] == json!("done");
    assert_eq!(
        all.iter().filter(is_done).cloned().collect::<Vec<_>>(),
        done
    );
    assert!(all.is_sorted_by_key(|r| r["created_at"].as_str().map(str::to_owned)));
}
