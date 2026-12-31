//! Appointments personal data under the real retention sweep: a booking
//! (name, mobile) goes 730 days after its start, and the timestamps the
//! module writes compare correctly with the sweep's cutoff.
#![cfg(feature = "appointments")]

use chrono::{DateTime, Duration, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::FixedClock;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use std::sync::Arc;

fn at(actor: Actor, now: DateTime<Utc>) -> Ctx {
    Ctx {
        clock: Arc::new(FixedClock(now)),
        ..Ctx::system(actor)
    }
}

fn owner() -> Actor {
    Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    }
}

async fn create(state: &AppState, ctx: &Ctx, type_: &str, data: Value) -> String {
    let out = state
        .commands
        .run(ctx, &format!("{type_}.create"), json!({ "data": data }))
        .await
        .unwrap_or_else(|e| panic!("creating a {type_}: {e:?}"));
    out["id"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn booking_retention_purges_after_730_days_from_start() {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    // Saturday 2082-12-12 11:30 Tehran; the booking is Wednesday 10:00. Far
    // ahead of the real clock, by which the app runs due jobs meanwhile: its
    // reminder must still wait when the booking goes.
    let now: DateTime<Utc> = "2082-12-12T08:00:00Z".parse().unwrap();
    let start: DateTime<Utc> = "2082-12-16T06:30:00Z".parse().unwrap();
    let staff = at(owner(), now);
    create(
        &state,
        &staff,
        "booking_settings",
        json!({"key": "site", "sms_code": false}),
    )
    .await;
    let loc = create(
        &state,
        &staff,
        "location",
        json!({"name": "کلینیک", "timezone": "Asia/Tehran"}),
    )
    .await;
    let svc = create(
        &state,
        &staff,
        "service",
        json!({"name": "ویزیت", "duration_min": 30, "location": loc}),
    )
    .await;
    let p = create(
        &state,
        &staff,
        "provider",
        json!({"name": "دکتر", "location": loc}),
    )
    .await;
    create(
        &state,
        &staff,
        "provider_service",
        json!({"provider": p, "service": svc}),
    )
    .await;
    create(
        &state,
        &staff,
        "availability_rule",
        json!({"provider": p, "weekday": "wed", "start": "09:00", "end": "12:00"}),
    )
    .await;
    let visitor = at(Actor::visitor(vec!["appointment:visit".into()]), now);
    let slots = state
        .commands
        .run(
            &visitor,
            "appointment.find_slots",
            json!({"service": svc, "provider": p, "day": "2082-12-16"}),
        )
        .await
        .unwrap();
    let token = slots["slots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["start"] == "2082-12-16T06:30:00Z")
        .expect("10:00 is free")["token"]
        .clone();
    let held = state
        .commands
        .run(
            &visitor,
            "appointment.hold",
            json!({"token": token, "name": "مریم", "mobile": "09121234567"}),
        )
        .await
        .unwrap();
    let id = held["booking"].as_str().unwrap().to_owned();
    assert_eq!(held["status"], "booked");

    let sweep = |when: DateTime<Utc>| {
        let state = state.clone();
        async move {
            karb_core::retention::sweep(
                &state.pool,
                &state.modules.retained_entities(),
                Arc::new(FixedClock(when)),
            )
            .await
            .unwrap()
        }
    };
    let count = || async {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM appointments_booking WHERE id = ?")
            .bind(&id)
            .fetch_one(&state.pool)
            .await
            .unwrap()
    };
    // 729 days after the start: kept.
    sweep(start + Duration::days(729)).await;
    assert_eq!(count().await, 1);
    // 731 days after the start: purged, with its cells.
    let report = sweep(start + Duration::days(731)).await;
    assert!(report.purged >= 1, "{report:?}");
    assert_eq!(count().await, 0);
    let cells: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM appointments_occupancy WHERE booking_id = ?")
            .bind(&id)
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert_eq!(cells, 0);
    // Its reminder was still ahead: cancelled with it. The
    // sweep then takes the cancelled job away as well; the log keeps it.
    let live = "SELECT COUNT(*) FROM job_once WHERE status = 'pending'";
    let live: i64 = sqlx::query_scalar(live)
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let cancelled = "SELECT COUNT(*) FROM event_log WHERE event = 'job_once.cancelled'
                     AND json_extract(after, '$.key') = 'remind:' || ?";
    let cancelled: i64 = sqlx::query_scalar(cancelled)
        .bind(&id)
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!((live, cancelled), (0, 1));
    let records = "SELECT COUNT(*) FROM appointments_job_at";
    let records: i64 = sqlx::query_scalar(records)
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(records, 0);
}
