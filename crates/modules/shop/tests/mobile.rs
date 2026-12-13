//! A mobile-phone shop's catalogue (`tests/data/mobile.json`) loads through
//! the generated commands and reads back through the read commands.
//!
//! The file names each category with a `key`; a product's `category` is
//! `"@<key>"`, replaced here by the id the category got.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Value, json};
use karb_module_shop::Shop;
use std::collections::HashMap;

const MOBILE: &str = include_str!("data/mobile.json");

#[tokio::test]
async fn the_mobile_shop_loads_and_reads_back() {
    let s = Site::new(vec![Box::new(Shop)]).await;
    let file: Value = serde_json::from_str(MOBILE).unwrap();

    let mut ids: HashMap<String, String> = HashMap::new();
    for category in file["categories"].as_array().unwrap() {
        let mut data = category.clone();
        let key = data.as_object_mut().unwrap().remove("key").unwrap();
        let id = s
            .create("shop_category", data)
            .await
            .unwrap_or_else(|e| panic!("category {key}: {e:?}"));
        ids.insert(key.as_str().unwrap().to_owned(), id);
    }
    let mut products = vec![];
    for product in file["products"].as_array().unwrap() {
        let mut data = product.clone();
        let key = data["category"]
            .as_str()
            .and_then(|c| c.strip_prefix('@'))
            .unwrap_or_else(|| panic!("{}: category must be \"@<key>\"", product["slug"]))
            .to_owned();
        data["category"] = json!(ids[&key]);
        s.create("shop_product", data.clone())
            .await
            .unwrap_or_else(|e| panic!("product {}: {e:?}", product["slug"]));
        products.push((key, data));
    }

    let all = s.run("shop.catalogue", json!({"limit": 60})).await.unwrap();
    assert_eq!(all["categories"].as_array().unwrap().len(), 3);
    assert_eq!(all["products"].as_array().unwrap().len(), 12);
    assert_eq!(all["next"], Value::Null);

    let phones = s
        .run("shop.catalogue", json!({"category": "phones"}))
        .await
        .unwrap();
    assert_eq!(phones["products"].as_array().unwrap().len(), 6);

    // Every product's attributes fit its own category's set.
    for (_, data) in &products {
        let check = s
            .run(
                "shop.product.check",
                json!({"category": data["category"], "attributes": data["attributes"]}),
            )
            .await
            .unwrap();
        assert_eq!(check["errors"], json!([]), "{}", data["slug"]);
    }

    let (_, first_phone) = products.iter().find(|(key, _)| key == "phones").unwrap();
    let page = s
        .run("shop.product", json!({"slug": first_phone["slug"]}))
        .await
        .unwrap();
    let storage = page["attributes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["key"] == "storage")
        .unwrap_or_else(|| panic!("no storage on the page: {page}"));
    assert_eq!(storage["unit"], "گیگابایت");
}
