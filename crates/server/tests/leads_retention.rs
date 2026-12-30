//! A lead is personal data: when its time is over the sweep takes the lead and
//! its follow-up row with it. Here because the sweep is a kernel call.
#![cfg(feature = "leads")]

use chrono::{Duration, Utc};
use karb_core::clock::FixedClock;
use karb_core::sdk::sqlx;
use karb_core::sdk::testkit::TestSite;
use serde_json::json;
use std::sync::Arc;

#[tokio::test]
async fn the_follow_up_row_goes_when_the_lead_is_erased_by_its_age() {
    let s = TestSite::new(karb_modules::all()).await;
    let data = json!({"name": "نام آزمایشی", "phone": "09120000000", "message": "پیام آزمایشی",
                      "page": "contact", "consent": true});
    let lead = s
        .run_as(&s.visitor(), "lead.intake", json!({ "data": data }))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    s.run("lead.followup.claim", json!({ "id": lead }))
        .await
        .unwrap();
    let rows = async || -> (i64, i64) {
        sqlx::query_as(
            "SELECT (SELECT COUNT(*) FROM leads_lead), (SELECT COUNT(*) FROM leads_follow_up)",
        )
        .fetch_one(s.pool())
        .await
        .unwrap()
    };
    let sweep = async |days: i64| {
        let clock = Arc::new(FixedClock(Utc::now() + Duration::days(days)));
        karb_core::retention::sweep(s.pool(), &[s.def("lead")], clock)
            .await
            .unwrap()
            .purged
    };
    assert_eq!(rows().await, (1, 1));
    assert_eq!(sweep(729).await, 0);
    assert_eq!(rows().await, (1, 1));
    assert_eq!(sweep(731).await, 1);
    assert_eq!(rows().await, (0, 0));
}
