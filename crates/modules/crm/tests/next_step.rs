//! A deal's next step is chosen by three commands and by nothing else.
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Value, json, sqlx};
use karb_module_crm::Crm;

const LATER: &str = "2099-01-01T05:30:00Z";

async fn deal(s: &Site, title: &str) -> String {
    let business = json!({"name": title});
    let business = s.create("crm_business", business).await.unwrap();
    let deal = json!({"business": business, "title": title});
    s.create("crm_opportunity", deal).await.unwrap()
}

/// The step of the deal and its reason, on the record and in the copy that the
/// version before asks.
async fn step(s: &Site, deal: &str) -> [(String, String); 2] {
    let data = s.get("crm_opportunity", deal).await.unwrap()["data"].clone();
    let text = |field: &str| data[field].as_str().unwrap().to_owned();
    let copy: Option<(String, String)> =
        sqlx::query_as("SELECT step, reason FROM crm_next_step WHERE opportunity_id = ?")
            .bind(deal)
            .fetch_optional(s.pool())
            .await
            .unwrap();
    let none = || ("none".to_owned(), String::new());
    let record = (text("next_step"), text("next_step_reason"));
    [record, copy.unwrap_or_else(none)]
}

fn both(step: &str, reason: &str) -> [(String, String); 2] {
    [(); 2].map(|()| (step.to_owned(), reason.to_owned()))
}

/// The generic update of a deal, with `fields` changed.
async fn update(s: &Site, deal: &str, fields: Value) -> Result<(), String> {
    let row = s.get("crm_opportunity", deal).await.unwrap();
    let mut data = row["data"].clone();
    for (field, value) in fields.as_object().unwrap() {
        data[field] = value.clone();
    }
    let input = json!({"id": deal, "version": row["version"], "data": data});
    let done = s.run("crm_opportunity.update", input).await;
    done.map(|_| ()).map_err(|e| format!("{e:?}"))
}

#[tokio::test]
async fn each_of_the_three_commands_chooses_and_the_copy_is_still_written() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let by_hand = deal(&s, "یک").await;
    let input = json!({"opportunity": by_hand, "step": "not_suitable", "reason": "تعطیل"});
    s.run("crm.next_step.set", input).await.unwrap();
    assert_eq!(step(&s, &by_hand).await, both("not_suitable", "تعطیل"));

    let first = deal(&s, "دو").await;
    let input = json!({"opportunity": first, "step": "look_at_site", "reason": "سایت"});
    s.run("crm.next_step.set", input).await.unwrap();
    let input = json!({"opportunity": first, "way": "phone", "text": "سلام", "follow_up": LATER});
    let out = s.run("crm.first_contact.sent", input).await.unwrap();
    assert!(out["refused"].is_null(), "{out}");
    assert_eq!(step(&s, &first).await, both("follow_up", ""));

    let offered = deal(&s, "سه").await;
    let input = json!({"opportunity": offered, "what_we_do": "a", "included": "b",
                       "price_rial": 1000, "valid_days": 14});
    let id = s.run("crm.offer.save", input).await.unwrap()["id"].clone();
    let input = json!({"id": id});
    s.run("crm.offer.ready", input).await.unwrap();
    let input = json!({"id": id, "way": "bale", "follow_up": LATER});
    let out = s.run("crm.offer.sent", input).await.unwrap();
    assert!(out["refused"].is_null(), "{out}");
    assert_eq!(step(&s, &offered).await, both("follow_up", ""));
}

#[tokio::test]
async fn the_generic_way_changes_neither_the_step_nor_its_reason() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let (none, chosen) = (deal(&s, "یک").await, deal(&s, "دو").await);
    let input = json!({"opportunity": chosen, "step": "not_suitable", "reason": "تعطیل"});
    s.run("crm.next_step.set", input).await.unwrap();
    for (deal, was, tries) in [
        (
            &none,
            both("none", ""),
            [
                json!({"next_step": "follow_up"}),
                json!({"next_step_reason": "دستی"}),
            ],
        ),
        (
            &chosen,
            both("not_suitable", "تعطیل"),
            [
                json!({"next_step": "none"}),
                json!({"next_step_reason": "دیگر"}),
            ],
        ),
    ] {
        for fields in tries {
            let no = update(&s, deal, fields.clone()).await.unwrap_err();
            assert!(no.contains("chosen only through"), "{fields}: {no}");
            assert_eq!(step(&s, deal).await, was);
        }
        // Whatever else is edited, the step stays and does not stand in the way.
        update(&s, deal, json!({"title": "نو", "stage": "meeting"}))
            .await
            .unwrap();
        assert_eq!(step(&s, deal).await, was);
    }
}

#[tokio::test]
async fn a_deal_is_not_made_with_a_step_already_chosen() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let business = json!({"name": "یک"});
    let business = s.create("crm_business", business).await.unwrap();
    for fields in [
        json!({"next_step": "follow_up"}),
        json!({"next_step_reason": "دستی"}),
    ] {
        let mut deal = json!({"business": business, "title": "x"});
        for (field, value) in fields.as_object().unwrap() {
            deal[field] = value.clone();
        }
        let no = format!("{:?}", s.create("crm_opportunity", deal).await.unwrap_err());
        assert!(no.contains("chosen only through"), "{fields}: {no}");
    }
    assert!(s.list("crm_opportunity").await.is_empty());
}
