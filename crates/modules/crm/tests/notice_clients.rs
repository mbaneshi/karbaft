//! Whom a notice can go to (`crm.notice.clients`), and by which channel.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Value, json, sqlx};
use karb_module_crm::Crm;

async fn business(s: &Site, name: &str, stage: &str) -> String {
    let data = json!({"name": name, "phone": "07132300001"});
    let id = s.create("crm_business", data).await.unwrap();
    let mut deal = json!({"business": id, "title": "x", "stage": stage});
    if stage == "lost" {
        deal["lost_reason"] = json!("x");
    }
    s.create("crm_opportunity", deal).await.unwrap();
    id
}

async fn contact(s: &Site, business: &str, fields: Value) {
    let mut data = json!({"business": business, "name": "x"});
    for (k, v) in fields.as_object().unwrap() {
        data[k] = v.clone();
    }
    s.create("crm_contact", data).await.unwrap();
}

/// `name: channel or reason`, in the order the list gives them.
async fn clients(s: &Site, kind: &str) -> Vec<String> {
    let out = s
        .run("crm.notice.clients", json!({ "kind": kind }))
        .await
        .unwrap();
    let line = |c: &Value| {
        let way = c["channel"].as_str().or_else(|| c["why"].as_str());
        format!("{}: {}", c["name"].as_str().unwrap(), way.unwrap())
    };
    out["clients"]
        .as_array()
        .unwrap()
        .iter()
        .map(line)
        .collect()
}

#[tokio::test]
async fn a_customer_is_a_business_with_a_paid_deal_and_is_named_once() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    business(&s, "talks", "proposal").await;
    business(&s, "lost", "lost").await;
    for (n, stage) in [
        (5, "payment_received"),
        (4, "payment_received"),
        (3, "onboarding"),
        (2, "delivered"),
    ] {
        business(&s, &format!("c{n}"), stage).await;
    }
    let one = business(&s, "c1", "active").await;
    let again = json!({"business": one, "title": "y", "stage": "active"});
    s.create("crm_opportunity", again).await.unwrap();
    // The second contact wrote to the bot; the first has only a mobile.
    contact(&s, &one, json!({"phone": "09120000001"})).await;
    contact(&s, &one, json!({"bale_id": "77", "offers_ok": true})).await;
    let all = [
        "c1: bale",
        "c2: no_way",
        "c3: no_way",
        "c4: no_way",
        "c5: no_way",
    ];
    assert_eq!(clients(&s, "service").await, all);
    let two = clients(&s, "offer").await;
    assert_eq!(two[..2], ["c1: bale", "c2: no_consent"]);
}

#[tokio::test]
async fn a_no_closes_the_business_and_a_broken_row_is_an_error() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let a = business(&s, "a", "active").await;
    let b = business(&s, "b", "active").await;
    // One landline on both: the no of one closes the other.
    contact(&s, &a, json!({"phone": "09120000001"})).await;
    contact(&s, &b, json!({"phone": "09120000002"})).await;
    assert_eq!(clients(&s, "service").await, ["a: sms", "b: sms"]);
    contact(&s, &b, json!({"do_not_contact": true})).await;
    let closed = ["a: do_not_contact", "b: do_not_contact"];
    assert_eq!(clients(&s, "service").await, closed);
    sqlx::query("UPDATE crm_crm_business SET data = 'not json' WHERE id = ?")
        .bind(&a)
        .execute(s.pool())
        .await
        .unwrap();
    let input = json!({"kind": "service"});
    assert!(s.run("crm.notice.clients", input).await.is_err());
}

/// What the dashboard stands on after an answer that never came
/// (`routes/crm/notice/+page.svelte`): a key it knows adds nobody and says so for
/// no one, another text is an error on `key`, and the stored list names each
/// client by its id, for two of them may have one name.
#[tokio::test]
async fn a_known_key_adds_nobody_and_the_list_says_who_is_in_it() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let mut ids = vec![];
    for name in ["twin", "twin", "other"] {
        let id = business(&s, name, "active").await;
        contact(&s, &id, json!({"bale_id": format!("7{}", ids.len())})).await;
        ids.push(id);
    }
    let send = async |body: &str, to: &[String]| {
        let input = json!({"key": "k1", "kind": "service", "body": body, "businesses": to,
                           "confirmed": to.len()});
        s.run("crm.notice.send", input).await
    };
    assert_eq!(send("hello", &ids[..1]).await.unwrap()["accepted"], 1);
    assert_eq!(send("hello", &ids).await.unwrap()["accepted"], 1);
    match send("another", &ids[..1]).await.unwrap_err() {
        karb_core::sdk::CommandError::Invalid(e) => {
            assert_eq!(e.codes.keys().collect::<Vec<_>>(), ["key"]);
        }
        e => panic!("{e:?}"),
    }
    let out = s.run("crm.notice.result", json!({"key": "k1"})).await;
    let out = out.unwrap();
    let rows = out["messages"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["business"], ids[0].as_str());
    assert_eq!(rows[0]["name"], "twin");
}
