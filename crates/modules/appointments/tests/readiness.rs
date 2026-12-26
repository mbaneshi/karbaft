//! The first missing booking step, asked by the server for a module that is on
//! or off. It is a direct function, not a command, because a command is
//! refused while its module is off: keep it a function (the module's own
//! setup question must be answerable on a switched-off site).

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, json};
use karb_module_appointments::{Appointments, first_missing_step};

async fn step(s: &Site) -> Option<&'static str> {
    let mut conn = s.pool().acquire().await.unwrap();
    first_missing_step(&mut conn).await.unwrap()
}

#[tokio::test]
async fn names_the_first_step_the_owner_has_not_done() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    assert_eq!(step(&s).await, Some("/e/location"));
    s.create("location", json!({"name": "مطب"})).await.unwrap();
    assert_eq!(step(&s).await, Some("/e/service"));
}

#[tokio::test]
async fn a_switched_off_module_still_names_its_first_missing_step() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    s.set_enabled("appointments", false).await;
    assert_eq!(step(&s).await, Some("/e/location"));
    // and the same command door is closed, which is why this is not a command
    let off = s.run("appointment.upcoming", json!({})).await;
    assert!(
        off.is_err(),
        "a command of a switched-off module is refused"
    );
}
