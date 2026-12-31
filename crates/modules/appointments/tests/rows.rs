//! The server's names read and the rows it lists for its delivery check:
//! direct calls, answered the same with the module on or off.

mod own_site;

use karb_core::sdk::json;
use karb_module_appointments::{BookingNames, booking_names};

#[tokio::test]
async fn the_names_come_back_in_one_answer_and_nothing_for_missing_rows_on_or_off() {
    let (s, db) = own_site::site().await;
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
        let mut c = db.read().await.unwrap();
        // The booking's own place.
        assert_eq!(
            booking_names(&mut c.records(), &svc, Some(&loc), &prov)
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
        let n = booking_names(&mut c.records(), &svc, Some(&other), "")
            .await
            .unwrap();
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
        let n = booking_names(&mut c.records(), &svc, None, "")
            .await
            .unwrap();
        assert_eq!(n.timezone, some("Asia/Tehran"));
        // Another kind's id, an empty id and a missing row are all nothing.
        assert_eq!(
            booking_names(&mut c.records(), &prov, Some(&svc), &svc)
                .await
                .unwrap(),
            BookingNames::default()
        );
        assert_eq!(
            booking_names(&mut c.records(), "nope", Some(""), "nope")
                .await
                .unwrap(),
            BookingNames::default()
        );
    }
}

#[tokio::test]
async fn a_failed_read_is_an_error_not_an_empty_answer() {
    let (s, db) = own_site::site().await;
    karb_core::sdk::sqlx::query("ALTER TABLE appointments_location RENAME TO gone")
        .execute(s.pool())
        .await
        .unwrap();
    let mut c = db.read().await.unwrap();
    assert!(
        booking_names(&mut c.records(), "x", Some("y"), "z")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_stored_row_that_is_not_json_is_an_error_only_for_whom_it_is_asked() {
    let (s, db) = own_site::site().await;
    let loc = s
        .create(
            "location",
            json!({"name": "شعبه", "timezone": "Asia/Tehran"}),
        )
        .await
        .unwrap();
    karb_core::sdk::sqlx::query("UPDATE appointments_location SET data = '{' WHERE id = ?")
        .bind(&loc)
        .execute(s.pool())
        .await
        .unwrap();
    let mut c = db.read().await.unwrap();
    assert!(
        booking_names(&mut c.records(), "x", Some(&loc), "z")
            .await
            .is_err()
    );
    assert_eq!(
        booking_names(&mut c.records(), "x", Some("y"), "z")
            .await
            .unwrap(),
        BookingNames::default()
    );
}
