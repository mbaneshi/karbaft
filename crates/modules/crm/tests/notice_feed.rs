//! The job that hands a confirmed notice to the outbox: a receiver whose rows
//! have become odd since the confirmation is left out, and the others get
//! their message, once.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, Value, json, sqlx};
use karb_module_crm::Crm;

async fn client(s: &Site, n: u32) -> String {
    let business = json!({"name": format!("کسب {n}"), "phone": format!("0912000000{n}")});
    let business = s.create("crm_business", business).await.unwrap();
    let deal = json!({"business": business, "title": "x", "stage": "active"});
    s.create("crm_opportunity", deal).await.unwrap();
    let contact = json!({"business": business, "name": "ن", "phone": format!("0935000000{n}")});
    s.create("crm_contact", contact).await.unwrap();
    business
}

async fn feed(s: &Site) -> Result<Value, String> {
    let system = Actor {
        perms: vec!["crm:system".into()],
        ..Actor::system()
    };
    let noon = "2026-12-20T09:00:00Z".parse().unwrap();
    let out = s.run_at(&system, "crm.notice.feed", json!({}), noon).await;
    out.map_err(|e| format!("{e:?}"))
}

#[tokio::test]
async fn an_odd_receiver_takes_nobody_elses_message() {
    // What the first receiver's rows hold when the job comes, and whether it
    // gets its message all the same.
    for (what, sql, sent) in [
        (
            "its business is gone",
            "DELETE FROM crm_crm_business WHERE id = ?",
            false,
        ),
        (
            "its business is no record",
            "UPDATE crm_crm_business SET data = 'null' WHERE id = ?",
            true,
        ),
        (
            "its business is a list",
            "UPDATE crm_crm_business SET data = '[]' WHERE id = ?",
            true,
        ),
        (
            "its name is a number",
            "UPDATE crm_crm_business SET data = json_set(data, '$.name', 5) WHERE id = ?",
            true,
        ),
        (
            "its contact's phone is a number",
            "UPDATE crm_crm_contact SET data = json_set(data, '$.phone', 5) WHERE json_extract(data, '$.business') = ?",
            true,
        ),
        (
            "its contact's phone is a list",
            "UPDATE crm_crm_contact SET data = json_set(data, '$.phone', json('[1]')) WHERE json_extract(data, '$.business') = ?",
            true,
        ),
        (
            "its contact's chat is an object",
            "UPDATE crm_crm_contact SET data = json_set(data, '$.bale_id', json('{}')) WHERE json_extract(data, '$.business') = ?",
            true,
        ),
        (
            "its no is a word",
            "UPDATE crm_crm_contact SET data = json_set(data, '$.do_not_contact', 'yes') WHERE json_extract(data, '$.business') = ?",
            true,
        ),
        (
            "its deal is no record",
            "UPDATE crm_crm_opportunity SET data = 'null' WHERE json_extract(data, '$.business') = ?",
            false,
        ),
        (
            "its deal's stage is a number",
            "UPDATE crm_crm_opportunity SET data = json_set(data, '$.stage', 5) WHERE json_extract(data, '$.business') = ?",
            false,
        ),
    ] {
        let s = Site::new(vec![Box::new(Crm)]).await;
        let rules = json!({"optout_line": "لغو ۱۱", "quiet_from_hour": 21, "quiet_to_hour": 8});
        s.run("crm.outreach.settings_set", rules).await.unwrap();
        let odd = client(&s, 1).await;
        let good = client(&s, 2).await;
        let notice = json!({"key": "k", "body": "خبر", "businesses": [odd, good], "confirmed": 2});
        s.run("crm.notice.send", notice).await.unwrap();
        // First in the queue, whatever its id.
        let first: String =
            sqlx::query_scalar("SELECT business_id FROM crm_notice_to ORDER BY rowid")
                .fetch_one(s.pool())
                .await
                .unwrap();
        let (bad, other) = if first == odd { (1, 2) } else { (2, 1) };
        let spoiled = sqlx::query(sql)
            .bind(&first)
            .execute(s.pool())
            .await
            .unwrap();
        assert_eq!(spoiled.rows_affected(), 1, "{what}");
        feed(&s).await.unwrap_or_else(|e| panic!("{what}: {e}"));
        let to = |n: u32| [format!("0912000000{n}"), format!("0935000000{n}")];
        // Now, and after another round of the job: nobody gets it twice.
        for _ in 0..2 {
            let got: Vec<String> = s.outbox().await.into_iter().map(|m| m.1).collect();
            let of = |n| got.iter().filter(|g| to(n).contains(g)).count();
            assert_eq!(
                (of(bad), of(other)),
                (usize::from(sent), 1),
                "{what}: {got:?}"
            );
            feed(&s).await.unwrap();
        }
    }
}
