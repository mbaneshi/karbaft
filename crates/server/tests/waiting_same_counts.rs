//! What waits for the owner, asked through a module's own records, is what
//! the SQL before it counted: on rows with a missing, null, empty or unusual
//! field too, which a restored or an old database may hold.
#![cfg(all(feature = "leads", feature = "work"))]

use karb_core::config::Config;
use karb_core::sdk::WaitingCount;
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};

const DAY: &str = "2026-12-28";

async fn put(state: &AppState, table: &str, n: usize, data: &Value) {
    // The oldest one is not the first one written.
    let at = format!("2026-12-{:02}T08:00:00.000Z", 28 - n);
    let sql = format!(
        "INSERT INTO {table} (id, version, data, search_key, created_at, updated_at) VALUES (?1, 1, ?2, '', ?3, ?3)"
    );
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(format!("row-{n}"))
        .bind(data.to_string())
        .bind(at)
        .execute(&state.pool)
        .await
        .unwrap();
}

async fn line(state: &AppState, module: &str) -> WaitingCount {
    let mut counts = state.modules.waiting_counts();
    let at = counts.iter().position(|(m, _)| m == module).unwrap();
    let lines = counts.swap_remove(at).1.counts(DAY).await.unwrap();
    assert_eq!(lines.len(), 1);
    lines.into_iter().next().unwrap()
}

#[tokio::test]
async fn unanswered_requests_are_the_same_rows() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let old = async || -> (i64, Option<String>) {
        sqlx::query_as(
            "SELECT COUNT(*), MIN(created_at) FROM leads_lead
             WHERE COALESCE(json_extract(data, '$.status'), 'new') = 'new'",
        )
        .fetch_one(&state.pool)
        .await
        .unwrap()
    };
    let now = line(&state, "leads").await;
    assert_eq!((now.count, now.oldest), (0, None));
    assert_eq!(old().await, (0, None));
    for (n, data) in [
        json!({"name": "a", "status": "new"}),
        json!({"name": "b", "status": "contacted"}),
        json!({"name": "c"}),
        json!({"name": "d", "status": "won"}),
        json!({"name": "e", "status": null}),
        json!({"name": "f", "status": "new"}),
        json!({"name": "g", "status": "lost"}),
        json!({"name": "h", "status": "answered"}),
        json!({"name": "i", "status": 1}),
        json!({"name": "j", "status": ""}),
        json!({"name": "k"}),
    ]
    .iter()
    .enumerate()
    {
        put(&state, "leads_lead", n, data).await;
        let now = line(&state, "leads").await;
        assert_eq!((now.count, now.oldest), old().await, "after {data}");
    }
    assert_eq!(old().await.0, 5);
}

#[tokio::test]
async fn open_tasks_today_and_late_are_the_same_numbers() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let old = async || -> (i64, i64) {
        sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE json_extract(data, '$.due') = ?1),
                    COUNT(*) FILTER (WHERE json_extract(data, '$.due') < ?1)
             FROM work_work_task WHERE json_extract(data, '$.state') = 'open'",
        )
        .bind(DAY)
        .fetch_one(&state.pool)
        .await
        .unwrap()
    };
    let now = line(&state, "work").await;
    assert_eq!((now.count, now.late), (0, 0));
    for (n, data) in [
        json!({"state": "open", "due": DAY}),
        json!({"state": "open", "due": "2026-12-27"}),
        json!({"state": "open", "due": "2026-12-29"}),
        json!({"state": "done", "due": DAY}),
        json!({"state": "done", "due": "2026-12-01"}),
        json!({"state": "open"}),
        json!({"state": "open", "due": null}),
        json!({"state": "open", "due": ""}),
        json!({"state": "open", "due": 20261228}),
        json!({"due": DAY}),
        json!({"state": null, "due": DAY}),
        json!({"state": "open", "due": DAY}),
    ]
    .iter()
    .enumerate()
    {
        put(&state, "work_work_task", n, data).await;
        let now = line(&state, "work").await;
        assert_eq!((now.count, now.late), old().await, "after {data}");
    }
    assert_eq!(old().await, (2, 3));
}
