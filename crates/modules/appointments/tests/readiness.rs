//! The first missing booking step, asked by the server for a module that is on
//! or off. It is a direct function, not a command, because a command is
//! refused while its module is off: keep it a function (the module's own
//! setup question must be answerable on a switched-off site).

mod own_site;

use karb_core::sdk::{CommandError, Db, json};
use karb_module_appointments::{first_missing_step, hours_as_seeded};

async fn step(db: &Db) -> Option<&'static str> {
    let mut read = db.read().await.unwrap();
    first_missing_step(&mut read).await.unwrap()
}

#[tokio::test]
async fn names_the_first_step_the_owner_has_not_done() {
    let (s, db) = own_site::site().await;
    assert_eq!(step(&db).await, Some("/e/location"));
    s.create("location", json!({"name": "مطب"})).await.unwrap();
    assert_eq!(step(&db).await, Some("/e/service"));
}

#[tokio::test]
async fn a_switched_off_module_still_names_its_first_missing_step() {
    let (s, db) = own_site::site().await;
    s.set_enabled("appointments", false).await;
    assert_eq!(step(&db).await, Some("/e/location"));
    // and the same command door is closed, which is why this is not a command
    let off = s.run("appointment.upcoming", json!({})).await;
    assert!(
        matches!(off, Err(CommandError::ModuleDisabled)),
        "a command of a switched-off module is refused as disabled: {off:?}"
    );
}

#[tokio::test]
async fn tells_hours_and_providers_apart_from_what_a_pack_wrote() {
    let (s, db) = own_site::site().await;
    let ask = || async {
        let mut read = db.read().await.unwrap();
        hours_as_seeded(&mut read).await.unwrap()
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

/// Every step in the order the owner fills them in, up to a time a visitor can
/// find.
#[tokio::test]
async fn walks_through_every_step_until_a_visitor_can_book() {
    let (s, db) = own_site::site().await;
    let place = s.create("location", json!({"name": "مطب"})).await.unwrap();
    let service = json!({"name": "ویزیت", "duration_min": 30, "location": place});
    let service = s.create("service", service).await.unwrap();
    assert_eq!(step(&db).await, Some("/e/provider"));
    let doctor = json!({"name": "دکتر الف", "location": place});
    let doctor = s.create("provider", doctor).await.unwrap();
    assert_eq!(step(&db).await, Some("/e/provider_service"));
    let link = json!({"provider": doctor, "service": service});
    s.create("provider_service", link).await.unwrap();
    assert_eq!(step(&db).await, Some("/appointments/settings"), "no hours");
    let hours = json!({"provider": doctor, "weekday": "sat", "start": "09:00", "end": "12:00"});
    s.create("availability_rule", hours).await.unwrap();
    assert_eq!(step(&db).await, None);
}
