//! The shop's `shop_products` page section: its source and its boot checks.

use karb_core::sdk::source::{self, Bind, bind_errors};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{PageError, Read, Value, json};
use karb_module_shop::{Shop, products_section};
use std::collections::BTreeMap;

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

fn bind(where_: &[(&str, &str)], limit: Option<u32>) -> Bind {
    Bind {
        from: "shop.products".into(),
        where_: where_
            .iter()
            .map(|(k, v)| ((*k).to_owned(), json!(v)))
            .collect::<BTreeMap<_, _>>(),
        limit,
    }
}

async fn read(s: &Site, b: &Bind) -> Result<Value, PageError> {
    let mut r = Read::begin(s.pool()).await.unwrap();
    source::read(&mut r, b, None).await
}

#[tokio::test]
async fn lists_the_published_products_of_the_chosen_category() {
    let s = store().await;
    let cases = read(&s, &bind(&[("category", "cases")], None))
        .await
        .unwrap();
    let mut got = slugs(&cases);
    got.sort();
    assert_eq!(got, ["c1", "c2"]);
    let all = read(&s, &bind(&[], None)).await.unwrap();
    assert_eq!(slugs(&all).len(), 3, "every category when none is chosen");
    let all = read(&s, &bind(&[("category", "")], None)).await.unwrap();
    assert_eq!(slugs(&all).len(), 3, "an empty category is no filter");
    let one = read(&s, &bind(&[], Some(1))).await.unwrap();
    assert_eq!(slugs(&one).len(), 1);
}

#[tokio::test]
async fn an_unknown_category_or_bad_props_show_nothing() {
    let s = store().await;
    let e = read(&s, &bind(&[("category", "nope")], None))
        .await
        .unwrap_err();
    assert!(matches!(e, PageError::NotFound), "{e:?}");
    // A binding that does not parse is refused at save and reads nothing.
    let reads = products_section().def.data.reads.unwrap();
    assert_eq!(
        bind_errors(&json!({"bind": {"limit": "many"}}), &reads),
        vec![("/bind".to_owned(), "bind.shape".to_owned())]
    );
    assert_eq!(
        source::binding_of(&json!({}), Some(&json!({"limit": "many"})), Some(&reads)),
        None
    );
}

#[tokio::test]
async fn the_section_is_declared_and_checked_at_boot() {
    // Booting the module runs the kernel's checks: type prefix, template,
    // schema, fixture, and the source its block reads.
    let s = store().await;
    let b = products_section();
    assert_eq!(b.def.type_, "shop_products");
    assert_eq!(b.def.group, "shop");
    assert_eq!(
        b.def.variants.iter().map(|v| v.id).collect::<Vec<_>>(),
        ["grid", "strip"]
    );
    // An undeclared filter is refused at save and never reaches the read.
    let reads = b.def.data.reads.unwrap();
    let colour = json!({"bind": {"from": "shop.products", "where": {"colour": "red"}}});
    assert_eq!(
        bind_errors(&colour, &reads),
        vec![("/bind/where/colour".to_owned(), "bind.where".to_owned())]
    );
    let got = read(&s, &bind(&[("category", "cases"), ("colour", "red")], None))
        .await
        .unwrap();
    assert_eq!(slugs(&got).len(), 2);
}

#[tokio::test]
async fn the_source_is_declared_and_public_fields_only() {
    let s = store().await;
    let (owner, d) = source::source("shop.products").expect("declared at boot");
    assert_eq!(
        (owner.as_str(), d.record, d.key),
        ("shop", "shop_product", "products")
    );
    let fields = [
        "slug",
        "name",
        "code",
        "price_rial",
        "in_stock",
        "photo",
        "category",
        // Made from the fields above (UI primitives stage 5e); image, price
        // and stock_note are absent when there is nothing to show.
        "href",
        "image",
        "price",
        "stock_note",
    ];
    assert_eq!(d.fields, fields);
    assert_eq!((d.filters, d.max_limit), (&["category"][..], 24));
    let all = read(&s, &bind(&[], None)).await.unwrap();
    for item in all["products"].as_array().unwrap() {
        let mut keys: Vec<&str> = item
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert!(keys.iter().all(|k| fields.contains(k)), "{item}");
        for always in &fields[..8] {
            assert!(keys.contains(always), "{always}: {item}");
        }
    }
}
