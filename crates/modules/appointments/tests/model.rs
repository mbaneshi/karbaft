//! The eleven entity types, on the SDK test kit.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, json};
use karb_module_appointments::Appointments;

async fn site() -> Site {
    Site::new(vec![Box::new(Appointments)]).await
}

async fn location(s: &Site) -> String {
    s.create("location", json!({"name": "کلینیک"}))
        .await
        .unwrap()
}

fn service(loc: &str, minutes: i64) -> karb_core::sdk::Value {
    json!({"name": "ویزیت", "duration_min": minutes, "location": loc})
}

#[tokio::test]
async fn all_eleven_types_register() {
    let s = site().await;
    for t in [
        "location",
        "service",
        "provider",
        "provider_service",
        "resource_pool",
        "resource_unit",
        "service_requirement",
        "availability_rule",
        "availability_override",
        "booking",
        "booking_settings",
    ] {
        s.def(t);
    }
}

#[tokio::test]
async fn service_duration_must_be_a_multiple_of_five() {
    let s = site().await;
    let loc = location(&s).await;
    s.create("service", service(&loc, 30)).await.unwrap();
    let err = s.create("service", service(&loc, 37)).await.unwrap_err();
    assert!(matches!(err, CommandError::Invalid(_)), "{err:?}");
}

#[tokio::test]
async fn service_switches_flatten_into_the_row() {
    let s = site().await;
    let loc = location(&s).await;
    let mut d = service(&loc, 30);
    d["online"] = json!(false);
    d["confirmation"] = json!("staff_approval");
    d["location_modes"] = json!(["phone", "online"]);
    let id = s.create("service", d).await.unwrap();
    let row = s.get("service", &id).await.unwrap();
    assert_eq!(row["data"]["confirmation"], "staff_approval");
    let schema = &s.def("service").schema;
    assert!(schema["properties"]["online"].is_object());
}

async fn provider(s: &Site, loc: &str) -> String {
    s.create("provider", json!({"name": "دکتر الف", "location": loc}))
        .await
        .unwrap()
}

#[tokio::test]
async fn rule_times_must_sit_on_the_five_minute_grid() {
    let s = site().await;
    let loc = location(&s).await;
    let p = provider(&s, &loc).await;
    let ok = json!({"provider": p, "weekday": "sat", "start": "09:00", "end": "12:30"});
    s.create("availability_rule", ok).await.unwrap();
    let bad = json!({"provider": p, "weekday": "sat", "start": "09:07", "end": "12:30"});
    let err = s.create("availability_rule", bad).await.unwrap_err();
    assert!(matches!(err, CommandError::Invalid(_)), "{err:?}");
    let backwards = json!({"provider": p, "weekday": "sat", "start": "12:00", "end": "09:00"});
    assert!(matches!(
        s.create("availability_rule", backwards).await.unwrap_err(),
        CommandError::Invalid(_)
    ));
}

#[tokio::test]
async fn rule_needs_exactly_one_calendar() {
    let s = site().await;
    let loc = location(&s).await;
    let p = provider(&s, &loc).await;
    let none = json!({"weekday": "sat", "start": "09:00", "end": "12:00"});
    match s.create("availability_rule", none).await {
        Err(CommandError::Invalid(e)) => assert_eq!(e.codes["/data/provider"], "calendar"),
        other => panic!("{other:?}"),
    }
    let pool = s
        .create("resource_pool", json!({"name": "صندلی", "location": loc}))
        .await
        .unwrap();
    let unit = s
        .create("resource_unit", json!({"pool": pool, "label": "۱"}))
        .await
        .unwrap();
    let both =
        json!({"provider": p, "unit": unit, "weekday": "sat", "start": "09:00", "end": "12:00"});
    assert!(s.create("availability_rule", both).await.is_err());
    let unit_only = json!({"unit": unit, "weekday": "sat", "start": "09:00", "end": "12:00"});
    s.create("availability_rule", unit_only).await.unwrap();
}

#[tokio::test]
async fn open_override_needs_start_and_end() {
    let s = site().await;
    let loc = location(&s).await;
    let closed =
        json!({"location": loc, "from": "2026-12-20", "until": "2026-12-21", "kind": "closed"});
    s.create("availability_override", closed).await.unwrap();
    let open_bare =
        json!({"location": loc, "from": "2026-12-20", "until": "2026-12-21", "kind": "open"});
    match s.create("availability_override", open_bare).await {
        Err(CommandError::Invalid(e)) => assert!(e.codes.contains_key("/data/start")),
        other => panic!("{other:?}"),
    }
    let open_ok = json!({"location": loc, "from": "2026-12-20", "until": "2026-12-21",
        "kind": "open", "start": "10:00", "end": "14:00"});
    s.create("availability_override", open_ok).await.unwrap();
}

#[tokio::test]
async fn location_timezone_must_parse() {
    let s = site().await;
    s.create(
        "location",
        json!({"name": "الف", "timezone": "Europe/Berlin"}),
    )
    .await
    .unwrap();
    let err = s
        .create("location", json!({"name": "ب", "timezone": "Mars/Base"}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Invalid(_)), "{err:?}");
}

#[tokio::test]
async fn provider_with_bookings_cannot_be_deleted() {
    let s = site().await;
    let loc = location(&s).await;
    let p = provider(&s, &loc).await;
    let sv = s.create("service", service(&loc, 30)).await.unwrap();
    s.create(
        "booking",
        json!({
            "service": sv, "provider": p, "location": loc, "location_mode": "in_person",
            "start_at": "2026-12-20T06:00:00Z", "end_at": "2026-12-20T06:30:00Z",
            "local_date": "2026-12-20", "status": "booked",
            "name": "مریم", "mobile": "09123456789", "source": "web"
        }),
    )
    .await
    .unwrap();
    let version = s.get("provider", &p).await.unwrap()["version"].clone();
    let err = s
        .run("provider.delete", json!({"id": p, "version": version}))
        .await
        .unwrap_err();
    assert!(
        matches!(err, CommandError::EntityReferenced { .. }),
        "{err:?}"
    );
}

#[tokio::test]
async fn booking_settings_take_only_the_site_key() {
    let s = site().await;
    s.create("booking_settings", json!({"key": "site", "hold_min": 15}))
        .await
        .unwrap();
    assert!(
        s.create("booking_settings", json!({"key": "other"}))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn optional_enum_switches_keep_their_labels_in_the_schema() {
    let s = site().await;
    let schema = s.def("service").schema.clone();
    let c = &schema["properties"]["confirmation"];
    assert_eq!(c["enum"], json!(["auto", "staff_approval", null]));
    assert_eq!(c["x-labels"], json!(["خودکار", "با تأیید منشی"]));
    let x_order = schema["x-order"].as_array().unwrap();
    let pos = |k: &str| x_order.iter().position(|v| v == k).unwrap();
    assert!(
        pos("confirmation") > pos("location"),
        "switches follow the main fields"
    );
    assert_eq!(
        schema["properties"]["location_modes"]["items"]["x-labels"][0],
        "حضوری"
    );
}
