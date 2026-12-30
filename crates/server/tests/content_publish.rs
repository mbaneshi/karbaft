//! Every publication of a post on the website is recorded (#388): who, when
//! and the text of the change that published it, however it was published.
#![cfg(feature = "content")]

use karb_core::auth::{Actor, ActorKind};
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};

fn ctx(sub: &str, kind: ActorKind) -> Ctx {
    Ctx::system(Actor {
        sub: sub.into(),
        username: sub.into(),
        perms: vec!["*:*".into()],
        kind,
    })
}

async fn run(state: &AppState, who: &str, name: &str, input: Value) -> Value {
    let kind = if who == "system" {
        ActorKind::System
    } else {
        ActorKind::Human
    };
    state
        .commands
        .run(&ctx(who, kind), name, input)
        .await
        .unwrap()
}

/// What the running server does in the background: find new events, then run
/// what they scheduled.
/// The site's own runner works beside this one: a job it has taken is waited
/// for, or the test counts before the record is written.
async fn settle(state: &AppState) {
    run(state, "system", "subscription.scan", json!({})).await;
    state.jobs.run_due().await.unwrap();
    for _ in 0..400 {
        let taken: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM job_once WHERE status = 'running'")
                .fetch_one(&state.pool)
                .await
                .unwrap();
        if taken == 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    panic!("a run-once job never ended");
}

/// A site whose subscriptions have made their first pass.
async fn setup() -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    settle(&state).await;
    (state, dir)
}

fn post(title: &str, published: bool) -> Value {
    json!({"slug": "a", "title": title, "body": "متن", "published": published})
}

async fn create(state: &AppState, data: Value) -> String {
    run(state, "writer", "post.create", json!({ "data": data })).await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn update(state: &AppState, who: &str, id: &str, version: i64, data: Value) {
    let input = json!({"id": id, "data": data, "version": version});
    run(state, who, "post.update", input).await;
}

async fn records(state: &AppState, id: &str) -> Vec<Value> {
    let input = json!({ "post_id": id });
    run(state, "owner", "content.publication.list", input).await["items"]
        .as_array()
        .unwrap()
        .clone()
}

#[tokio::test]
async fn the_record_quotes_the_change_that_published_the_post() {
    let (state, _d) = setup().await;
    let id = create(&state, post("پیش‌نویس", false)).await;
    settle(&state).await;
    assert!(records(&state, &id).await.is_empty());

    update(&state, "owner", &id, 1, post("آنچه رفت", true)).await;
    // Edited again before the record is made: the record does not follow.
    update(&state, "writer", &id, 2, post("ویرایش بعدی", true)).await;
    settle(&state).await;

    let list = records(&state, &id).await;
    assert_eq!(list.len(), 1, "{list:?}");
    assert_eq!(list[0]["channel"], "site");
    assert_eq!(list[0]["state"], "published");
    assert_eq!(list[0]["sent_by"], "owner");
    assert_eq!(list[0]["text"], "آنچه رفت\n\nمتن");
    let event: String = sqlx::query_scalar(
        "SELECT id FROM event_log WHERE entity_id = ? AND event = 'post.updated' ORDER BY seq",
    )
    .bind(&id)
    .fetch_one(&state.pool)
    .await
    .unwrap();
    assert_eq!(list[0]["event_id"], json!(event));
}

#[tokio::test]
async fn each_publishing_is_kept_and_recorded_once() {
    let (state, _d) = setup().await;
    let id = create(&state, post("یک", true)).await;
    settle(&state).await;
    settle(&state).await;
    assert_eq!(records(&state, &id).await.len(), 1);
    update(&state, "owner", &id, 1, post("یک", false)).await;
    update(&state, "owner", &id, 2, post("دو", true)).await;
    settle(&state).await;
    let list = records(&state, &id).await;
    let texts: Vec<&str> = list.iter().map(|r| r["text"].as_str().unwrap()).collect();
    assert_eq!(texts, ["دو\n\nمتن", "یک\n\nمتن"]);
}
