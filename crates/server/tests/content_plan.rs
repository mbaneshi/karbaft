//! The week plan (#388): a post, a channel and a day. Nothing is sent by it.
#![cfg(feature = "content")]

use chrono::{DateTime, Duration, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::{Capabilities, FakeMessenger};
use karb_core::clock::FixedClock;
use karb_core::command::CommandError;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::settings::zone_in;
use karb_server::app::{AppState, build_app, build_app_with};
use serde_json::{Value, json};
use std::sync::Arc;

fn ctx(s: &AppState, kind: ActorKind) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor {
            sub: "owner-1".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind,
        },
        clock: s.clock.clone(),
        ids: s.ids.clone(),
        cause: None,
    }
}

async fn run(s: &AppState, name: &str, input: Value) -> Result<Value, CommandError> {
    s.commands.run(&ctx(s, ActorKind::Human), name, input).await
}

async fn site() -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    (state, dir)
}

async fn post(s: &AppState, slug: &str, published: bool) -> String {
    let data = json!({"slug": slug, "title": slug, "body": "متن", "published": published});
    run(s, "post.create", json!({ "data": data }))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn week(s: &AppState, day: Option<&str>) -> Value {
    run(s, "content.plan.week", json!({ "day": day }))
        .await
        .unwrap()
}

fn message(e: CommandError) -> String {
    match e {
        CommandError::Invalid(f) => f.messages.into_values().next().unwrap_or_default(),
        other => other.code().to_owned(),
    }
}

/// Far enough ahead to stay in the future. 2999-01-05 is a Saturday.
const SATURDAY: &str = "2999-01-05";
const FRIDAY: &str = "2999-01-11";

#[tokio::test]
async fn an_empty_week_is_seven_days_from_saturday() {
    let (s, _d) = site().await;
    let w = week(&s, Some("2999-01-08")).await;
    let days = w["days"].as_array().unwrap();
    assert_eq!(days.len(), 7);
    assert_eq!(days[0]["day"], SATURDAY);
    assert_eq!(days[6]["day"], FRIDAY);
    assert!(days.iter().all(|d| d["items"] == json!([])));
    assert_eq!(w["missed"], json!([]));
    assert_eq!(w["posts"], json!([]));
    assert_eq!(w["channel"], false);
    // A Saturday starts its own week.
    assert_eq!(week(&s, Some(SATURDAY)).await["days"][0]["day"], SATURDAY);
}

#[tokio::test]
async fn a_post_is_planned_once_per_channel_moved_and_cancelled() {
    let (s, _d) = site().await;
    let id = post(&s, "draft", false).await;
    let add = |channel: &str, day: &str| json!({"post_id": id, "channel": channel, "day": day});
    let planned = run(&s, "content.plan.add", add("site", SATURDAY))
        .await
        .unwrap();
    run(&s, "content.plan.add", add("bale", SATURDAY))
        .await
        .unwrap();
    let twice = run(&s, "content.plan.add", add("site", FRIDAY)).await;
    assert!(message(twice.unwrap_err()).contains("در برنامه هست"));

    let plan = planned["id"].clone();
    run(&s, "content.plan.move", json!({"id": plan, "day": FRIDAY}))
        .await
        .unwrap();
    let w = week(&s, Some(SATURDAY)).await;
    assert_eq!(w["days"][0]["items"][0]["channel"], "bale");
    assert_eq!(w["days"][6]["items"][0]["channel"], "site");
    assert_eq!(w["days"][6]["items"][0]["state"], "planned");

    // The card shows the text as it is now.
    let data = json!({"slug": "draft", "title": "تازه", "body": "متن تازه", "published": false});
    run(
        &s,
        "post.update",
        json!({"id": id, "data": data, "version": 1}),
    )
    .await
    .unwrap();
    let w = week(&s, Some(SATURDAY)).await;
    assert_eq!(w["days"][6]["items"][0]["text"], "تازه\n\nمتن تازه");

    run(&s, "content.plan.cancel", json!({"id": plan}))
        .await
        .unwrap();
    assert_eq!(
        week(&s, Some(SATURDAY)).await["days"][6]["items"],
        json!([])
    );
}

#[tokio::test]
async fn a_past_day_a_published_post_and_an_agent_are_refused() {
    let (s, _d) = site().await;
    let live = post(&s, "live", true).await;
    let draft = post(&s, "draft", false).await;
    let got = run(
        &s,
        "content.plan.add",
        json!({"post_id": draft, "channel": "site", "day": "2020-01-01"}),
    )
    .await;
    assert!(message(got.unwrap_err()).contains("گذشته"));
    let got = run(
        &s,
        "content.plan.add",
        json!({"post_id": live, "channel": "site", "day": SATURDAY}),
    )
    .await;
    assert!(message(got.unwrap_err()).contains("روی سایت است"));
    let got = s
        .commands
        .run(
            &ctx(&s, ActorKind::Agent),
            "content.plan.add",
            json!({"post_id": draft, "channel": "site", "day": SATURDAY}),
        )
        .await;
    assert!(
        matches!(got, Err(CommandError::Forbidden { .. })),
        "{got:?}"
    );
}

#[tokio::test]
async fn a_day_that_passed_without_publishing_is_missed_and_can_be_moved() {
    let (s, _d) = site().await;
    let id = post(&s, "draft", false).await;
    // A day that has passed cannot be planned, so it is written as time would
    // leave it.
    sqlx::query(
        "INSERT INTO content_plan (id, post_id, channel, day, created_by, created_at) \
         VALUES ('old', ?, 'site', '2026-01-03', 'owner-1', '2026-01-01T00:00:00.000Z')",
    )
    .bind(&id)
    .execute(&s.pool)
    .await
    .unwrap();
    assert_eq!(week(&s, None).await["missed"][0]["state"], "missed");
    run(
        &s,
        "content.plan.move",
        json!({"id": "old", "day": SATURDAY}),
    )
    .await
    .unwrap();
    assert_eq!(week(&s, None).await["missed"], json!([]));
}

/// The week says whether the site can send: the module asks its own handle.
#[tokio::test]
async fn the_week_says_whether_the_site_has_a_bot() {
    let dir = tempfile::tempdir().unwrap();
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let built = build_app_with(Config::minimal(dir.path()), karb_modules::all(), caps).await;
    let (_, s) = built.unwrap();
    assert_eq!(week(&s, None).await["bot"], true);
    let (without, _d) = site().await;
    assert_eq!(week(&without, None).await["bot"], false);
}

/// What the plan's three commands write to the event log: the event, and the
/// before and after (names and values the panel shows), in order.
#[tokio::test]
async fn adding_moving_and_cancelling_leave_their_events() {
    let (s, _d) = site().await;
    let id = post(&s, "draft", false).await;
    let planned = run(
        &s,
        "content.plan.add",
        json!({"post_id": id, "channel": "site", "day": SATURDAY}),
    )
    .await
    .unwrap();
    let plan = planned["id"].as_str().unwrap().to_owned();
    run(&s, "content.plan.move", json!({"id": plan, "day": FRIDAY}))
        .await
        .unwrap();
    run(&s, "content.plan.cancel", json!({"id": plan}))
        .await
        .unwrap();
    let rows: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT event, before, after FROM event_log
         WHERE entity_type = 'content_plan' AND entity_id = ? ORDER BY seq",
    )
    .bind(&plan)
    .fetch_all(&s.pool)
    .await
    .unwrap();
    let parse = |t: &Option<String>| -> Option<Value> {
        t.as_deref().map(|t| serde_json::from_str(t).unwrap())
    };
    let seen: Vec<(String, Option<Value>, Option<Value>)> = rows
        .iter()
        .map(|(e, b, a)| (e.clone(), parse(b), parse(a)))
        .collect();
    assert_eq!(
        seen,
        vec![
            (
                "content_plan.created".to_owned(),
                None,
                Some(json!({"post_id": id, "channel": "site", "day": SATURDAY}))
            ),
            (
                "content_plan.moved".to_owned(),
                Some(json!({"day": SATURDAY})),
                Some(json!({"day": FRIDAY}))
            ),
            (
                "content_plan.cancelled".to_owned(),
                Some(json!({"post_id": id, "channel": "site", "day": FRIDAY})),
                None
            ),
        ]
    );
    let lines: Vec<(String, String)> = sqlx::query_as(
        "SELECT command, coalesce(changed, '') FROM event_log
         WHERE entity_type = 'content_plan' AND entity_id = ? ORDER BY seq",
    )
    .bind(&plan)
    .fetch_all(&s.pool)
    .await
    .unwrap();
    let all = r#"["channel","day","post_id"]"#;
    let want = [
        ("content.plan.add", all),
        ("content.plan.move", r#"["day"]"#),
        ("content.plan.cancel", all),
    ];
    assert_eq!(lines, want.map(|(c, f)| (c.to_owned(), f.to_owned())));
    // And the row itself is gone.
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM content_plan WHERE id = ?")
        .bind(&plan)
        .fetch_one(&s.pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

/// A person's command at a moment of the test's choosing.
async fn run_at(s: &AppState, at: &str, name: &str, input: Value) -> Result<Value, CommandError> {
    let mut ctx = ctx(s, ActorKind::Human);
    ctx.clock = std::sync::Arc::new(karb_core::clock::FixedClock(at.parse().unwrap()));
    s.commands.run(&ctx, name, input).await
}

/// 22:00 UTC is already the next day in Tehran: the plan's day is the site's.
/// The latest missed day comes first, one day's posts by their id, and the
/// newest post is first in the list to plan from.
#[tokio::test]
async fn the_week_goes_by_the_sites_day_and_says_the_latest_first() {
    const NIGHT: &str = "2026-06-10T22:00:00Z";
    let (s, _d) = site().await;
    let mut posts = Vec::new();
    for (n, slug) in ["one", "two", "three"].iter().enumerate() {
        let data = json!({"slug": slug, "title": slug, "body": "متن", "published": false});
        let at = format!("2026-05-0{}T08:00:00Z", n + 1);
        let made = run_at(&s, &at, "post.create", json!({ "data": data })).await;
        posts.push(made.unwrap()["id"].as_str().unwrap().to_owned());
    }
    for (id, post, day) in [
        ("m", 0, "2026-06-01"),
        ("z", 1, "2026-06-05"),
        ("a", 2, "2026-06-05"),
    ] {
        sqlx::query(
            "INSERT INTO content_plan (id, post_id, channel, day, created_by, created_at) \
             VALUES (?, ?, 'site', ?, 'owner-1', '2026-05-01T00:00:00.000Z')",
        )
        .bind(id)
        .bind(&posts[post])
        .bind(day)
        .execute(&s.pool)
        .await
        .unwrap();
    }
    let week = run_at(&s, NIGHT, "content.plan.week", json!({}))
        .await
        .unwrap();
    let ids = |list: &Value| -> Vec<String> {
        let list = list.as_array().unwrap().iter();
        list.map(|i| i["id"].as_str().unwrap().to_owned()).collect()
    };
    assert_eq!(week["today"], "2026-06-11");
    assert_eq!(ids(&week["missed"]), ["a", "z", "m"]);
    posts.reverse();
    assert_eq!(ids(&week["posts"]), posts);

    let add = |day: &str| json!({"post_id": posts[0], "channel": "bale", "day": day});
    let late = run_at(&s, NIGHT, "content.plan.add", add("2026-06-10")).await;
    assert_eq!(message(late.unwrap_err()), "این روز گذشته است.");
    run_at(&s, NIGHT, "content.plan.add", add("2026-06-11"))
        .await
        .unwrap();
}

#[tokio::test]
async fn while_content_is_off_the_plan_answers_nothing() {
    let (s, _d) = site().await;
    let id = post(&s, "draft", false).await;
    let planned = json!({"post_id": id, "channel": "site", "day": SATURDAY});
    let row = run(&s, "content.plan.add", planned.clone()).await.unwrap()["id"].clone();
    let off = json!({"module": "content", "enabled": false});
    run(&s, "modules.set_enabled", off).await.unwrap();
    for (name, input) in [
        ("content.plan.add", planned),
        ("content.plan.move", json!({"id": row, "day": FRIDAY})),
        ("content.plan.cancel", json!({ "id": row })),
        ("content.plan.week", json!({})),
    ] {
        let answer = run(&s, name, input).await;
        assert!(
            matches!(answer, Err(CommandError::ModuleDisabled)),
            "{name}"
        );
    }
}

/// The plan's day is the configured zone's (`config.tz()`), and the stored
/// zone a module would read (`zone_in`) gives the same one. Asked a second
/// before and after local midnight, on zones far from the default, on one
/// database restarted from zone to zone and back to the default.
#[tokio::test]
async fn the_plan_and_the_stored_zone_name_the_same_day() {
    let dir = tempfile::tempdir().unwrap();
    // (zone, local midnight as UTC) on the night into 2999-01-06.
    for (zone, midnight) in [
        ("Pacific/Auckland", "2999-01-05T11:00:00Z"),
        ("America/Los_Angeles", "2999-01-06T08:00:00Z"),
        ("Europe/Lisbon", "2999-01-06T00:00:00Z"),
        ("Asia/Tehran", "2999-01-05T20:30:00Z"),
    ] {
        let mut config = Config::minimal(dir.path());
        config.timezone = zone.into();
        let (_, s) = build_app(config).await.unwrap();
        let midnight: DateTime<Utc> = midnight.parse().unwrap();
        for (at, day) in [(-1, "2999-01-05"), (0, "2999-01-06")] {
            let now = midnight + Duration::seconds(at);
            let mut ctx = ctx(&s, ActorKind::Human);
            ctx.clock = Arc::new(FixedClock(now));
            let week = s.commands.run(&ctx, "content.plan.week", json!({}));
            let old = week.await.unwrap()["today"].clone();
            let mut conn = s.pool.acquire().await.unwrap();
            let stored = zone_in(&mut conn).await.unwrap();
            let new = now.with_timezone(&stored).date_naive().to_string();
            assert_eq!((old, new.as_str()), (json!(day), day), "{zone} {at}");
        }
    }
}
