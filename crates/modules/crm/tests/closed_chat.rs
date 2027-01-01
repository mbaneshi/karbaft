//! A person's "no" closes their Bale chat everywhere, as it closes their
//! number: for every way out, also under another business that shares no number
//! with the first. Another chat is not closed by guessing.
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, Ctx, Value, json, sqlx};
use karb_module_crm::{Crm, direct};

const NOON: &str = "2026-12-20T09:00:00Z";

async fn site() -> Site {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let rules = json!({"optout_line": "لغو ۱۱", "quiet_from_hour": 21, "quiet_to_hour": 8,
                       "recontact_days": 0, "cold_sms_enabled": true, "link_base": "https://karbaft.ir"});
    s.run("crm.outreach.settings_set", rules).await.unwrap();
    let text = json!({"kind": "message", "title": "x", "tag": "tag1", "status": "approved",
                      "body": "سلام"});
    s.create("crm_growth_asset", text).await.unwrap();
    s
}

/// A client with one contact and a message that waits for approval.
struct Client {
    business: String,
    contact: String,
    deal: String,
    draft: Value,
}

async fn client(s: &Site, phone: Value, chat: Value) -> Client {
    let business = json!({"name": "نمونه", "phone": phone});
    let business = s.create("crm_business", business).await.unwrap();
    let deal = json!({"business": business, "title": "x", "stage": "active"});
    let deal = s.create("crm_opportunity", deal).await.unwrap();
    let contact = json!({"business": business, "name": "ن", "bale_id": chat});
    let contact = s.create("crm_contact", contact).await.unwrap();
    // Drafted before anybody says no.
    let draft = json!({"opportunity": deal, "asset_tag": "tag1", "channel": "bale",
                       "contact": contact});
    let draft = s.run("crm.outreach.draft", draft).await.unwrap();
    Client {
        business,
        contact,
        deal,
        draft: draft["id"].clone(),
    }
}

async fn says_no(s: &Site, who: &Client) {
    let row = s.get("crm_contact", &who.contact).await.unwrap();
    let mut data = row["data"].clone();
    data["do_not_contact"] = json!(true);
    let input = json!({"id": who.contact, "version": row["version"], "data": data});
    s.run("crm_contact.update", input).await.unwrap();
}

fn system() -> Ctx {
    Ctx::system(Actor::system())
}

/// What every sender that writes to a chat says of `chat` under this client:
/// `None` when it would go. Nothing stays written.
async fn senders(s: &Site, who: &Client, chat: &str) -> [Option<String>; 3] {
    let mut tx = s.pool().begin().await.unwrap();
    let bale = direct::send_bale(&mut tx, &system(), "t", &who.contact, chat, "x").await;
    let answer =
        direct::send_answer(&mut tx, &system(), "t", "bale", &who.contact, chat, "x").await;
    tx.rollback().await.unwrap();
    let owner = s.owner().clone();
    let now = NOON.parse().unwrap();
    let check = s.run_at(&owner, "crm.outreach.check", json!({"id": who.draft}), now);
    let check = check.await.unwrap();
    [
        // Asked last, after every "no", and by the hour of the machine.
        bale.unwrap()
            .err()
            .filter(|c| *c != "quiet_hours")
            .map(str::to_owned),
        answer.unwrap().err().map(str::to_owned),
        check["code"].as_str().map(str::to_owned),
    ]
}

fn no() -> [Option<String>; 3] {
    [(); 3].map(|()| Some("do_not_contact".to_owned()))
}

async fn closed(s: &Site) -> Vec<String> {
    let out = s.run("crm.contact.closed", json!({})).await.unwrap();
    serde_json::from_value(out["businesses"].clone()).unwrap()
}

#[tokio::test]
async fn a_no_closes_the_chat_under_another_business_too() {
    // The same chat, as people and programs may have stored it.
    for stored in [
        json!("700"),
        json!(" ۷۰۰ "),
        json!("\u{200f}٧٠٠"),
        json!("7 00"),
        // The sender reads a number, so these reach the same chat.
        json!("+700"),
        json!("0700"),
        json!("700.0"),
    ] {
        let s = site().await;
        let said = client(&s, json!("09120000001"), json!("700")).await;
        let twin = client(&s, json!("09120000002"), stored.clone()).await;
        // The same person with a second chat: no record says so, nobody guesses.
        let second = client(&s, json!("09120000003"), json!("701")).await;
        for (who, chat) in [(&said, "700"), (&twin, "700"), (&second, "701")] {
            assert_eq!(senders(&s, who, chat).await, [None, None, None], "{stored}");
        }
        says_no(&s, &said).await;
        assert_eq!(senders(&s, &said, "700").await, no(), "{stored}");
        assert_eq!(senders(&s, &twin, "700").await, no(), "{stored}");
        assert_eq!(senders(&s, &second, "701").await, [None, None, None]);
        let closed = closed(&s).await;
        assert!(closed.contains(&twin.business), "{stored}: as by a number");
        assert!(!closed.contains(&second.business), "{stored}");
    }
}

/// One step, as with numbers: the chats of a business that is closed by a
/// number or a chat it shares are closed, but not who shares those. There each
/// sender is stopped by the chat alone.
#[tokio::test]
async fn a_closed_chat_stops_each_sender_where_the_business_is_open() {
    let s = site().await;
    let said = client(&s, json!("09120000001"), Value::Null).await;
    let twin = client(&s, json!("09120000001"), json!("700")).await;
    let far = client(&s, json!("09120000003"), json!("700")).await;
    says_no(&s, &said).await;
    let ids = closed(&s).await;
    assert!(ids.contains(&twin.business) && !ids.contains(&far.business));
    assert_eq!(senders(&s, &far, "700").await, no());
    // A conversation's own address counts, not what the contact's record says.
    let mut tx = s.pool().begin().await.unwrap();
    let other = direct::send_bale(&mut tx, &system(), "t", &far.contact, "701", "x").await;
    assert_ne!(other.unwrap(), Err("do_not_contact"));
    let ctx = system();
    let sms = direct::send_answer(&mut tx, &ctx, "t", "sms", &far.contact, "09120000003", "x");
    assert!(sms.await.unwrap().is_ok(), "a chat closes no number");
}

/// A drafted SMS asks about the very number it goes to, as the chat is asked:
/// a number on a business one step from the "no" is closed for whoever has it.
#[tokio::test]
async fn a_drafted_sms_goes_to_no_closed_number() {
    let s = site().await;
    let said = client(&s, json!("09120000001"), Value::Null).await;
    let twin = client(&s, json!("09120000001; 09120000007"), Value::Null).await;
    let far = client(&s, json!("09120000003"), json!("701")).await;
    let sms = |phone: &str| {
        let data = json!({"business": far.business, "name": "ن", "phone": phone});
        let (s, deal) = (&s, &far.deal);
        async move {
            let contact = s.create("crm_contact", data).await.unwrap();
            let draft = json!({"opportunity": deal, "asset_tag": "tag1", "channel": "sms",
                               "contact": contact});
            let draft = s.run("crm.outreach.draft", draft).await.unwrap();
            draft["id"].clone()
        }
    };
    let open = sms("09120000008").await;
    let code = async |draft: &Value| {
        let owner = s.owner().clone();
        let check = json!({"id": draft});
        let check = s.run_at(&owner, "crm.outreach.check", check, NOON.parse().unwrap());
        check.await.unwrap()["code"].clone()
    };
    assert_eq!(code(&open).await, Value::Null);
    says_no(&s, &said).await;
    assert!(closed(&s).await.contains(&twin.business));
    assert_eq!(code(&open).await, Value::Null);
    let shut = sms("۰۹۱۲۰۰۰۰۰۰۷").await;
    assert_eq!(code(&shut).await, "do_not_contact");
    assert!(
        !closed(&s).await.contains(&far.business),
        "one step, no further"
    );
    assert_eq!(code(&open).await, Value::Null, "its other number is open");
}

/// A notice to clients: none to a closed chat, and the list the owner chooses
/// from says who can be reached and how.
#[tokio::test]
async fn a_notice_goes_to_no_closed_chat() {
    let s = site().await;
    let said = client(&s, json!("09120000001"), Value::Null).await;
    let twin = client(&s, json!("09120000001"), json!("700")).await;
    let same_chat = client(&s, json!("09120000002"), json!("800")).await;
    let far = client(&s, json!("09120000003"), json!("700")).await;
    let open = client(&s, json!("09120000004"), json!("801")).await;
    let person = client(&s, json!("09120000005"), json!("800")).await;
    let all = [&said, &twin, &same_chat, &far, &open, &person];
    let ids: Vec<&String> = all.iter().map(|c| &c.business).collect();
    let input = json!({"key": "k", "body": "خبر", "businesses": ids, "confirmed": ids.len()});
    let out = s.run("crm.notice.send", input).await.unwrap();
    assert_eq!(out["accepted"], ids.len());
    // Said after the owner confirmed: it still counts.
    says_no(&s, &said).await;
    says_no(&s, &person).await;
    let system = Actor {
        perms: vec!["crm:system".into()],
        ..Actor::system()
    };
    let feed = s.run_at(&system, "crm.notice.feed", json!({}), NOON.parse().unwrap());
    feed.await.unwrap();
    let mut sent: Vec<(String, String)> = s
        .outbox()
        .await
        .into_iter()
        .map(|(channel, to, _)| (channel, to))
        .collect();
    sent.sort();
    // Whose way changed since the confirmation is left out, not redirected.
    assert_eq!(sent, [("bale".to_owned(), "801".to_owned())]);
    let list = s.run("crm.notice.clients", json!({"kind": "service"}));
    let list = list.await.unwrap();
    let way = |c: &Client| {
        let rows = list["clients"].as_array().unwrap();
        let row = rows
            .iter()
            .find(|r| r["business"] == json!(c.business))
            .unwrap();
        (row["channel"].clone(), row["why"].clone())
    };
    let no = (Value::Null, json!("do_not_contact"));
    for closed in [&said, &twin, &same_chat, &person] {
        assert_eq!(way(closed), no);
    }
    assert_eq!(
        way(&far),
        (json!("sms"), Value::Null),
        "another way is open"
    );
    assert_eq!(way(&open), (json!("bale"), Value::Null));
}

async fn put(s: &Site, contact: &str, sql: &str) {
    let sql = format!("UPDATE crm_crm_contact SET data = {sql} WHERE id = ?");
    let done = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(contact);
    done.execute(s.pool()).await.unwrap();
}

/// A chat id another program stored as a number is the same chat, whichever of
/// the two it is; and a "no" on a contact without a business closes its own.
#[tokio::test]
async fn a_number_and_a_text_are_one_chat() {
    let number = "json_set(data, '$.bale_id', 700)";
    let alone = "json_remove(json_set(data, '$.do_not_contact', json('true')), '$.business')";
    for (said_as, twin_as) in [("data", number), (number, "data"), (number, number)] {
        let s = site().await;
        let said = client(&s, json!("09120000001"), json!("700")).await;
        let twin = client(&s, json!("09120000002"), json!("700")).await;
        put(&s, &said.contact, said_as).await;
        put(&s, &twin.contact, twin_as).await;
        put(&s, &said.contact, alone).await;
        let mut tx = s.pool().begin().await.unwrap();
        let sent = direct::send_bale(&mut tx, &system(), "t", &twin.contact, "700", "x").await;
        assert_eq!(sent.unwrap(), Err("do_not_contact"), "{said_as} {twin_as}");
        drop(tx);
        assert_eq!(closed(&s).await, [twin.business]);
    }
}

/// Only a positive number is one person's chat. A group's (its id has a minus)
/// or a name closes for everybody's messages, and closes nobody else's business.
/// The same digits without the minus are another chat.
#[tokio::test]
async fn a_chat_that_is_not_one_persons_closes_alone() {
    for (chat, same) in [("-700", "-0700"), ("@gorooh", " @gorooh "), ("0", "0")] {
        let s = site().await;
        let said = client(&s, json!("09120000001"), json!(chat)).await;
        let other = client(&s, json!("09120000002"), json!(same)).await;
        let person = client(&s, json!("09120000003"), json!("700")).await;
        says_no(&s, &said).await;
        assert_eq!(senders(&s, &other, chat).await, no(), "{chat}");
        assert_eq!(senders(&s, &person, "700").await, [None, None, None]);
        assert_eq!(closed(&s).await, [said.business], "{chat}");
        // The other business hears by every other way.
        assert_eq!(senders(&s, &other, "701").await[..2], [None, None]);
        let mut conn = s.pool().acquire().await.unwrap();
        let now = NOON.parse().unwrap();
        let sms = direct::check_sms(&mut conn, now, "09120000002", "x").await;
        assert!(sms.unwrap().is_ok());
    }
}

/// Taken back by a person, on the contact and on the business that keeps it,
/// the chat is open again everywhere.
#[tokio::test]
async fn a_no_taken_back_opens_the_chat_again() {
    let s = site().await;
    let said = client(&s, json!("09120000001"), json!("700")).await;
    let twin = client(&s, json!("09120000002"), json!("700")).await;
    says_no(&s, &said).await;
    for (kind, id) in [
        ("crm_contact", &said.contact),
        ("crm_business", &said.business),
    ] {
        assert_eq!(senders(&s, &twin, "700").await, no(), "before the {kind}");
        let row = s.get(kind, id).await.unwrap();
        let mut data = row["data"].clone();
        data["do_not_contact"] = json!(false);
        let input = json!({"id": id, "version": row["version"], "data": data});
        s.run(&format!("{kind}.update"), input).await.unwrap();
    }
    for who in [&said, &twin] {
        assert_eq!(senders(&s, who, "700").await, [None, None, None]);
    }
}

/// The contact who said "no" is deleted: their chat opens as their number does,
/// because no list of closed ones is kept; the business keeps the "no" it was
/// given (the founder, 31 December 2026).
#[tokio::test]
async fn a_deleted_contact_opens_chat_and_number_and_the_business_stays_closed() {
    let s = site().await;
    let said = client(&s, json!("09120000001"), json!("700")).await;
    let other = client(&s, json!("09120000002"), json!("700")).await;
    let row = s.get("crm_contact", &said.contact).await.unwrap();
    let mut data = row["data"].clone();
    data["phone"] = json!("09120000008");
    data["do_not_contact"] = json!(true);
    let input = json!({"id": said.contact, "version": row["version"], "data": data});
    s.run("crm_contact.update", input).await.unwrap();
    let sms = async |phone: &str| {
        let mut conn = s.pool().acquire().await.unwrap();
        let sms = direct::check_sms(&mut conn, NOON.parse().unwrap(), phone, "x").await;
        sms.unwrap().is_ok()
    };
    assert!(!sms("09120000008").await);
    assert_eq!(senders(&s, &other, "700").await, no());
    let row = s.get("crm_contact", &said.contact).await.unwrap();
    // A draft that names the contact guards it.
    let draft = json!({"id": said.draft, "version": 1});
    s.run("crm_outreach_draft.delete", draft).await.unwrap();
    let gone = json!({"id": said.contact, "version": row["version"]});
    s.run("crm_contact.delete", gone).await.unwrap();
    assert!(sms("09120000008").await);
    assert_eq!(senders(&s, &other, "700").await, [None, None, None]);
    assert_eq!(closed(&s).await, [said.business]);
    assert!(!sms("09120000001").await, "the business's own number");
}

/// The owner's own chat for notices never closes by a contact's "no", though
/// the same chat stands on a contact.
#[tokio::test]
async fn the_owners_own_chat_is_never_closed() {
    let s = site().await;
    s.link_owner_chat("700").await;
    let owner = client(&s, json!("09120000001"), json!("700")).await;
    says_no(&s, &owner).await;
    assert_eq!(senders(&s, &owner, "700").await, no());
    let mut tx = s.pool().begin().await.unwrap();
    let told = karb_core::sdk::notify::owner(&mut tx, &system(), "یک درخواست رسید").await;
    assert!(told.unwrap());
    tx.commit().await.unwrap();
    assert_eq!(s.outbox().await[0].1, "700");
}

/// The index of an earlier version goes: its condition was another.
#[tokio::test]
async fn the_index_is_the_one_of_this_condition() {
    let s = site().await;
    let names: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'index' AND name LIKE '%suspect%' ORDER BY 1",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    assert_eq!(
        names,
        ["crm_crm_business_suspect_3", "crm_crm_contact_suspect_3"]
    );
}
