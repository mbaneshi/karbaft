//! The catalogue end to end on the SDK test kit: categories with their
//! attribute sets, products, and the read commands.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json, sqlx};
use karb_module_shop::{CatalogueInput, Shop, load_catalogue, load_product};

async fn site() -> Site {
    Site::new(vec![Box::new(Shop)]).await
}

pub fn phone_set() -> Value {
    json!([
        {"key": "brand", "label": "برند", "kind": "choice", "unit": null,
         "choices": [{"value": "سامسونگ"}, {"value": "اپل"}, {"value": "شیائومی"}],
         "required": true, "on_site": true, "varies": false},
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
    assert_eq!(
        row["data"]["attributes"][0]["choices"][2],
        json!({"value": "شیائومی"})
    );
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
            make(json!([attr("a", "number", json!([{"value": "۱"}]))])),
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

fn s24(cat: &str) -> Value {
    json!({"name": "گلکسی S24", "slug": "galaxy-s24", "code": "SM-S921", "category": cat,
        "price_rial": 520_000_000_i64, "in_stock": true, "photos": [], "description": "",
        "attributes": [{"key": "brand", "value": "سامسونگ"}, {"key": "storage", "value": "256"}],
        "published": true})
}

#[tokio::test]
async fn a_product_belongs_to_a_category() {
    let s = site().await;
    let cat = phones(&s).await;
    let id = s.create("shop_product", s24(&cat)).await.unwrap();
    assert_eq!(
        s.get("shop_product", &id).await.unwrap()["data"]["price_rial"],
        520_000_000_i64
    );
    let mut orphan = s24(&cat);
    orphan["category"] = json!("no-such-id");
    orphan["slug"] = json!("x");
    orphan["code"] = json!("x");
    assert_eq!(
        codes(s.create("shop_product", orphan).await.unwrap_err()),
        [("/data/category".to_owned(), "ref".to_owned())]
    );
}

#[tokio::test]
async fn code_and_slug_are_unique_and_freed_by_a_delete() {
    let s = site().await;
    let cat = phones(&s).await;
    let id = s.create("shop_product", s24(&cat)).await.unwrap();
    let mut twin = s24(&cat);
    twin["slug"] = json!("other");
    assert_eq!(
        codes(s.create("shop_product", twin).await.unwrap_err()),
        [("/data/code".to_owned(), "code.taken".to_owned())]
    );
    let mut twin = s24(&cat);
    twin["code"] = json!("OTHER");
    assert_eq!(
        codes(s.create("shop_product", twin).await.unwrap_err()),
        [("/data/slug".to_owned(), "slug.taken".to_owned())]
    );
    let version = s.get("shop_product", &id).await.unwrap()["version"].clone();
    s.run("shop_product.delete", json!({"id": id, "version": version}))
        .await
        .unwrap();
    s.create("shop_product", s24(&cat)).await.unwrap();
}

#[tokio::test]
async fn a_category_in_use_cannot_be_deleted() {
    let s = site().await;
    let cat = phones(&s).await;
    let id = s.create("shop_product", s24(&cat)).await.unwrap();
    let version = s.get("shop_category", &cat).await.unwrap()["version"].clone();
    let err = s
        .run(
            "shop_category.delete",
            json!({"id": cat, "version": version}),
        )
        .await
        .unwrap_err();
    assert!(
        matches!(err, CommandError::EntityReferenced { count: 1, .. }),
        "{err:?}"
    );
    assert!(s.get("shop_product", &id).await.is_some());
}

#[tokio::test]
async fn a_price_is_whole_rials_and_never_negative() {
    let s = site().await;
    let cat = phones(&s).await;
    let mut p = s24(&cat);
    p["price_rial"] = json!(-1);
    assert_eq!(
        codes(s.create("shop_product", p).await.unwrap_err()),
        [("/data/price_rial".to_owned(), "minimum".to_owned())]
    );
    let mut p = s24(&cat);
    p["price_rial"] = json!(1.5);
    assert_eq!(
        codes(s.create("shop_product", p).await.unwrap_err())[0].0,
        "/data/price_rial"
    );
}

/// A published phone (`galaxy-s24`), an unpublished one (`hidden`), and a
/// published case (`case`) in an unpublished category (`draft`).
async fn a_shop_with_things_not_to_show(s: &Site) {
    let cat = phones(s).await;
    s.create("shop_product", s24(&cat)).await.unwrap();
    let mut hidden = s24(&cat);
    hidden["slug"] = json!("hidden");
    hidden["code"] = json!("H");
    hidden["published"] = json!(false);
    s.create("shop_product", hidden).await.unwrap();
    let draft_cat = s
        .create(
            "shop_category",
            json!({"name": "پیش‌نویس", "slug": "draft", "position": 2,
                "attributes": [], "published": false}),
        )
        .await
        .unwrap();
    s.create(
        "shop_product",
        json!({"name": "قاب", "slug": "case", "code": "C1", "category": draft_cat,
            "price_rial": 1_000_000, "in_stock": true, "photos": [{"image": "img-1", "alt": "قاب"}],
            "description": "", "attributes": [], "published": true}),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn the_catalogue_shows_only_what_is_published() {
    let s = site().await;
    a_shop_with_things_not_to_show(&s).await;

    let out = s.run("shop.catalogue", json!({})).await.unwrap();
    assert_eq!(
        out["categories"],
        json!([{"slug": "phones", "name": "گوشی موبایل"}])
    );
    assert_eq!(out["products"].as_array().unwrap().len(), 1);
    assert_eq!(
        out["products"][0],
        json!({"slug": "galaxy-s24", "name": "گلکسی S24", "code": "SM-S921",
            "price_rial": 520_000_000_i64, "in_stock": true, "photo": null, "category": "phones"})
    );
    assert_eq!(out["next"], Value::Null);
    assert!(matches!(
        s.run("shop.catalogue", json!({"category": "draft"})).await,
        Err(CommandError::NotFound(_))
    ));
}

#[tokio::test]
async fn a_product_page_exists_only_for_what_is_published() {
    let s = site().await;
    a_shop_with_things_not_to_show(&s).await;
    assert!(
        s.run("shop.product", json!({"slug": "galaxy-s24"}))
            .await
            .is_ok()
    );
    // an unpublished product; a published product in an unpublished category
    for slug in ["hidden", "case"] {
        let out = s.run("shop.product", json!({"slug": slug})).await;
        assert!(
            matches!(out, Err(CommandError::NotFound(_))),
            "{slug}: {out:?}"
        );
    }
}

#[tokio::test]
async fn the_catalogue_pages_through_products() {
    let s = site().await;
    let cat = phones(&s).await;
    for n in 1..=5 {
        let mut p = s24(&cat);
        p["name"] = json!(format!("گوشی {n}"));
        p["slug"] = json!(format!("p{n}"));
        p["code"] = json!(format!("P{n}"));
        s.create("shop_product", p).await.unwrap();
    }
    // newest first: p5 was created last
    let first = s.run("shop.catalogue", json!({"limit": 2})).await.unwrap();
    let slugs: Vec<&str> = first["products"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["slug"].as_str().unwrap())
        .collect();
    assert_eq!(slugs, ["p5", "p4"]);
    assert_eq!(first["next"], "p4");
    let second = s
        .run(
            "shop.catalogue",
            json!({"limit": 2, "after": first["next"]}),
        )
        .await
        .unwrap();
    assert_eq!(second["products"][0]["slug"], "p3");
    assert_eq!(second["next"], "p2");
    // the last page holds what is left and ends the walk
    let third = s
        .run(
            "shop.catalogue",
            json!({"limit": 2, "after": second["next"]}),
        )
        .await
        .unwrap();
    assert_eq!(third["products"].as_array().unwrap().len(), 1);
    assert_eq!(third["products"][0]["slug"], "p1");
    assert_eq!(third["next"], Value::Null);
}

#[tokio::test]
async fn a_page_holds_between_one_and_sixty_products() {
    let s = site().await;
    let cat = phones(&s).await;
    for n in 1..=61 {
        let mut p = s24(&cat);
        p["slug"] = json!(format!("p{n}"));
        p["code"] = json!(format!("P{n}"));
        s.create("shop_product", p).await.unwrap();
    }
    let page = |input: Value| {
        let s = &s;
        async move {
            let out = s.run("shop.catalogue", input).await.unwrap();
            (
                out["products"].as_array().unwrap().len(),
                out["next"].clone(),
            )
        }
    };
    // 24 when not asked; never more than 60 (`MAX_PAGE`), never fewer than one
    assert_eq!(page(json!({})).await, (24, json!("p38")));
    assert_eq!(page(json!({"limit": 500})).await, (60, json!("p2")));
    assert_eq!(page(json!({"limit": 0})).await, (1, json!("p61")));
}

#[tokio::test]
async fn a_cursor_that_names_no_product_is_refused() {
    let s = site().await;
    let cat = phones(&s).await;
    s.create("shop_product", s24(&cat)).await.unwrap();
    // not a silent restart at the first page
    assert!(matches!(
        s.run("shop.catalogue", json!({"after": "no-such-product"}))
            .await,
        Err(CommandError::NotFound(_))
    ));
}

#[tokio::test]
async fn a_product_page_shows_the_set_attributes_marked_for_the_site() {
    let s = site().await;
    let cat = phones(&s).await;
    let mut p = s24(&cat);
    p["attributes"] = json!([{"key": "imei_tracked", "value": "بله"}, {"key": "storage", "value": "256"},
        {"key": "brand", "value": "سامسونگ"}, {"key": "gone", "value": "x"}]);
    s.create("shop_product", p).await.unwrap();
    let out = s
        .run("shop.product", json!({"slug": "galaxy-s24"}))
        .await
        .unwrap();
    // the set's order; `imei_tracked` is not for the site; `gone` is not in the set
    assert_eq!(
        out["attributes"],
        json!([
            {"key": "brand", "label": "برند", "value": "سامسونگ", "unit": null},
            {"key": "storage", "label": "حافظه", "value": "256", "unit": "گیگابایت"}])
    );
    assert_eq!(
        out["category"],
        json!({"slug": "phones", "name": "گوشی موبایل"})
    );
    assert!(matches!(
        s.run("shop.product", json!({"slug": "nope"})).await,
        Err(CommandError::NotFound(_))
    ));
}

// Review Focus 1.
#[tokio::test]
async fn a_set_that_changed_later_does_not_break_existing_products() {
    let s = site().await;
    let cat = phones(&s).await;
    s.create("shop_product", s24(&cat)).await.unwrap();
    // the owner now requires a warranty and drops `storage` from the set
    let row = s.get("shop_category", &cat).await.unwrap();
    let mut data = row["data"].clone();
    let mut attrs: Vec<Value> = data["attributes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|a| a["key"] != "storage")
        .cloned()
        .collect();
    attrs.push(
        json!({"key": "warranty", "label": "گارانتی", "kind": "number", "unit": "ماه",
        "choices": [], "required": true, "on_site": true, "varies": false}),
    );
    data["attributes"] = json!(attrs);
    s.run(
        "shop_category.update",
        json!({"id": cat, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();

    let page = s
        .run("shop.product", json!({"slug": "galaxy-s24"}))
        .await
        .unwrap();
    assert_eq!(
        page["attributes"],
        json!([{"key": "brand", "label": "برند", "value": "سامسونگ", "unit": null}])
    );
    assert_eq!(
        s.run("shop.catalogue", json!({})).await.unwrap()["products"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let check = s
        .run(
            "shop.product.check",
            json!({"category": cat,
                "attributes": [{"key": "brand", "value": "سامسونگ"}, {"key": "storage", "value": "256"}]}),
        )
        .await
        .unwrap();
    assert_eq!(
        check["errors"],
        json!([{"pointer": "/attributes/1/key", "code": "additionalProperties"},
            {"pointer": "/attributes", "code": "required"}])
    );
}

/// A public page will read through the plain functions, without a command:
/// it must show exactly what the command returns, and write nothing.
#[tokio::test]
async fn the_plain_read_functions_return_what_the_commands_return() {
    let s = site().await;
    let cat = phones(&s).await;
    for n in 1..=3 {
        let mut p = s24(&cat);
        p["slug"] = json!(format!("p{n}"));
        p["code"] = json!(format!("P{n}"));
        s.create("shop_product", p).await.unwrap();
    }
    let events = || async {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM event_log")
            .fetch_one(s.pool())
            .await
            .unwrap()
    };
    let before = events().await;

    let mut conn = s.pool().acquire().await.unwrap();
    let input = CatalogueInput {
        category: Some("phones".to_owned()),
        limit: Some(2),
        after: Some("p3".to_owned()),
        ..CatalogueInput::default()
    };
    let listed = load_catalogue(&mut conn, &input).await.unwrap();
    let shown = load_product(&mut conn, "p2").await.unwrap();
    assert!(matches!(
        load_product(&mut conn, "nope").await,
        Err(CommandError::NotFound(_))
    ));
    drop(conn);
    assert_eq!(events().await, before, "a plain read logs nothing");

    assert_eq!(listed["products"].as_array().unwrap().len(), 2);
    assert_eq!(
        listed,
        s.run(
            "shop.catalogue",
            json!({"category": "phones", "limit": 2, "after": "p3"})
        )
        .await
        .unwrap()
    );
    assert_eq!(
        shown,
        s.run("shop.product", json!({"slug": "p2"})).await.unwrap()
    );
}

/// A reader that sees `{"price_rial": 1999}` must also be told the unit
/// (ADR 00NN, M3c): every catalogue answer names its currency.
#[tokio::test]
async fn every_catalogue_answer_names_the_currency_its_prices_are_in() {
    let s = site().await;
    let mut conn = s.pool().acquire().await.unwrap();
    let rial = load_catalogue(&mut conn, &CatalogueInput::default())
        .await
        .unwrap();
    assert_eq!(rial["currency"], "IRR");
    drop(conn);
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('currency', '{"code":"EUR"}', 1)"#,
    )
    .execute(s.pool())
    .await
    .unwrap();
    let mut conn = s.pool().acquire().await.unwrap();
    let euro = load_catalogue(&mut conn, &CatalogueInput::default())
        .await
        .unwrap();
    assert_eq!(euro["currency"], "EUR");
}
