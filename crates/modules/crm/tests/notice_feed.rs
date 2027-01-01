//! The job that hands a confirmed notice to the outbox: a receiver whose rows
//! have become odd since the confirmation is left out, and the others get
//! their message, once. Only a business or a contact nobody can read holds all
//! of them: it may have said "no", for a number another one has, too.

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

/// What becomes of the first receiver's message, and of the other's.
#[derive(Clone, Copy, PartialEq)]
enum Then {
    /// Both get theirs.
    Sent,
    /// The first is left out, the other gets theirs.
    LeftOut,
    /// Nobody gets one while that record can't be read.
    AllWait,
}
use Then::{AllWait, LeftOut, Sent};

#[tokio::test]
async fn an_odd_receiver_takes_nobody_elses_message() {
    // What the first receiver's rows hold when the job comes.
    for (what, sql, then) in [
        (
            "its business is gone",
            "DELETE FROM crm_crm_business WHERE id = ?",
            LeftOut,
        ),
        (
            "its business is no record",
            "UPDATE crm_crm_business SET data = 'null' WHERE id = ?",
            AllWait,
        ),
        (
            "its business is a list",
            "UPDATE crm_crm_business SET data = '[]' WHERE id = ?",
            AllWait,
        ),
        (
            "its name is a number",
            "UPDATE crm_crm_business SET data = json_set(data, '$.name', 5) WHERE id = ?",
            Sent,
        ),
        (
            "its contact's phone is a number",
            "UPDATE crm_crm_contact SET data = json_set(data, '$.phone', 5) WHERE json_extract(data, '$.business') = ?",
            Sent,
        ),
        (
            "its contact's phone is a list",
            "UPDATE crm_crm_contact SET data = json_set(data, '$.phone', json('[1]')) WHERE json_extract(data, '$.business') = ?",
            Sent,
        ),
        (
            "its contact's chat is an object",
            "UPDATE crm_crm_contact SET data = json_set(data, '$.bale_id', json('{}')) WHERE json_extract(data, '$.business') = ?",
            Sent,
        ),
        // Somebody put it there: any value but null, false and 0 is a "no".
        (
            "its no is a word",
            "UPDATE crm_crm_contact SET data = json_set(data, '$.do_not_contact', 'yes') WHERE json_extract(data, '$.business') = ?",
            LeftOut,
        ),
        (
            "its deal is no record",
            "UPDATE crm_crm_opportunity SET data = 'null' WHERE json_extract(data, '$.business') = ?",
            LeftOut,
        ),
        (
            "its deal's stage is a number",
            "UPDATE crm_crm_opportunity SET data = json_set(data, '$.stage', 5) WHERE json_extract(data, '$.business') = ?",
            LeftOut,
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
        let round = feed(&s).await.unwrap_or_else(|e| panic!("{what}: {e}"));
        let to = |n: u32| [format!("0912000000{n}"), format!("0935000000{n}")];
        let got = async |n: u32| {
            let sent = s.outbox().await;
            sent.iter().filter(|m| to(n).contains(&m.1)).count()
        };
        let waiting = s.inbox_sources();
        let waiting = waiting.iter().find(|i| i.name() == "crm_unreadable_no");
        let waiting = waiting.unwrap();
        assert_eq!(
            waiting.count().await.unwrap(),
            u64::from(then == AllWait),
            "{what}: the inbox"
        );
        if then == AllWait {
            // Nobody, now and after another round; the page names the record.
            assert_eq!(round["held"]["rows"][0]["id"], json!(first), "{what}");
            feed(&s).await.unwrap();
            assert_eq!((got(bad).await, got(other).await), (0, 0), "{what}");
            let page = s.run("crm.notice.result", json!({"key": "k"})).await;
            assert_eq!(page.unwrap()["held"]["waiting"], 2, "{what}");
            // A person writes it anew, and that it said no "no": both go.
            let whole = json!({"name": "کسب", "phone": format!("0912000000{bad}")});
            let anew = json!({"id": first, "version": 1, "data": whole});
            s.run("crm_business.update", anew).await.unwrap();
            assert_eq!(waiting.count().await.unwrap(), 0, "{what}: the inbox");
            feed(&s).await.unwrap();
        } else {
            assert_eq!(round["held"], Value::Null, "{what}");
        }
        // Now, and after another round of the job: nobody gets it twice.
        for _ in 0..2 {
            assert_eq!(
                (got(bad).await, got(other).await),
                (usize::from(then != LeftOut), 1),
                "{what}"
            );
            feed(&s).await.unwrap();
        }
    }
}
