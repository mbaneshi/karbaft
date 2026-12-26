//! The two counts the server's brief and task rules ask of the booking tables:
//! direct calls, answered the same with the module on or off.

use karb_core::sdk::testkit::TestSite as Site;
use karb_module_appointments::{Appointments, day_screen_bookings, unconfirmed_bookings};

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
