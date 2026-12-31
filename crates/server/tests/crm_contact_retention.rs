//! A contact nobody can read, after 24 months: it goes when its "no" is safe
//! without it, and else it waits for a person (the founder's yes of 31 December
//! 2026 covers only the first).
use karb_core::clock::FixedClock;
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, Value, json, sqlx};
use karb_module_crm::Crm;
use std::sync::Arc;

const PHONE: &str = "09120000001";
const OLD: &str = "2020-01-01T00:00:00.000Z";
/// Within 24 months of the sweep.
const YOUNG: &str = "2025-06-01T00:00:00.000Z";

async fn put(s: &Site, table: &str, id: &str, data: &str, day: &str) {
    let sql =
        format!("UPDATE {table} SET data = ?1, created_at = ?2, updated_at = ?2 WHERE id = ?3");
    let done = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(data)
        .bind(day)
        .bind(id);
    assert_eq!(done.execute(s.pool()).await.unwrap().rows_affected(), 1);
}

async fn sweep(s: &Site) -> u64 {
    let clock = Arc::new(FixedClock("2026-12-31T09:00:00Z".parse().unwrap()));
    let defs = [s.def("crm_contact")];
    let swept = karb_core::retention::sweep(s.pool(), &defs, clock).await;
    swept.unwrap().purged
}

async fn feed(s: &Site) -> Value {
    let system = Actor {
        perms: vec!["crm:system".into()],
        ..Actor::system()
    };
    let noon = "2026-12-20T09:00:00Z".parse().unwrap();
    let out = s.run_at(&system, "crm.notice.feed", json!({}), noon).await;
    out.unwrap()["queued"].clone()
}

/// What happened to the contact before its row broke.
#[derive(Debug, Clone, Copy)]
enum Before {
    SaidNo,
    SaidNothing,
    /// The "no" was taken back on the contact.
    TookBack,
    /// A person has lifted it on the business; the contact still says it.
    LiftedOnTheBusiness,
    /// It said "no" and stands at another business since, which has it too.
    Moved,
    /// The business was deleted when the row no longer named it.
    BusinessGone,
    /// The business can't be read either.
    BusinessBroken,
    /// Put in by a hand: the log knows nothing of it.
    NoLine,
}

async fn broken(before: Before, data: &str, day: &str) -> (Site, String, String) {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let rules = json!({"optout_line": "لغو ۱۱", "quiet_from_hour": 21, "quiet_to_hour": 8});
    s.run("crm.outreach.settings_set", rules).await.unwrap();
    let business = s
        .create("crm_business", json!({"name": "یک"}))
        .await
        .unwrap();
    let no = !matches!(before, Before::SaidNothing);
    let person = json!({"business": business, "name": "ن", "phone": PHONE, "do_not_contact": no});
    let contact = s.create("crm_contact", person.clone()).await.unwrap();
    let write = async |kind: &str, id: &str, version: i64, data: Value| {
        let input = json!({"id": id, "version": version, "data": data});
        s.run(&format!("{kind}.update"), input).await.unwrap();
    };
    let mut at = business.clone();
    match before {
        Before::TookBack => {
            let mut data = person;
            data["do_not_contact"] = json!(false);
            write("crm_contact", &contact, 1, data).await;
            write("crm_business", &business, 2, json!({"name": "یک"})).await;
        }
        Before::LiftedOnTheBusiness => {
            write("crm_business", &business, 2, json!({"name": "یک"})).await;
        }
        Before::Moved => {
            at = s
                .create("crm_business", json!({"name": "دو"}))
                .await
                .unwrap();
            let mut data = person;
            data["business"] = json!(at);
            write("crm_contact", &contact, 1, data).await;
        }
        Before::NoLine => {
            // As a row that came by hand: under an id the log never saw.
            let sql = "UPDATE crm_crm_contact SET id = 'by-hand' WHERE id = ?";
            let done = sqlx::query(sql).bind(&contact).execute(s.pool()).await;
            done.unwrap();
        }
        _ => {}
    }
    let contact = match before {
        Before::NoLine => "by-hand".to_owned(),
        _ => contact,
    };
    put(&s, "crm_crm_contact", &contact, data, day).await;
    match before {
        Before::BusinessGone => {
            let input = json!({"id": business, "version": 2});
            s.run("crm_business.delete", input).await.unwrap();
        }
        Before::BusinessBroken => put(&s, "crm_crm_business", &business, "null", OLD).await,
        _ => {}
    }
    (s, contact, at)
}

#[tokio::test]
async fn an_unreadable_contact_goes_only_when_its_no_is_safe() {
    let twice = format!(r#"{{"name":"ن","phone":"{PHONE}","phone":""}}"#);
    for (before, goes) in [
        (Before::SaidNo, true),
        (Before::SaidNothing, true),
        (Before::TookBack, true),
        (Before::Moved, true),
        (Before::LiftedOnTheBusiness, false),
        (Before::BusinessGone, false),
        (Before::BusinessBroken, false),
        (Before::NoLine, false),
    ] {
        for data in ["null", "[]", twice.as_str()] {
            let (s, contact, at) = broken(before, data, OLD).await;
            assert_eq!(sweep(&s).await, u64::from(goes), "{before:?} {data}");
            let left = s.get("crm_contact", &contact).await.is_some();
            assert_eq!(left, !goes, "{before:?} {data}");
            if goes && !matches!(before, Before::SaidNothing | Before::TookBack) {
                // Its business is closed without it.
                let closed = s.run("crm.contact.closed", json!({})).await.unwrap();
                let closed = closed["businesses"].as_array().unwrap().clone();
                assert!(closed.contains(&json!(at)), "{before:?} {closed:?}");
            }
            // Not a day too soon.
            let (s, _, _) = broken(before, data, YOUNG).await;
            assert_eq!(sweep(&s).await, 0, "{before:?} {data}, young");
        }
    }
}

/// While it stays nobody is written to; once it has gone the others get their
/// message, and its own business doesn't.
#[tokio::test]
async fn when_it_has_gone_the_others_get_their_message_and_its_business_none() {
    for (before, goes) in [(Before::SaidNo, true), (Before::NoLine, false)] {
        let (s, _, own) = broken(before, r#"{"name":"ن"}"#, OLD).await;
        let other = json!({"name": "دیگر", "phone": "09120000002"});
        let other = s.create("crm_business", other).await.unwrap();
        // The other is written to; the own business said no before that.
        for business in [&own, &other] {
            let deal = json!({"business": business, "title": "x", "stage": "active"});
            s.create("crm_opportunity", deal).await.unwrap();
        }
        let notice = json!({"key": "k", "body": "خبر", "businesses": [own, other], "confirmed": 2});
        let accepted = s.run("crm.notice.send", notice).await.unwrap();
        assert_eq!(accepted["accepted"], 1);
        sqlx::query("UPDATE crm_crm_contact SET data = 'null'")
            .execute(s.pool())
            .await
            .unwrap();
        // Its deal has been still for as long, or that alone would keep it.
        sqlx::query("UPDATE crm_crm_opportunity SET updated_at = ?")
            .bind(OLD)
            .execute(s.pool())
            .await
            .unwrap();
        assert_eq!(feed(&s).await, 0, "{before:?}");
        assert_eq!(sweep(&s).await, u64::from(goes));
        assert_eq!(feed(&s).await, i64::from(goes), "{before:?}");
    }
}

/// One nobody can read takes no sound contact's day away, nor brings it sooner.
#[tokio::test]
async fn sound_contacts_go_as_before() {
    let (s, odd, business) = broken(Before::NoLine, "null", OLD).await;
    let mut want = vec![odd];
    for (name, day, stays) in [("old", OLD, false), ("young", YOUNG, true)] {
        let data = json!({"business": business, "name": name});
        let id = s.create("crm_contact", data.clone()).await.unwrap();
        put(&s, "crm_crm_contact", &id, &data.to_string(), day).await;
        if stays {
            want.push(id);
        }
    }
    // Kept by a deal that moved lately.
    let busy = s
        .create("crm_business", json!({"name": "در کار"}))
        .await
        .unwrap();
    let deal = json!({"business": busy, "title": "x"});
    let deal = s.create("crm_opportunity", deal.clone()).await.unwrap();
    let data = json!({"business": busy, "name": "x"});
    let kept = s.create("crm_contact", data.clone()).await.unwrap();
    put(&s, "crm_crm_contact", &kept, &data.to_string(), OLD).await;
    let deal_data = json!({"business": busy, "title": "x"}).to_string();
    put(&s, "crm_crm_opportunity", &deal, &deal_data, YOUNG).await;
    want.push(kept);
    assert_eq!(sweep(&s).await, 1);
    let sql = "SELECT id FROM crm_crm_contact ORDER BY id";
    let mut left: Vec<String> = sqlx::query_scalar(sql).fetch_all(s.pool()).await.unwrap();
    left.sort();
    want.sort();
    assert_eq!(left, want);
}

/// What the row itself still says is heard too: a hand that broke it may have
/// written what the log doesn't know. And a business that moved lately keeps
/// it, as it keeps a sound contact.
#[tokio::test]
async fn what_the_row_says_and_a_business_that_moves_keep_it() {
    let own = |s: &str, business: &str| s.replace("OWN", business);
    for (what, data, said_nothing, said_no) in [
        // (the row, does it go when the log knows of no "no", and when the
        // business is closed)
        (
            "a number twice",
            r#"{"business":"OWN","phone":"1","phone":"2"}"#,
            true,
            true,
        ),
        (
            "its own no",
            r#"{"business":"OWN","do_not_contact":true,"phone":"1","phone":"2"}"#,
            false,
            true,
        ),
        (
            "no, then false",
            r#"{"do_not_contact":true,"do_not_contact":false}"#,
            false,
            true,
        ),
        (
            "false, then no",
            r#"{"do_not_contact":false,"do_not_contact":true}"#,
            false,
            true,
        ),
        (
            "false twice",
            r#"{"do_not_contact":false,"do_not_contact":false}"#,
            true,
            true,
        ),
        (
            "an odd no",
            r#"{"do_not_contact":"","phone":"1","phone":"2"}"#,
            false,
            true,
        ),
        (
            "a letter as a number",
            r#"{"do_not_contac\u0074":true,"phone":"1","phone":"2"}"#,
            false,
            true,
        ),
        (
            "another business",
            r#"{"business":"other","phone":"1","phone":"2"}"#,
            false,
            false,
        ),
        (
            "its own and another",
            r#"{"business":"OWN","business":"other"}"#,
            false,
            false,
        ),
        (
            "no business in it",
            r#"{"business":null,"phone":"1","phone":"2"}"#,
            false,
            false,
        ),
        (
            "a record in a list",
            r#"[{"do_not_contact":true}]"#,
            false,
            true,
        ),
        ("a list without the word", "[1]", true, true),
        (
            "cut off after the word",
            r#"{"do_not_contact":tr"#,
            false,
            true,
        ),
        (
            "cut off after it, a letter as a number",
            r#"{"do_not_contac\u0074":tr"#,
            false,
            true,
        ),
        ("cut off", r#"{"phone":"1"#, true, true),
    ] {
        for (before, goes) in [
            (Before::SaidNothing, said_nothing),
            (Before::SaidNo, said_no),
        ] {
            for moved in [None, Some("deal"), Some("activity")] {
                let (s, contact, business) = broken(before, "null", OLD).await;
                let deal = json!({"business": business, "title": "x"});
                let id = s.create("crm_opportunity", deal.clone()).await.unwrap();
                let note = json!({"opportunity": id, "kind": "note", "summary": "x",
                                  "occurred_at": "2026-12-01T09:00:00Z"});
                let note_id = s.create("crm_activity", note.clone()).await.unwrap();
                let day = |is: &str| if moved == Some(is) { YOUNG } else { OLD };
                put(
                    &s,
                    "crm_crm_opportunity",
                    &id,
                    &deal.to_string(),
                    day("deal"),
                )
                .await;
                put(
                    &s,
                    "crm_crm_activity",
                    &note_id,
                    &note.to_string(),
                    day("activity"),
                )
                .await;
                // Its index refuses what is no JSON.
                sqlx::raw_sql("DROP INDEX crm_crm_contact_business_ref")
                    .execute(s.pool())
                    .await
                    .unwrap();
                put(&s, "crm_crm_contact", &contact, &own(data, &business), OLD).await;
                let want = u64::from(goes && moved.is_none());
                assert_eq!(sweep(&s).await, want, "{what}, {before:?}, moved {moved:?}");
            }
        }
    }
}
