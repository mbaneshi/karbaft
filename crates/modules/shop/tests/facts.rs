//! The questions the server asks of the shop's tables: direct calls, answered
//! the same with the module on or off.

use karb_core::sdk::json;
use karb_core::sdk::testkit::TestSite as Site;
use karb_module_shop::{
    Shop, delivery_and_payment, first_missing_step, has_own_product, new_requests,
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
