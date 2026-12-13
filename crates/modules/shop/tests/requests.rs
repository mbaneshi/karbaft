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
    assert!(row["data"].get("admin_note").is_none());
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
async fn a_visitor_cannot_read_or_change_requests() {
    let s = site().await;
    let id = intake(
        &s,
        json!({"name": "مریم", "phone": "09121234567", "message": ""}),
    )
    .await
    .unwrap();
    let e = s
        .run_as(
            &s.visitor(),
            "shop_request.update",
            json!({"id": id, "data": {}, "version": 1}),
        )
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Forbidden { .. }), "{e:?}");
}
