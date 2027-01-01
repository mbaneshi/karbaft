//! A "no" also takes back what is on its way to that person and hasn't left;
//! what isn't the CRM's own stays.
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, Ctx, Value, json, notify, outbox, sqlx};
use karb_module_crm::Crm;

const NOON: &str = "2026-12-20T09:00:00Z";

async fn site() -> Site {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let rules = json!({"optout_line": "لغو ۱۱", "quiet_from_hour": 21, "quiet_to_hour": 8,
                       "recontact_days": 0, "link_base": "https://karbaft.ir"});
    s.run("crm.outreach.settings_set", rules).await.unwrap();
    let text = json!({"kind": "message", "title": "x", "tag": "tag1", "status": "approved",
                      "body": "سلام"});
    s.create("crm_growth_asset", text).await.unwrap();
    s
}

struct Client {
    business: String,
    contact: String,
    draft: Value,
}

/// A client with a drafted message that a person approved: it waits in the
/// outbox for `chat`.
async fn client(s: &Site, phone: &str, chat: &str) -> Client {
    let business = json!({"name": "نمونه", "phone": phone});
    let business = s.create("crm_business", business).await.unwrap();
    let deal = json!({"business": business, "title": "x", "stage": "active"});
    let deal = s.create("crm_opportunity", deal).await.unwrap();
    let contact = json!({"business": business, "name": "ن", "bale_id": chat});
    let contact = s.create("crm_contact", contact).await.unwrap();
    let draft = json!({"opportunity": deal, "asset_tag": "tag1", "channel": "bale",
                       "contact": contact});
    let draft = s.run("crm.outreach.draft", draft).await.unwrap()["id"].clone();
    let owner = s.owner().clone();
    let approve = json!({"id": draft, "version": 1});
    let done = s.run_at(
        &owner,
        "crm.outreach.approve",
        approve,
        NOON.parse().unwrap(),
    );
    assert_eq!(done.await.unwrap()["state"], "queued");
    Client {
        business,
        contact,
        draft,
    }
}

async fn says_no(s: &Site, kind: &str, id: &str) {
    let row = s.get(kind, id).await.unwrap();
    let mut data = row["data"].clone();
    data["do_not_contact"] = json!(true);
    let input = json!({"id": id, "version": row["version"], "data": data});
    s.run(&format!("{kind}.update"), input).await.unwrap();
}

async fn feed(s: &Site) {
    let system = Actor {
        perms: vec!["crm:system".into()],
        ..Actor::system()
    };
    let feed = s.run_at(&system, "crm.notice.feed", json!({}), NOON.parse().unwrap());
    feed.await.unwrap();
}

/// To whom something still waits or could be sent again.
async fn could_go(s: &Site) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT recipient FROM outbox WHERE status = 'pending' OR (status = 'failed' AND body != '')
         ORDER BY recipient",
    )
    .fetch_all(s.pool())
    .await
    .unwrap()
}

async fn sql(s: &Site, text: &str) {
    let text = sqlx::AssertSqlSafe(text.to_owned());
    sqlx::query(text).execute(s.pool()).await.unwrap();
}

#[tokio::test]
async fn a_no_takes_back_drafts_and_notices_that_wait() {
    for kind in ["crm_contact", "crm_business"] {
        let s = site().await;
        let said = client(&s, "09120000001", "700").await;
        // Closed one step on, by the shared number.
        let twin = client(&s, "09120000001", "701").await;
        let other = client(&s, "09120000002", "702").await;
        let to = [&said.business, &other.business];
        let notice = json!({"key": "k", "body": "خبر", "businesses": to, "confirmed": 2});
        s.run("crm.notice.send", notice).await.unwrap();
        feed(&s).await;
        assert_eq!(could_go(&s).await, ["700", "700", "701", "702", "702"]);
        let id = if kind == "crm_contact" {
            &said.contact
        } else {
            &said.business
        };
        says_no(&s, kind, id).await;
        assert_eq!(could_go(&s).await, ["702", "702"], "{kind}");
        // The pages say what became of them.
        let result = s.run("crm.notice.result", json!({"key": "k"}));
        let result = result.await.unwrap();
        let mut states: Vec<_> = result["messages"].as_array().unwrap().iter().collect();
        states.sort_by_key(|m| m["state"].as_str());
        assert_eq!(states[0]["state"], "left", "{kind}");
        assert_eq!(states[0]["why"], "do_not_contact", "{kind}");
        assert_eq!(states[1]["state"], "pending", "{kind}");
        s.run("crm.outreach.reconcile", json!({})).await.unwrap();
        for (client, state) in [(&said, "rejected"), (&twin, "rejected"), (&other, "queued")] {
            let id = client.draft.as_str().unwrap();
            let draft = s.get("crm_outreach_draft", id).await.unwrap();
            assert_eq!(draft["data"]["state"], state, "{kind}");
        }
    }
}

/// A failed one can't be sent again; one in the sender's hands at that moment is
/// left alone, and taken by the next round when it failed after all.
#[tokio::test]
async fn a_failed_one_is_not_sent_again_and_a_late_one_is_taken_later() {
    let s = site().await;
    let said = client(&s, "09120000001", "700").await;
    client(&s, "09120000001", "701").await;
    sql(
        &s,
        "UPDATE outbox SET status = 'failed' WHERE recipient = '700'",
    )
    .await;
    sql(
        &s,
        "UPDATE outbox SET next_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '+20 seconds')
         WHERE recipient = '701'",
    )
    .await;
    says_no(&s, "crm_contact", &said.contact).await;
    assert_eq!(could_go(&s).await, ["701"]);
    sql(
        &s,
        "UPDATE outbox SET status = 'failed' WHERE recipient = '701'",
    )
    .await;
    feed(&s).await;
    assert!(could_go(&s).await.is_empty());
}

/// What never asked about a "no" stays: the owner's own notice, though it is the
/// same chat, and another module's message to the same number.
#[tokio::test]
async fn what_is_not_ours_stays() {
    let s = site().await;
    s.link_owner_chat("700").await;
    let said = client(&s, "09120000001", "700").await;
    let ctx = Ctx::system(Actor::system());
    let mut tx = s.pool().begin().await.unwrap();
    notify::owner(&mut tx, &ctx, "یک درخواست رسید")
        .await
        .unwrap();
    let reminder = outbox::enqueue(&mut tx, &ctx, "sms", "09120000001", "نوبت فردا");
    reminder.await.unwrap();
    tx.commit().await.unwrap();
    assert_eq!(could_go(&s).await, ["09120000001", "700", "700"]);
    says_no(&s, "crm_contact", &said.contact).await;
    feed(&s).await;
    assert_eq!(could_go(&s).await, ["09120000001", "700"]);
}

/// Writing the "no" comes first: a draft nobody can read doesn't stop it, and
/// while a "no" can't be read nothing is taken back on a guess.
#[tokio::test]
async fn an_odd_row_stops_no_no_and_takes_nothing_back() {
    let s = site().await;
    let said = client(&s, "09120000001", "700").await;
    let other = client(&s, "09120000002", "701").await;
    let odd = other.draft.as_str().unwrap();
    let odd = format!("UPDATE crm_crm_outreach_draft SET data = '{{bad' WHERE id = '{odd}'");
    // Where an index reads the data such a row can't stand at all.
    let _ = sqlx::query(sqlx::AssertSqlSafe(odd))
        .execute(s.pool())
        .await;
    says_no(&s, "crm_contact", &said.contact).await;
    assert_eq!(could_go(&s).await, ["701"]);
    let third = client(&s, "09120000003", "702").await;
    let row = s
        .create("crm_business", json!({"name": "x"}))
        .await
        .unwrap();
    let bad = format!("UPDATE crm_crm_business SET data = 'null' WHERE id = '{row}'");
    sql(&s, &bad).await;
    says_no(&s, "crm_contact", &third.contact).await;
    assert_eq!(could_go(&s).await, ["701", "702"]);
    // Once it can be read, the next round takes what is closed.
    let gone = json!({"id": row, "version": 1});
    s.run("crm_business.delete", gone).await.unwrap();
    feed(&s).await;
    assert_eq!(could_go(&s).await, ["701"]);
}

/// Half a letter in another client's deal, whose draft waits: the "no" of
/// everybody else is written and does its work.
#[tokio::test]
async fn half_a_letter_in_a_deal_costs_nobody_their_no() {
    let s = site().await;
    let said = client(&s, "09120000001", "700").await;
    let odd = client(&s, "09120000002", "701").await;
    let half = format!(
        "UPDATE crm_crm_opportunity SET data = '{{\"title\":\"x\",\"business\":\"\\ud800\"}}'
         WHERE json_extract(data, '$.business') = '{}'",
        odd.business
    );
    sql(&s, &half).await;
    says_no(&s, "crm_contact", &said.contact).await;
    let kept = s.get("crm_business", &said.business).await.unwrap();
    assert_eq!(kept["data"]["do_not_contact"], true);
    assert_eq!(could_go(&s).await, ["701"]);
    feed(&s).await;
}

/// When the question what is on its way can't be asked at all, the "no" is
/// written all the same.
#[tokio::test]
async fn a_no_is_kept_though_the_question_fails() {
    let s = site().await;
    let said = client(&s, "09120000001", "700").await;
    // Stands for any fault in what is only read.
    sql(
        &s,
        "ALTER TABLE crm_notice_to RENAME COLUMN outbox_id TO away",
    )
    .await;
    says_no(&s, "crm_contact", &said.contact).await;
    let kept = s.get("crm_business", &said.business).await.unwrap();
    assert_eq!(kept["data"]["do_not_contact"], true);
    assert_eq!(could_go(&s).await, ["700"]);
    sql(
        &s,
        "ALTER TABLE crm_notice_to RENAME COLUMN away TO outbox_id",
    )
    .await;
    feed(&s).await;
    assert!(could_go(&s).await.is_empty(), "the next round takes it");
}

/// An SMS another module sends through this one (a booking approved and told, a
/// card for an offer, the answer to a request) keeps no id anywhere. It asked
/// about the "no" when it was queued and ends with the opt-out line, so it is
/// known by that; a reminder without the line stays.
#[tokio::test]
async fn an_sms_that_carries_the_opt_out_line_is_taken_back() {
    let s = site().await;
    let said = client(&s, "09120000001", "700").await;
    let ctx = Ctx::system(Actor::system());
    let mut tx = s.pool().begin().await.unwrap();
    // As `direct::send_sms` queues them, at whatever hour this test runs.
    for (to, text) in [
        ("09120000001", "نوبت شما تأیید شد.\nلغو ۱۱"),
        ("09120000001", "یادآوریِ نوبتِ فردا"),
        ("09120000001", "در متن: لغو ۱۱ و بعد چیزِ دیگر"),
        ("09120000009", "نوبت شما تأیید شد.\nلغو ۱۱"),
    ] {
        outbox::enqueue(&mut tx, &ctx, "sms", to, text)
            .await
            .unwrap();
    }
    tx.commit().await.unwrap();
    says_no(&s, "crm_contact", &said.contact).await;
    let left: Vec<(String, String)> =
        sqlx::query_as("SELECT recipient, body FROM outbox ORDER BY recipient, body")
            .fetch_all(s.pool())
            .await
            .unwrap();
    assert_eq!(left.len(), 3, "{left:?}");
    assert!(
        !left
            .iter()
            .any(|(to, b)| to == "09120000001" && b.ends_with("لغو ۱۱"))
    );
}

/// The text above is what `direct::send_sms` queues.
#[tokio::test]
async fn every_sms_sent_through_the_crm_ends_with_the_line() {
    let s = site().await;
    let mut conn = s.pool().acquire().await.unwrap();
    let noon = NOON.parse().unwrap();
    for body in ["سلام", "سلام\nلغو ۱۱", "سلام\nلغو ۱۱ \n"] {
        let text = karb_module_crm::direct::check_sms(&mut conn, noon, "09120000009", body);
        let text = text.await.unwrap().unwrap();
        assert_eq!(
            text.trim_end().rsplit('\n').next().unwrap().trim(),
            "لغو ۱۱"
        );
    }
}
