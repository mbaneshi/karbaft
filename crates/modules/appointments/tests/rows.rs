//! The server's names read and the rows it lists for its delivery check:
//! direct calls, answered the same with the module on or off.

use karb_core::sdk::json;
use karb_core::sdk::testkit::TestSite as Site;
use karb_module_appointments::{Appointments, BookingNames, booking_names, sample_rows};

#[tokio::test]
async fn the_names_come_back_in_one_answer_and_nothing_for_missing_rows_on_or_off() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    let loc = s
        .create(
            "location",
            json!({"name": "کلینیک", "timezone": "Asia/Tehran", "address": "خیابان الف"}),
        )
        .await
        .unwrap();
    let other = s
        .create(
            "location",
            json!({"name": "شعبه دو", "timezone": "Europe/Lisbon"}),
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
    let some = |v: &str| Some(v.to_owned());
    for enabled in [true, false] {
        s.set_enabled("appointments", enabled).await;
        let mut c = s.pool().acquire().await.unwrap();
        // The booking's own place.
        assert_eq!(
            booking_names(&mut c, &svc, Some(&loc), &prov)
                .await
                .unwrap(),
            BookingNames {
                service: some("ویزیت"),
                timezone: some("Asia/Tehran"),
                place: some("کلینیک"),
                address: some("خیابان الف"),
                provider: some("دکتر الف"),
                provider_title: some("متخصص"),
            }
        );
        // A booking's place wins over the service's; an address left out is
        // empty (as the entity stores it), a missing provider is nothing.
        let n = booking_names(&mut c, &svc, Some(&other), "").await.unwrap();
        assert_eq!(
            (
                n.timezone,
                n.place,
                n.address.filter(|a| !a.is_empty()),
                n.provider
            ),
            (some("Europe/Lisbon"), some("شعبه دو"), None, None)
        );
        // No place given: the place the service is given at.
        let n = booking_names(&mut c, &svc, None, "").await.unwrap();
        assert_eq!(n.timezone, some("Asia/Tehran"));
        // Another kind's id, an empty id and a missing row are all nothing.
        assert_eq!(
            booking_names(&mut c, &prov, Some(&svc), &svc)
                .await
                .unwrap(),
            BookingNames::default()
        );
        assert_eq!(
            booking_names(&mut c, "nope", Some(""), "nope")
                .await
                .unwrap(),
            BookingNames::default()
        );
    }
}

#[tokio::test]
async fn a_failed_read_is_an_error_not_an_empty_answer() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    let mut c = s.pool().acquire().await.unwrap();
    karb_core::sdk::sqlx::query("ALTER TABLE appointments_location RENAME TO gone")
        .execute(&mut *c)
        .await
        .unwrap();
    assert!(booking_names(&mut c, "x", Some("y"), "z").await.is_err());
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
