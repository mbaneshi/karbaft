//! The first missing booking step, asked by the server for a module that is on
//! or off. It is a direct function, not a command, because a command is
//! refused while its module is off: keep it a function (the module's own
//! setup question must be answerable on a switched-off site).

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, json};
use karb_module_appointments::{Appointments, first_missing_step, hours_as_seeded};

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
        matches!(off, Err(CommandError::ModuleDisabled)),
        "a command of a switched-off module is refused as disabled: {off:?}"
    );
}

#[tokio::test]
async fn tells_hours_and_providers_apart_from_what_a_pack_wrote() {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    let ask = || async {
        let mut conn = s.pool().acquire().await.unwrap();
        hours_as_seeded(&mut conn).await.unwrap()
    };
    assert_eq!(ask().await, (false, false, false));
    let loc = s.create("location", json!({"name": "مطب"})).await.unwrap();
    s.create("provider", json!({"name": "دکتر الف", "location": loc}))
        .await
        .unwrap();
    // a provider the owner made: there is one, and none is as a pack wrote it
    assert_eq!(ask().await, (false, false, true));
    // the same answer with the module switched off
    s.set_enabled("appointments", false).await;
    assert_eq!(ask().await, (false, false, true));
}
