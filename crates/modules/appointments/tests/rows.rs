//! The server's one-field reads and the rows it lists for its delivery check:
//! direct calls, answered the same with the module on or off.

use karb_core::sdk::json;
use karb_core::sdk::testkit::TestSite as Site;
use karb_module_appointments::{Appointments, Row, row_field, sample_rows};

#[tokio::test]
async fn a_field_comes_back_for_each_kind_and_nothing_for_a_missing_row_on_or_off() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    let loc = s
        .create(
            "location",
            json!({"name": "کلینیک", "timezone": "Asia/Tehran", "address": "خیابان الف"}),
        )
        .await
        .unwrap();
    let svc = s
        .create(
            "service",
            json!({"name": "ویزیت", "duration_min": 30, "location": loc}),
        )
        .await
        .unwrap();
    let prov = s
        .create(
            "provider",
            json!({"name": "دکتر الف", "title": "متخصص", "location": loc}),
        )
        .await
        .unwrap();
    for enabled in [true, false] {
        s.set_enabled("appointments", enabled).await;
        let mut c = s.pool().acquire().await.unwrap();
        let got = |v: Option<String>| v.unwrap();
        assert_eq!(
            got(row_field(&mut c, Row::Location, &loc, "timezone")
                .await
                .unwrap()),
            "Asia/Tehran"
        );
        assert_eq!(
            got(row_field(&mut c, Row::Location, &loc, "address")
                .await
                .unwrap()),
            "خیابان الف"
        );
        assert_eq!(
            got(row_field(&mut c, Row::Service, &svc, "location")
                .await
                .unwrap()),
            loc
        );
        assert_eq!(
            got(row_field(&mut c, Row::Service, &svc, "name").await.unwrap()),
            "ویزیت"
        );
        assert_eq!(
            got(row_field(&mut c, Row::Provider, &prov, "title")
                .await
                .unwrap()),
            "متخصص"
        );
        // another kind's id, a missing row and a missing field are all nothing
        assert_eq!(
            row_field(&mut c, Row::Provider, &svc, "name")
                .await
                .unwrap(),
            None
        );
        assert_eq!(
            row_field(&mut c, Row::Service, "nope", "name")
                .await
                .unwrap(),
            None
        );
        assert_eq!(
            row_field(&mut c, Row::Service, &svc, "absent")
                .await
                .unwrap(),
            None
        );
    }
}

#[tokio::test]
async fn the_rows_are_listed_locations_then_providers_then_services_on_or_off() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    for enabled in [true, false] {
        s.set_enabled("appointments", enabled).await;
        let mut c = s.pool().acquire().await.unwrap();
        assert!(sample_rows(&mut c).await.unwrap().is_empty());
    }
    s.set_enabled("appointments", true).await;
    let loc = s
        .create(
            "location",
            json!({"name": "کلینیک", "timezone": "Asia/Tehran"}),
        )
        .await
        .unwrap();
    s.create(
        "service",
        json!({"name": "ویزیت", "duration_min": 30, "location": loc}),
    )
    .await
    .unwrap();
    s.create("provider", json!({"name": "دکتر الف", "location": loc}))
        .await
        .unwrap();
    for enabled in [true, false] {
        s.set_enabled("appointments", enabled).await;
        let mut c = s.pool().acquire().await.unwrap();
        let kinds: Vec<&str> = sample_rows(&mut c)
            .await
            .unwrap()
            .into_iter()
            .map(|(k, _)| k)
            .collect();
        assert_eq!(kinds, ["location", "provider", "service"]);
    }
}
