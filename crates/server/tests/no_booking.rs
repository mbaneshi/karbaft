//! The build that leaves booking out answers every question with "nothing",
//! for every function of `booking_facts` and every name the program asks.
#![cfg(not(feature = "appointments"))]

use karb_core::module::ModuleRegistry;
use karb_server::booking_facts::*;
use serde_json::json;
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
    assert_eq!(zone(site, "x").await.unwrap(), None);
    // Where nothing counts, nothing is let through.
    let sent = one_more_send(&modules, "x", chrono::Utc::now());
    assert!(matches!(sent, Err(Some(_))), "{sent:?}");
    for (name, narrow) in [
        ("appointments.seeded", json!({})),
        ("appointments.written_hours", json!({})),
        ("appointments.contact", json!({"booking": "x"})),
        ("appointments.to_approve", json!({"day": "2026-12-27"})),
    ] {
        assert_eq!(modules.ask(&pool, name, narrow).await.unwrap(), None);
    }
}
