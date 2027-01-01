//! The first opening of a sent offer's page is recorded once
//! (`crm.offer.opened`).

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{json, sqlx};
use karb_module_crm::Crm;

#[tokio::test]
async fn an_opening_is_recorded_once() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    sqlx::query(
        "INSERT INTO crm_offer (id, opportunity_id, business_id, state, token, what_we_do,
             included, not_included, price_rial, payment_terms, valid_days, sent_at)
         VALUES (7, 'o', 'b', 'ready', 't', '', '', '', 0, '', 1, '2026-12-01T09:00:00.000Z')",
    )
    .execute(s.pool())
    .await
    .unwrap();
    for recorded in [true, false] {
        let out = s.run("crm.offer.opened", json!({"token": "t"})).await;
        assert_eq!(out.unwrap(), json!({"recorded": recorded}));
    }
}
