//! The questions the server asks of the shop's tables: direct calls, answered
//! the same with the module on or off.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Value, json, sqlx};
use karb_module_shop::{
    Shop, delivery_and_payment, first_missing_step, has_own_product, new_requests, sample_rows,
};

async fn site() -> Site {
    Site::new(vec![Box::new(Shop)]).await
}

#[tokio::test]
async fn an_empty_shop_asks_for_a_category_first_on_or_off() {
    let s = site().await;
    for enabled in [true, false] {
        s.set_enabled("shop", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        assert_eq!(
            first_missing_step(&mut conn).await.unwrap(),
            Some("/e/shop_category")
        );
        assert_eq!(
            delivery_and_payment(&mut conn).await.unwrap(),
            (false, false)
        );
        assert!(!has_own_product(&mut conn).await.unwrap());
        assert_eq!(new_requests(&mut conn).await.unwrap(), (0, None));
    }
}

#[tokio::test]
async fn a_published_category_moves_the_first_step_to_the_product() {
    let s = site().await;
    s.create(
        "shop_category",
        json!({"name": "گوشی موبایل", "slug": "phones", "position": 1,
            "attributes": [], "published": true}),
    )
    .await
    .unwrap();
    for enabled in [true, false] {
        s.set_enabled("shop", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        assert_eq!(
            first_missing_step(&mut conn).await.unwrap(),
            Some("/e/shop_product")
        );
    }
}

#[tokio::test]
async fn a_new_purchase_request_is_counted_on_or_off() {
    let s = site().await;
    s.run_as(
        &s.visitor(),
        "shop_request.intake",
        json!({ "data": {"name": "مریم", "phone": "09121234567", "message": "موجود است؟"} }),
    )
    .await
    .unwrap();
    for enabled in [true, false] {
        s.set_enabled("shop", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        let (n, oldest) = new_requests(&mut conn).await.unwrap();
        assert_eq!(n, 1);
        assert!(oldest.is_some());
    }
}

fn category(slug: &str, published: bool) -> Value {
    json!({"name": slug, "slug": slug, "position": 1, "attributes": [], "published": published})
}

fn product(slug: &str, cat: &str) -> Value {
    json!({"name": slug, "slug": slug, "code": slug, "category": cat,
        "price_rial": 1_000_000_i64, "in_stock": true, "photos": [], "description": "",
        "attributes": [], "published": true})
}

#[tokio::test]
async fn only_the_owners_published_product_counts_as_their_own() {
    let s = site().await;
    let shown = s
        .create("shop_category", category("shown", true))
        .await
        .unwrap();
    let hidden = s
        .create("shop_category", category("hidden", false))
        .await
        .unwrap();

    // a pack's sample (written by `system`) does not count
    let sample = s
        .create("shop_product", product("sample", &shown))
        .await
        .unwrap();
    sqlx::query(
        "UPDATE shop_shop_product SET created_by = 'system', updated_by = 'system' WHERE id = ?",
    )
    .bind(&sample)
    .execute(s.pool())
    .await
    .unwrap();
    // the owner's product in a category that is not published does not count
    s.create("shop_product", product("in-hidden", &hidden))
        .await
        .unwrap();
    for enabled in [true, false] {
        s.set_enabled("shop", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        assert!(!has_own_product(&mut conn).await.unwrap());
    }

    // the owner's published product in a published category does
    s.set_enabled("shop", true).await;
    s.create("shop_product", product("mine", &shown))
        .await
        .unwrap();
    for enabled in [true, false] {
        s.set_enabled("shop", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        assert!(has_own_product(&mut conn).await.unwrap());
    }
}

#[tokio::test]
async fn a_request_without_a_status_is_new_and_an_answered_one_is_not() {
    let s = site().await;
    let fresh = s
        .create(
            "shop_request",
            json!({"name": "الف", "phone": "09121234567"}),
        )
        .await
        .unwrap();
    // an old row may hold no status at all
    sqlx::query("UPDATE shop_shop_request SET data = json_remove(data, '$.status') WHERE id = ?")
        .bind(&fresh)
        .execute(s.pool())
        .await
        .unwrap();
    s.create(
        "shop_request",
        json!({"name": "ب", "phone": "09121234568", "status": "done"}),
    )
    .await
    .unwrap();
    for enabled in [true, false] {
        s.set_enabled("shop", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        let (n, oldest) = new_requests(&mut conn).await.unwrap();
        assert_eq!(n, 1);
        assert!(oldest.is_some());
    }
}

#[tokio::test]
async fn the_rows_are_listed_categories_then_products_on_or_off() {
    let s = site().await;
    for enabled in [true, false] {
        s.set_enabled("shop", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        assert!(sample_rows(&mut conn).await.unwrap().is_empty());
    }
    s.set_enabled("shop", true).await;
    let cat = s
        .create("shop_category", category("shown", true))
        .await
        .unwrap();
    s.create("shop_product", product("mine", &cat))
        .await
        .unwrap();
    for enabled in [true, false] {
        s.set_enabled("shop", enabled).await;
        let mut conn = s.pool().acquire().await.unwrap();
        let kinds: Vec<&str> = sample_rows(&mut conn)
            .await
            .unwrap()
            .into_iter()
            .map(|(k, _)| k)
            .collect();
        assert_eq!(kinds, ["category", "product"]);
    }
}
