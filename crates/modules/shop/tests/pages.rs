//! The store's public page loaders and sitemap (ADR 0026), on a read
//! snapshot as the server runs them.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{PageError, PageInput, Read, Value, json};
use karb_module_shop::{Shop, addresses, catalogue_page, product_page};

async fn store() -> (Site, String) {
    let s = Site::new(vec![Box::new(Shop)]).await;
    let cat = s
        .create(
            "shop_category",
            json!({"name": "قاب", "slug": "cases", "position": 1, "attributes": [], "published": true}),
        )
        .await
        .unwrap();
    let product = |slug: &str, price: i64, stock: bool, on: bool| {
        json!({"name": format!("قاب {slug}"), "slug": slug, "code": slug, "category": cat,
            "price_rial": price, "in_stock": stock,
            "photos": [{"image": format!("img-{slug}"), "alt": "عکس"}],
            "description": "", "attributes": [], "published": on})
    };
    let id = s
        .create("shop_product", product("red", 2_500_000, true, true))
        .await
        .unwrap();
    s.create("shop_product", product("blue", 0, false, true))
        .await
        .unwrap();
    s.create("shop_product", product("draft", 1, true, false))
        .await
        .unwrap();
    (s, id)
}

fn query(pairs: &[(&str, &str)]) -> PageInput {
    let mut input = PageInput::default();
    for (k, v) in pairs {
        input.query.insert((*k).into(), (*v).into());
    }
    input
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
async fn the_catalogue_page_reads_published_products_and_the_chosen_category() {
    let (s, _) = store().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let all = catalogue_page(&mut read, query(&[])).await.unwrap();
    assert_eq!(slugs(&all), ["blue", "red"]);
    assert_eq!(all["current"], Value::Null);
    let one = catalogue_page(&mut read, query(&[("category", "cases"), ("after", "")]))
        .await
        .unwrap();
    assert_eq!(one["current"], json!({"slug": "cases", "name": "قاب"}));
    let page = catalogue_page(&mut read, query(&[("after", "blue")]))
        .await
        .unwrap();
    assert_eq!(slugs(&page), ["red"]);
    for bad in [("category", "nope"), ("after", "nope")] {
        let e = catalogue_page(&mut read, query(&[bad])).await.unwrap_err();
        assert!(matches!(e, PageError::NotFound), "{bad:?}: {e:?}");
    }
}

#[tokio::test]
async fn the_product_page_adds_the_id_and_schema_org_product() {
    let (s, id) = store().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let mut input = PageInput::default();
    input.params.insert("slug".into(), "red".into());
    let p = product_page(&mut read, input.clone()).await.unwrap();
    assert_eq!(p["id"], id.as_str());
    assert_eq!(p["ld"]["@type"], "Product");
    assert_eq!(p["ld"]["offers"]["price"], 2_500_000);
    assert_eq!(p["ld"]["offers"]["priceCurrency"], "IRR");
    assert_eq!(p["ld"]["image"], json!(["/media/img-red?w=640"]));
    input.params.insert("slug".into(), "blue".into());
    let p = product_page(&mut read, input.clone()).await.unwrap();
    assert_eq!(p["ld"]["offers"].get("price"), None, "price 0 = call us");
    assert_eq!(
        p["ld"]["offers"]["availability"],
        "https://schema.org/OutOfStock"
    );
    input.params.insert("slug".into(), "draft".into());
    let e = product_page(&mut read, input).await.unwrap_err();
    assert!(matches!(e, PageError::NotFound), "{e:?}");
}

#[tokio::test]
async fn the_sitemap_has_the_catalogue_and_each_published_product() {
    let (s, _) = store().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let mut paths: Vec<String> = addresses(&mut read)
        .await
        .unwrap()
        .into_iter()
        .map(|e| {
            assert!(e.lastmod.len() >= 10, "{e:?}");
            e.path
        })
        .collect();
    paths.sort();
    assert_eq!(paths, ["/products", "/products/blue", "/products/red"]);
}

#[tokio::test]
async fn an_empty_store_lists_nothing() {
    let s = Site::new(vec![Box::new(Shop)]).await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    assert!(addresses(&mut read).await.unwrap().is_empty());
}

/// The site's currency as a start on a new database would have stored it.
async fn in_euro(s: &Site) {
    karb_core::sdk::sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('currency', '{"code":"EUR"}', 1)"#,
    )
    .execute(s.pool())
    .await
    .unwrap();
}

#[tokio::test]
async fn a_euro_sites_product_data_carries_its_currency_and_major_units() {
    let (s, _) = store().await;
    in_euro(&s).await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let mut input = PageInput::default();
    input.params.insert("slug".into(), "red".into());
    let p = product_page(&mut read, input).await.unwrap();
    // 2_500_000 stored is 2,500,000 cents: 25000.00, never the cent count.
    assert_eq!(p["ld"]["offers"]["priceCurrency"], "EUR");
    assert_eq!(p["ld"]["offers"]["price"], "25000.00");
}

#[tokio::test]
async fn a_euro_sites_price_filter_is_typed_in_euros_and_shown_back_in_euros() {
    let (s, _) = store().await;
    in_euro(&s).await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let from = catalogue_page(&mut read, query(&[("min", "25000")]))
        .await
        .unwrap();
    assert_eq!(slugs(&from), ["red"]);
    assert_eq!(from["filter"]["min"], "25000.00");
    let above = catalogue_page(&mut read, query(&[("min", "25000,01")]))
        .await
        .unwrap();
    assert!(slugs(&above).is_empty());
}
