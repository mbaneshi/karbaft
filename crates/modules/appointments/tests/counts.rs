//! The two counts the server's brief and task rules ask of the booking tables:
//! direct calls, answered the same with the module on or off.

mod own_site;

use karb_core::sdk::{json, sqlx};
use karb_module_appointments::{
    booking_contact, booking_data, day_screen_bookings, has_any_hours, pending_approvals,
    provider_hours, unconfirmed_bookings,
};

#[tokio::test]
async fn count_nothing_on_an_empty_site_on_or_off() {
    let (s, db) = own_site::site().await;
    for enabled in [true, false] {
        s.set_enabled("appointments", enabled).await;
        let mut conn = db.read().await.unwrap();
        assert_eq!(
            day_screen_bookings(&mut conn, "2026-12-27").await.unwrap(),
            0
        );
        assert_eq!(
            unconfirmed_bookings(&mut conn, "2026-12-27").await.unwrap(),
            0
        );
    }
}

#[tokio::test]
async fn one_row_lookups_find_nothing_for_an_unknown_booking_on_or_off() {
    let (s, db) = own_site::site().await;
    for enabled in [true, false] {
        s.set_enabled("appointments", enabled).await;
        let mut conn = db.read().await.unwrap();
        assert_eq!(
            booking_data(&mut conn.records(), "nope").await.unwrap(),
            None
        );
        assert_eq!(
            booking_contact(&mut conn.records(), Some("nope"))
                .await
                .unwrap(),
            None
        );
        assert_eq!(
            booking_contact(&mut conn.records(), None).await.unwrap(),
            None
        );
    }
}

#[tokio::test]
async fn hours_and_pending_lists_are_empty_on_an_empty_site_on_or_off() {
    let (s, db) = own_site::site().await;
    for enabled in [true, false] {
        s.set_enabled("appointments", enabled).await;
        let mut conn = db.read().await.unwrap();
        assert!(!has_any_hours(&mut conn.records()).await.unwrap());
        assert!(
            provider_hours(&mut conn.records())
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            pending_approvals(&mut conn.records(), "2026-12-27")
                .await
                .unwrap()
                .is_empty()
        );
    }
}

/// Every status on one day, a second day, and a booking whose provider is
/// gone: the figures the brief and the task rule show.
#[tokio::test]
async fn the_figures_of_a_full_day_on_or_off() {
    let (s, db) = own_site::site().await;
    let loc = s.create("location", json!({"name": "مطب"})).await.unwrap();
    let svc = s
        .create(
            "service",
            json!({"name": "ویزیت", "duration_min": 10, "location": loc}),
        )
        .await
        .unwrap();
    let mut provs = vec![];
    for name in ["الف", "ب"] {
        let p = json!({"name": name, "location": loc});
        provs.push(s.create("provider", p).await.unwrap());
    }
    let book = async |hour: u32, provider: Option<&str>, day: &str, status: &str| {
        let row = json!({
            "service": svc, "provider": provider, "location": loc,
            "location_mode": "in_person",
            "start_at": format!("{day}T{hour:02}:00:00.000Z"),
            "end_at": format!("{day}T{hour:02}:10:00.000Z"),
            "local_date": day, "status": status,
            "hold_expires_at": "2099-01-01T00:00:00.000Z",
            "name": "نمونه", "mobile": "09120000000", "source": "staff",
        });
        s.create("booking", row).await.unwrap()
    };
    let day = "2026-12-27";
    let all = [
        "held",
        "booked",
        "confirmed",
        "attended",
        "no_show",
        "pending_approval",
        "pending_payment",
        "cancelled",
        "expired",
    ];
    let mut ids = std::collections::HashMap::new();
    for (i, status) in all.into_iter().enumerate() {
        let id = book(5 + i as u32, Some(&provs[0]), day, status).await;
        ids.insert(status, id);
    }
    // Earlier than the other that waits; another day; no provider; one whose
    // provider is gone.
    let early = book(3, Some(&provs[0]), day, "pending_approval").await;
    book(5, Some(&provs[0]), "2026-12-28", "booked").await;
    book(6, None, day, "booked").await;
    book(5, Some(&provs[1]), day, "booked").await;
    sqlx::query("DELETE FROM appointments_provider WHERE id = ?")
        .bind(&provs[1])
        .execute(s.pool())
        .await
        .unwrap();
    for enabled in [true, false] {
        s.set_enabled("appointments", enabled).await;
        let mut c = db.read().await.unwrap();
        assert_eq!(day_screen_bookings(&mut c, day).await.unwrap(), 7);
        assert_eq!(unconfirmed_bookings(&mut c, day).await.unwrap(), 3);
        assert_eq!(unconfirmed_bookings(&mut c, "2026-12-28").await.unwrap(), 1);
        let waiting = pending_approvals(&mut c.records(), day).await.unwrap();
        let order: Vec<&str> = waiting.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(order, [early.as_str(), ids["pending_approval"].as_str()]);
        assert_eq!(waiting[0].1["mobile"], "09120000000");
        assert_eq!(
            booking_contact(&mut c.records(), Some(&early))
                .await
                .unwrap(),
            Some((Some("09120000000".to_owned()), Some(day.to_owned())))
        );
        let one = booking_data(&mut c.records(), &early)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(one["status"], "pending_approval");
    }
}

#[tokio::test]
async fn the_hours_are_a_providers_and_still_valid() {
    let (s, db) = own_site::site().await;
    let loc = s.create("location", json!({"name": "مطب"})).await.unwrap();
    let p = s
        .create("provider", json!({"name": "الف", "location": loc}))
        .await
        .unwrap();
    let pool = s
        .create("resource_pool", json!({"name": "اتاق", "location": loc}))
        .await
        .unwrap();
    let unit = s
        .create("resource_unit", json!({"label": "یک", "pool": pool}))
        .await
        .unwrap();
    for rule in [
        json!({"provider": p, "weekday": "sun", "start": "09:00", "end": "12:00"}),
        json!({"provider": p, "weekday": "mon", "start": "10:00", "end": "13:00"}),
        json!({"provider": p, "weekday": "tue", "start": "10:00", "end": "13:00",
               "valid_from": "2026-01-01", "valid_until": "2026-02-01"}),
        json!({"unit": unit, "weekday": "wed", "start": "10:00", "end": "13:00"}),
    ] {
        s.create("availability_rule", rule).await.unwrap();
    }
    let mut c = db.read().await.unwrap();
    assert!(has_any_hours(&mut c.records()).await.unwrap());
    let row = |d: &str, a: &str, b: &str| (d.to_owned(), a.to_owned(), b.to_owned());
    assert_eq!(
        provider_hours(&mut c.records()).await.unwrap(),
        [row("sun", "09:00", "12:00"), row("mon", "10:00", "13:00")]
    );
}

/// The database refuses a booking or a provider that is not JSON, so no count
/// meets one; a booking without the fields it is counted by is left out.
#[tokio::test]
async fn a_broken_row_is_not_stored_and_a_bare_one_not_counted() {
    let (s, db) = own_site::site().await;
    let loc = s.create("location", json!({"name": "مطب"})).await.unwrap();
    let service = json!({"name": "ویزیت", "duration_min": 10, "location": loc});
    let service = s.create("service", service).await.unwrap();
    let provider = json!({"name": "الف", "location": loc});
    let provider = s.create("provider", provider).await.unwrap();
    let day = "2026-12-27";
    let row = json!({
        "service": service, "provider": provider, "location": loc,
        "location_mode": "in_person", "local_date": day, "status": "booked",
        "start_at": format!("{day}T08:00:00.000Z"),
        "end_at": format!("{day}T08:10:00.000Z"),
        "name": "نمونه", "mobile": "09120000000", "source": "staff",
    });
    s.create("booking", row).await.unwrap();
    for broken in [
        "UPDATE appointments_booking SET data = '{'",
        "UPDATE appointments_provider SET data = '{'",
    ] {
        assert!(sqlx::query(broken).execute(s.pool()).await.is_err());
    }
    let mut c = db.read().await.unwrap();
    assert_eq!(unconfirmed_bookings(&mut c, day).await.unwrap(), 1);
    drop(c);
    let bare = "UPDATE appointments_booking SET data = json_remove(data, '$.status')";
    sqlx::query(bare).execute(s.pool()).await.unwrap();
    let mut c = db.read().await.unwrap();
    assert_eq!(unconfirmed_bookings(&mut c, day).await.unwrap(), 0);
    assert_eq!(day_screen_bookings(&mut c, day).await.unwrap(), 0);
}

/// A stored rule without a field it should have is read with an empty text;
/// who asks leaves it out. It is not an error of the whole list.
#[tokio::test]
async fn an_hours_rule_without_its_start_is_read_with_an_empty_one() {
    let (s, db) = own_site::site().await;
    let loc = s.create("location", json!({"name": "مطب"})).await.unwrap();
    let p = s
        .create("provider", json!({"name": "الف", "location": loc}))
        .await
        .unwrap();
    let rule = json!({"provider": p, "weekday": "sun", "start": "09:00", "end": "12:00"});
    s.create("availability_rule", rule).await.unwrap();
    for (field, left) in [
        ("start", ["sun", "", "12:00"]),
        ("end", ["sun", "", ""]),
        ("weekday", ["", "", ""]),
    ] {
        let sql = "UPDATE appointments_availability_rule SET data = json_remove(data, '$.' || ?)";
        sqlx::query(sql)
            .bind(field)
            .execute(s.pool())
            .await
            .unwrap();
        let mut c = db.read().await.unwrap();
        let [day, start, end] = left.map(str::to_owned);
        assert_eq!(
            provider_hours(&mut c.records()).await.unwrap(),
            [(day, start, end)]
        );
    }
}
