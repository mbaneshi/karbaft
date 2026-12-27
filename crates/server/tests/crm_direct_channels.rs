//! What the CRM offers the channels module: contact lookups by phone and Bale
//! id, the contact's flags, and a Bale send under the CRM's own rules.

use karb_core::clock::FixedClock;
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Ctx, json, sqlx};
use karb_module_crm::Crm;
use karb_module_crm::direct;
use std::sync::Arc;

/// 2026-12-17 12:30 in Tehran: inside the default sending hours.
const DAYTIME: &str = "2026-12-17T09:00:00Z";

async fn site() -> Site {
    Site::new(vec![Box::new(Crm)]).await
}

fn ctx(s: &Site) -> Ctx {
    Ctx {
        clock: Arc::new(FixedClock(DAYTIME.parse().unwrap())),
        ..Ctx::system(s.owner().clone())
    }
}

async fn business(s: &Site, do_not_contact: bool) -> String {
    s.create(
        "crm_business",
        json!({"name": "کسب‌وکار نمونه", "city": "شیراز", "do_not_contact": do_not_contact}),
    )
    .await
    .unwrap()
}

async fn contact(s: &Site, business: &str, extra: serde_json::Value) -> String {
    let mut data = json!({"business": business, "name": "مخاطب نمونه", "how_obtained": "نمونه"});
    for (k, v) in extra.as_object().unwrap() {
        data[k] = v.clone();
    }
    s.create("crm_contact", data).await.unwrap()
}

#[tokio::test]
async fn phone_lookup_matches_any_format() {
    let s = site().await;
    let b = business(&s, false).await;
    let c = contact(&s, &b, json!({"phone": "09121234567"})).await;
    let mut conn = s.pool().acquire().await.unwrap();
    for asked in [
        "+989121234567",
        "989121234567",
        "0912 123 4567",
        "۰۹۱۲۱۲۳۴۵۶۷",
    ] {
        assert_eq!(
            direct::contact_by_phone(&mut conn, asked).await.unwrap(),
            Some(c.clone()),
            "{asked}"
        );
    }
    assert_eq!(
        direct::contact_by_phone(&mut conn, "09120000000")
            .await
            .unwrap(),
        None
    );
}

#[tokio::test]
async fn phone_lookup_with_two_matches_is_none() {
    let s = site().await;
    let b = business(&s, false).await;
    contact(&s, &b, json!({"phone": "09121234567"})).await;
    contact(&s, &b, json!({"phone": "+98 912 123 4567"})).await;
    let mut conn = s.pool().acquire().await.unwrap();
    assert_eq!(
        direct::contact_by_phone(&mut conn, "09121234567")
            .await
            .unwrap(),
        None
    );
}

#[tokio::test]
async fn bale_lookup_finds_one() {
    let s = site().await;
    let b = business(&s, false).await;
    let c = contact(&s, &b, json!({"bale_id": "551234777"})).await;
    contact(&s, &b, json!({"bale_id": "551234888"})).await;
    let mut conn = s.pool().acquire().await.unwrap();
    assert_eq!(
        direct::contact_by_bale_id(&mut conn, "551234777")
            .await
            .unwrap(),
        Some(c)
    );
    assert_eq!(
        direct::contact_by_bale_id(&mut conn, "1").await.unwrap(),
        None
    );
}

#[tokio::test]
async fn send_bale_refuses_a_closed_contact() {
    let s = site().await;
    // The contact itself says no.
    let b = business(&s, false).await;
    let c = contact(
        &s,
        &b,
        json!({"bale_id": "551234777", "do_not_contact": true}),
    )
    .await;
    let mut conn = s.pool().acquire().await.unwrap();
    let out = direct::send_bale(&mut conn, &ctx(&s), "channels", &c, "551234777", "سلام")
        .await
        .unwrap();
    assert_eq!(out, Err("do_not_contact"));

    // Its business is closed by another contact.
    let b2 = business(&s, false).await;
    contact(&s, &b2, json!({"do_not_contact": true})).await;
    let c2 = contact(&s, &b2, json!({"bale_id": "551234999"})).await;
    let out = direct::send_bale(&mut conn, &ctx(&s), "channels", &c2, "551234999", "سلام")
        .await
        .unwrap();
    assert_eq!(out, Err("do_not_contact"));
    drop(conn);
    assert!(s.outbox().await.is_empty());
}

#[tokio::test]
async fn send_bale_queues_and_counts() {
    let s = site().await;
    let b = business(&s, false).await;
    let c = contact(&s, &b, json!({"bale_id": "551234777"})).await;
    let mut conn = s.pool().acquire().await.unwrap();
    let id = direct::send_bale(&mut conn, &ctx(&s), "channels", &c, "551234777", "سلام")
        .await
        .unwrap()
        .expect("queued");
    assert!(!id.is_empty());
    let long = "ا".repeat(direct::MAX_SMS_CHARS + 1);
    let out = direct::send_bale(&mut conn, &ctx(&s), "channels", &c, "551234777", &long)
        .await
        .unwrap();
    assert_eq!(out, Err("body_too_long"));
    drop(conn);
    let outbox = s.outbox().await;
    assert_eq!(outbox.len(), 1);
    assert_eq!(outbox[0].0, "bale");
    assert_eq!(outbox[0].1, "551234777");
    assert_eq!(outbox[0].2, "سلام", "no opt-out line on Bale");
    let counted: Vec<(String,)> = sqlx::query_as("SELECT source FROM crm_outreach_direct")
        .fetch_all(s.pool())
        .await
        .unwrap();
    assert_eq!(counted, vec![("channels".to_owned(),)]);
}

#[tokio::test]
async fn contact_flags_of_a_deleted_contact_is_none() {
    let s = site().await;
    let b = business(&s, false).await;
    let c = contact(
        &s,
        &b,
        json!({"phone": "09121234567", "bale_id": "5", "offers_ok": true}),
    )
    .await;
    let mut conn = s.pool().acquire().await.unwrap();
    let flags = direct::contact_flags(&mut conn, &c).await.unwrap().unwrap();
    assert_eq!(flags.phone.as_deref(), Some("09121234567"));
    assert_eq!(flags.bale_id.as_deref(), Some("5"));
    assert!(flags.offers_ok && !flags.do_not_contact);
    drop(conn);
    let row = s.get("crm_contact", &c).await.unwrap();
    s.run(
        "crm_contact.delete",
        json!({"id": c, "version": row["version"]}),
    )
    .await
    .unwrap();
    let mut conn = s.pool().acquire().await.unwrap();
    assert!(
        direct::contact_flags(&mut conn, &c)
            .await
            .unwrap()
            .is_none()
    );
}
