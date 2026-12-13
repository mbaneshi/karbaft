//! Purchase requests end to end on the SDK test kit: what a visitor may
//! send, and what the owner is told.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json};
use karb_module_shop::Shop;

async fn site() -> Site {
    Site::new(vec![Box::new(Shop)]).await
}

async fn intake(s: &Site, data: Value) -> Result<String, CommandError> {
    let out = s
        .run_as(&s.visitor(), "shop_request.intake", json!({ "data": data }))
        .await?;
    Ok(out["id"].as_str().unwrap().to_owned())
}

fn codes(e: CommandError) -> Vec<(String, String)> {
    match e {
        CommandError::Invalid(f) => f.codes.into_iter().collect(),
        other => panic!("{other:?}"),
    }
}

// Review Focus 5.
#[tokio::test]
async fn a_visitor_request_keeps_only_the_intake_fields() {
    let s = site().await;
    let id = intake(
        &s,
        json!({"name": "مریم", "phone": "09121234567", "message": "موجود است؟",
            "page": "contact", "status": "done", "admin_note": "x"}),
    )
    .await
    .unwrap();
    let row = s.get("shop_request", &id).await.unwrap();
    assert_eq!(row["data"]["status"], "new");
    // it is the visitor's path that drops it: the owner may set a status
    let id = s
        .create(
            "shop_request",
            json!({"name": "مریم", "phone": "09121234567", "status": "done"}),
        )
        .await
        .unwrap();
    let row = s.get("shop_request", &id).await.unwrap();
    assert_eq!(row["data"]["status"], "done");
}

#[tokio::test]
async fn a_bad_phone_is_refused() {
    let s = site().await;
    let e = intake(&s, json!({"name": "مریم", "phone": "123", "message": ""}))
        .await
        .unwrap_err();
    assert_eq!(codes(e), [("/data/phone".to_owned(), "phone".to_owned())]);
}

#[tokio::test]
async fn the_owner_is_told_without_personal_details() {
    let s = site().await;
    let cat = s
        .create(
            "shop_category",
            json!({"name": "گوشی", "slug": "phones", "position": 1,
                "attributes": [], "published": true}),
        )
        .await
        .unwrap();
    let product = s
        .create(
            "shop_product",
            json!({"name": "گلکسی S24", "slug": "galaxy-s24", "code": "S24",
                "category": cat, "price_rial": 1, "in_stock": true, "photos": [], "description": "",
                "attributes": [], "published": true}),
        )
        .await
        .unwrap();
    intake(
        &s,
        json!({"name": "مریم", "phone": "09121234567", "message": "راز", "product": product}),
    )
    .await
    .unwrap();
    assert!(
        s.outbox().await.is_empty(),
        "no chat linked: nothing queued"
    );
    s.link_owner_chat("chat-1").await;
    intake(
        &s,
        json!({"name": "مریم", "phone": "09121234567", "message": "راز", "product": product}),
    )
    .await
    .unwrap();
    let out = s.outbox().await;
    assert_eq!(out.len(), 1);
    let text = &out[0].2;
    assert!(
        text.contains("مریم") && text.contains("گلکسی S24"),
        "{text}"
    );
    assert!(!text.contains("0912") && !text.contains("راز"), "{text}");
}

#[tokio::test]
async fn a_visitor_can_only_send_a_request() {
    let s = site().await;
    let form = json!({"name": "مریم", "phone": "09121234567", "message": ""});
    let id = intake(&s, form.clone()).await.unwrap();
    for (command, input) in [
        ("shop_request.create", json!({"data": form})),
        (
            "shop_request.update",
            json!({"id": id, "data": form, "version": 1}),
        ),
        ("shop_request.delete", json!({"id": id, "version": 1})),
        ("shop_request.erase", json!({"id": id})),
        ("shop.catalogue", json!({})),
    ] {
        let out = s.run_as(&s.visitor(), command, input).await;
        assert!(
            matches!(out, Err(CommandError::Forbidden { .. })),
            "{command}: {out:?}"
        );
    }
    // nothing above touched the request
    assert_eq!(s.get("shop_request", &id).await.unwrap()["version"], 1);
}

/// Name, phone and message are personal: the log holds that a request was
/// made and its audited fields, never those values (K6).
#[tokio::test]
async fn no_personal_value_of_a_request_reaches_the_event_log() {
    let s = site().await;
    let id = intake(
        &s,
        json!({"name": "مریم", "phone": "09121234567", "message": "راز", "page": "contact"}),
    )
    .await
    .unwrap();
    let events = s.events(&id).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, "shop_request.created");
    let after = events[0].1.clone().unwrap_or_default();
    for personal in ["مریم", "0912", "راز"] {
        assert!(
            !after.contains(personal),
            "{personal} is in the log: {after}"
        );
    }
    let logged: Value = serde_json::from_str(&after).unwrap();
    assert_eq!(
        logged,
        json!({"status": "new", "product": null, "page": "contact"})
    );
}
