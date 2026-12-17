//! The shop's `shop_products` page section: its loader and its boot checks.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{PageError, Read, Value, json};
use karb_module_shop::{Shop, products_block};

async fn store() -> Site {
    let s = Site::new(vec![Box::new(Shop)]).await;
    let cat = |name: &str, slug: &str, position: i64| json!({"name": name, "slug": slug, "position": position, "attributes": [], "published": true});
    let cases = s
        .create("shop_category", cat("قاب", "cases", 1))
        .await
        .unwrap();
    let chargers = s
        .create("shop_category", cat("شارژر", "chargers", 2))
        .await
        .unwrap();
    let product = |slug: &str, category: &str, on: bool| {
        json!({"name": format!("کالا {slug}"), "slug": slug, "code": slug, "category": category,
            "price_rial": 1000, "in_stock": true, "photos": [], "description": "", "attributes": [], "published": on})
    };
    for (slug, c, on) in [
        ("c1", &cases, true),
        ("c2", &cases, true),
        ("hidden", &cases, false),
        ("ch1", &chargers, true),
    ] {
        s.create("shop_product", product(slug, c, on))
            .await
            .unwrap();
    }
    s
}

fn slugs(data: &Value) -> Vec<&str> {
    data["products"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["slug"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn lists_the_published_products_of_the_chosen_category() {
    let s = store().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let cases = products_block(&mut read, &json!({"category": "cases"}))
        .await
        .unwrap();
    let mut got = slugs(&cases);
    got.sort();
    assert_eq!(got, ["c1", "c2"]);
    let all = products_block(&mut read, &json!({})).await.unwrap();
    assert_eq!(slugs(&all).len(), 3, "every category when none is chosen");
    let two = products_block(&mut read, &json!({"limit": 1}))
        .await
        .unwrap();
    assert_eq!(slugs(&two).len(), 1);
}

#[tokio::test]
async fn an_unknown_category_or_bad_props_show_nothing() {
    let s = store().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let e = products_block(&mut read, &json!({"category": "nope"}))
        .await
        .unwrap_err();
    assert!(matches!(e, PageError::NotFound), "{e:?}");
    let e = products_block(&mut read, &json!({"limit": "many"}))
        .await
        .unwrap_err();
    assert!(matches!(e, PageError::NotFound), "{e:?}");
}

#[tokio::test]
async fn the_section_is_declared_and_checked_at_boot() {
    // Booting the module runs the kernel's checks: type prefix, template, schema, fixture.
    let _s = store().await;
    let b = karb_module_shop::products_section();
    assert_eq!(b.def.type_, "shop_products");
    assert_eq!(b.def.group, "shop");
    assert_eq!(
        b.def.variants.iter().map(|v| v.id).collect::<Vec<_>>(),
        ["grid", "strip"]
    );
    let mut read = Read::begin(_s.pool()).await.unwrap();
    let e = products_block(&mut read, &json!({"category": "cases", "colour": "red"}))
        .await
        .unwrap_err();
    assert!(
        matches!(e, PageError::NotFound),
        "extra props are refused: {e:?}"
    );
}
