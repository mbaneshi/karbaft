//! The catalogue end to end on the SDK test kit: categories with their
//! attribute sets, products, and the read commands.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json};
use karb_module_shop::Shop;

async fn site() -> Site {
    Site::new(vec![Box::new(Shop)]).await
}

pub fn phone_set() -> Value {
    json!([
        {"key": "brand", "label": "برند", "kind": "choice", "unit": null,
         "choices": ["سامسونگ", "اپل", "شیائومی"], "required": true, "on_site": true, "varies": false},
        {"key": "storage", "label": "حافظه", "kind": "number", "unit": "گیگابایت",
         "choices": [], "required": true, "on_site": true, "varies": true},
        {"key": "colour", "label": "رنگ", "kind": "text", "unit": null,
         "choices": [], "required": false, "on_site": true, "varies": true},
        {"key": "dual_sim", "label": "دو سیم‌کارت", "kind": "boolean", "unit": null,
         "choices": [], "required": false, "on_site": true, "varies": false},
        {"key": "imei_tracked", "label": "ثبت IMEI", "kind": "boolean", "unit": null,
         "choices": [], "required": false, "on_site": false, "varies": false}
    ])
}

async fn phones(s: &Site) -> String {
    s.create(
        "shop_category",
        json!({"name": "گوشی موبایل", "slug": "phones", "position": 1,
            "attributes": phone_set(), "published": true}),
    )
    .await
    .unwrap()
}

fn codes(e: CommandError) -> Vec<(String, String)> {
    match e {
        CommandError::Invalid(f) => f.codes.into_iter().collect(),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_category_keeps_its_attribute_set() {
    let s = site().await;
    let id = phones(&s).await;
    let row = s.get("shop_category", &id).await.unwrap();
    assert_eq!(row["data"]["attributes"].as_array().unwrap().len(), 5);
    assert_eq!(row["data"]["attributes"][1]["unit"], "گیگابایت");
}

#[tokio::test]
async fn a_second_category_with_the_same_slug_is_refused() {
    let s = site().await;
    phones(&s).await;
    let err = s
        .create(
            "shop_category",
            json!({"name": "تکراری", "slug": "phones", "position": 2,
                "attributes": [], "published": true}),
        )
        .await
        .unwrap_err();
    assert_eq!(
        codes(err),
        [("/data/slug".to_owned(), "slug.taken".to_owned())]
    );
}

#[tokio::test]
async fn an_attribute_set_must_make_sense() {
    let s = site().await;
    let make = |attrs: Value| {
        json!({"name": "x", "slug": "x", "position": 1,
            "attributes": attrs, "published": true})
    };
    let attr = |key: &str, kind: &str, choices: Value| {
        json!({"key": key, "label": "ل", "kind": kind,
            "unit": null, "choices": choices, "required": false, "on_site": true, "varies": false})
    };
    // the same key twice
    let e = s
        .create(
            "shop_category",
            make(json!([
                attr("a", "text", json!([])),
                attr("a", "text", json!([]))
            ])),
        )
        .await
        .unwrap_err();
    assert_eq!(
        codes(e),
        [("/data/attributes/1/key".to_owned(), "pattern".to_owned())]
    );
    // a choice with nothing to choose
    let e = s
        .create(
            "shop_category",
            make(json!([attr("a", "choice", json!([]))])),
        )
        .await
        .unwrap_err();
    assert_eq!(
        codes(e),
        [(
            "/data/attributes/0/choices".to_owned(),
            "minItems".to_owned()
        )]
    );
    // choices on something that is not a choice
    let e = s
        .create(
            "shop_category",
            make(json!([attr("a", "number", json!(["۱"]))])),
        )
        .await
        .unwrap_err();
    assert_eq!(
        codes(e),
        [(
            "/data/attributes/0/choices".to_owned(),
            "maxItems".to_owned()
        )]
    );
    // a key that is not a plain identifier is caught by the schema
    let e = s
        .create(
            "shop_category",
            make(json!([attr("Brand Name", "text", json!([]))])),
        )
        .await
        .unwrap_err();
    assert_eq!(codes(e)[0].1, "pattern");
}
