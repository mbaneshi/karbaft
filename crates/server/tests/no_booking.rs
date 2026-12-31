//! The build that leaves booking out answers every question with "nothing",
//! for every function of `booking_facts`.
#![cfg(not(feature = "appointments"))]

use karb_core::module::ModuleRegistry;
use karb_server::booking_facts::*;
use std::sync::Arc;

#[tokio::test]
async fn a_build_without_booking_answers_nothing_to_every_question() {
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let modules = ModuleRegistry::build(
        vec![],
        vec![],
        pool.clone(),
        &mut karb_core::settings::Registry::new(),
        &mut karb_core::command::Commands::new(Arc::new(karb_core::policy::RolePolicy)),
        &karb_core::capability::Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap();
    let site = (&modules, &pool);
    assert_eq!(hours_as_seeded(&pool).await.unwrap(), (false, false, false));
    let count = unconfirmed_bookings(site, "2026-12-27").await.unwrap();
    assert_eq!(count, 0);
    assert_eq!(booking_contact(site, Some("x")).await.unwrap(), None);
    assert_eq!(booking_data(site, "x").await.unwrap(), None);
    let waiting = pending_approvals(site, "2026-12-27").await.unwrap();
    assert!(waiting.is_empty());
    assert!(provider_hours(site).await.unwrap().is_empty());
    assert!(!has_any_hours(site).await.unwrap());
    assert_eq!(
        booking_names(site, "x", None, "y").await.unwrap(),
        BookingNames::default()
    );
}
