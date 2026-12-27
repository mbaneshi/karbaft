//! The server's question about which opened offers still wait for a reminder:
//! a direct call, answered the same with the module on or off.

use karb_core::sdk::sqlx;
use karb_core::sdk::testkit::TestSite as Site;
use karb_module_crm::{Crm, unreminded_offers};

#[tokio::test]
async fn only_offers_not_yet_reminded_come_back_oldest_first_on_or_off() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    for enabled in [true, false] {
        s.set_enabled("crm", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        assert!(unreminded_offers(&mut conn).await.unwrap().is_empty());
    }
    for (offer, opened, nudged) in [
        (7_i64, "2026-12-02T09:00:00.000Z", None),
        (3, "2026-12-01T09:00:00.000Z", None),
        (
            5,
            "2026-12-01T08:00:00.000Z",
            Some("2026-12-03T09:00:00.000Z"),
        ),
    ] {
        sqlx::query("INSERT INTO crm_offer_seen (offer, opened_at, nudged_at) VALUES (?, ?, ?)")
            .bind(offer)
            .bind(opened)
            .bind(nudged)
            .execute(s.pool())
            .await
            .unwrap();
    }
    for enabled in [true, false] {
        s.set_enabled("crm", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        assert_eq!(
            unreminded_offers(&mut conn).await.unwrap(),
            [
                (3, "2026-12-01T09:00:00.000Z".to_owned()),
                (7, "2026-12-02T09:00:00.000Z".to_owned())
            ]
        );
    }
}
