//! The two counts the server's brief and task rules ask of the booking tables:
//! direct calls, answered the same with the module on or off.

use karb_core::sdk::testkit::TestSite as Site;
use karb_module_appointments::{
    Appointments, booking_contact, booking_data, day_screen_bookings, has_any_hours,
    pending_approvals, provider_hours, unconfirmed_bookings,
};

#[tokio::test]
async fn count_nothing_on_an_empty_site_on_or_off() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    for enabled in [true, false] {
        s.set_enabled("appointments", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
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
    let s = Site::new(vec![Box::new(Appointments)]).await;
    for enabled in [true, false] {
        s.set_enabled("appointments", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        assert_eq!(booking_data(&mut conn, "nope").await.unwrap(), None);
        assert_eq!(
            booking_contact(&mut conn, Some("nope")).await.unwrap(),
            None
        );
        assert_eq!(booking_contact(&mut conn, None).await.unwrap(), None);
    }
}

#[tokio::test]
async fn hours_and_pending_lists_are_empty_on_an_empty_site_on_or_off() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    for enabled in [true, false] {
        s.set_enabled("appointments", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        assert!(!has_any_hours(&mut conn).await.unwrap());
        assert!(provider_hours(&mut conn).await.unwrap().is_empty());
        assert!(
            pending_approvals(&mut conn, "2026-12-27")
                .await
                .unwrap()
                .is_empty()
        );
    }
}
