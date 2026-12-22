//! Finding a product (shop step 1): search by name and code, the three
//! sorts with paging, the filters and their combination, on `shop.catalogue`
//! and on the public page's loader; then what a product's page is given
//! (gallery, specifications, related products).

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, PageError, PageInput, Read, Value, json};
use karb_module_shop::{MAX_RELATED, Shop, catalogue_page, product_page};

/// One product to make: slug, name, code, category, price in rials, in
/// stock, published.
type Row<'a> = (&'a str, &'a str, &'a str, &'a str, i64, bool, bool);

/// Three categories (`phones`, `cases`, and the unpublished `secret`) and
/// the products below, created in this order (so `zeta` is the newest).
const ROWS: &[Row] = &[
    (
        "alpha",
        "گوشی آلفا ۱۳",
        "AL-13",
        "phones",
        300_000_000,
        true,
        true,
    ),
    (
        "beta",
        "گوشی بتا",
        "BT-200",
        "phones",
        100_000_000,
        false,
        true,
    ),
    (
        "gamma",
        "گوشی گاما",
        "GM_50%",
        "phones",
        200_000_000,
        true,
        true,
    ),
    ("repair", "تعمیر گوشی", "REP-1", "phones", 0, true, true),
    ("case-a", "قاب آلفا", "CS-A", "cases", 2_000_000, true, true),
    (
        "case-b",
        "قاب بتا",
        "CS-B",
        "cases",
        100_000_000,
        true,
        true,
    ),
    (
        "draft",
        "گوشی آلفا پیش‌نویس",
        "AL-DRAFT",
        "phones",
        50_000_000,
        true,
        false,
    ),
    (
        "hidden",
        "قاب آلفا پنهان",
        "AL-HIDDEN",
        "secret",
        60_000_000,
        true,
        true,
    ),
    (
        "zeta",
        "گوشی زتا",
        "ZT-9",
        "phones",
        100_000_000,
        true,
        true,
    ),
];

async fn store_of(rows: &[Row<'_>]) -> Site {
    let s = Site::new(vec![Box::new(Shop)]).await;
    let attributes = json!([
        {"key": "storage", "label": "حافظه", "kind": "number", "unit": "گیگابایت",
         "choices": [], "required": false, "on_site": true, "varies": true},
        {"key": "colour", "label": "رنگ", "kind": "text", "unit": null,
         "choices": [], "required": false, "on_site": true, "varies": true},
        {"key": "imei", "label": "ثبت IMEI", "kind": "boolean", "unit": null,
         "choices": [], "required": false, "on_site": false, "varies": false}
    ]);
    let mut ids = std::collections::BTreeMap::new();
    for (i, (slug, name, published)) in [
        ("phones", "گوشی", true),
        ("cases", "قاب", true),
        ("secret", "پنهان", false),
    ]
    .into_iter()
    .enumerate()
    {
        let id = s
            .create(
                "shop_category",
                json!({"name": name, "slug": slug, "position": i, "attributes": attributes,
                    "published": published}),
            )
            .await
            .unwrap();
        ids.insert(slug, id);
    }
    for (slug, name, code, category, price, stock, published) in rows {
        s.create(
            "shop_product",
            json!({"name": name, "slug": slug, "code": code, "category": ids[category],
                "price_rial": price, "in_stock": stock,
                "photos": [
                    {"image": format!("{slug}-1"), "alt": format!("{name} از رو")},
                    {"image": format!("{slug}-2"), "alt": format!("{name} از پشت")}
                ],
                "description": "خط یک\nخط دو",
                "attributes": [
                    {"key": "colour", "value": "آبی"},
                    {"key": "storage", "value": "128"},
                    {"key": "imei", "value": "بله"}
                ],
                "published": published}),
        )
        .await
        .unwrap();
    }
    s
}

async fn store() -> Site {
    store_of(ROWS).await
}

fn slugs(data: &Value) -> Vec<String> {
    data["products"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["slug"].as_str().unwrap().to_owned())
        .collect()
}

async fn list(s: &Site, input: Value) -> Vec<String> {
    slugs(&s.run("shop.catalogue", input).await.unwrap())
}

fn query(pairs: &[(&str, &str)]) -> PageInput {
    let mut input = PageInput::default();
    for (k, v) in pairs {
        input.query.insert((*k).into(), (*v).into());
    }
    input
}

async fn page(s: &Site, pairs: &[(&str, &str)]) -> Value {
    let mut read = Read::begin(s.pool()).await.unwrap();
    catalogue_page(&mut read, query(pairs)).await.unwrap()
}

// ---- search ---------------------------------------------------------------

#[tokio::test]
async fn a_search_finds_by_name_and_by_code() {
    let s = store().await;
    // By name; the newest first.
    assert_eq!(list(&s, json!({"q": "بتا"})).await, ["case-b", "beta"]);
    // By code, whatever the case of the letters.
    assert_eq!(list(&s, json!({"q": "zt-9"})).await, ["zeta"]);
    assert_eq!(list(&s, json!({"q": "CS-"})).await, ["case-b", "case-a"]);
    // Every word must be there, in the name or in the code.
    assert_eq!(list(&s, json!({"q": "گوشی al-13"})).await, ["alpha"]);
    assert_eq!(
        list(&s, json!({"q": "قاب گاما"})).await,
        Vec::<String>::new()
    );
    // Nothing found is an empty list with a count of 0, not an error.
    let none = s.run("shop.catalogue", json!({"q": "نیست"})).await.unwrap();
    assert_eq!(none["total"], 0);
    assert_eq!(none["next"], Value::Null);
}

#[tokio::test]
async fn a_search_reads_digits_and_letters_as_people_type_them() {
    let s = store().await;
    // The name holds «۱۳»; Latin, Persian and Arabic digits all find it.
    for q in ["13", "۱۳", "١٣"] {
        assert_eq!(list(&s, json!({"q": q})).await, ["alpha"], "{q}");
    }
    // Arabic ك and ي for Persian ک and ی («گوشی» typed on an Arabic keyboard).
    assert_eq!(list(&s, json!({"q": "گوشي زتا"})).await, ["zeta"]);
}

#[tokio::test]
async fn a_wildcard_in_a_search_is_a_plain_character() {
    let s = store().await;
    // `%` and `_` would match everything if they reached LIKE as they are.
    assert_eq!(list(&s, json!({"q": "%"})).await, ["gamma"]);
    assert_eq!(list(&s, json!({"q": "_"})).await, ["gamma"]);
    assert_eq!(list(&s, json!({"q": "50%"})).await, ["gamma"]);
    assert_eq!(list(&s, json!({"q": "g_5"})).await, Vec::<String>::new());
    assert_eq!(list(&s, json!({"q": "\\"})).await, Vec::<String>::new());
    // Text that would end a string in SQL is only text to look for.
    for q in ["' OR 1=1 --", "\"; DROP TABLE shop_shop_product; --"] {
        assert_eq!(list(&s, json!({"q": q})).await, Vec::<String>::new(), "{q}");
    }
    assert_eq!(
        list(&s, json!({})).await.len(),
        7,
        "the table is still there"
    );
}

#[tokio::test]
async fn a_search_never_returns_what_is_not_published() {
    let s = store().await;
    // «آلفا» is in a draft product and in a product of an unpublished
    // category too; `AL-` is the start of both their codes.
    for (input, expected) in [
        (json!({"q": "آلفا"}), vec!["case-a", "alpha"]),
        (json!({"q": "AL-"}), vec!["alpha"]),
        (json!({"q": "پیش‌نویس"}), vec![]),
        (json!({"q": "AL-HIDDEN"}), vec![]),
        (
            json!({"q": "آلفا", "sort": "cheapest"}),
            vec!["case-a", "alpha"],
        ),
        (
            json!({"q": "آلفا", "min_price": 1, "in_stock": true}),
            vec!["case-a", "alpha"],
        ),
    ] {
        assert_eq!(list(&s, input.clone()).await, expected, "{input}");
    }
    let out = s.run("shop.catalogue", json!({"q": "آلفا"})).await.unwrap();
    assert_eq!(out["total"], 2, "the count leaves them out too");
    // The unpublished category cannot be asked for by name either.
    assert!(matches!(
        s.run("shop.catalogue", json!({"category": "secret", "q": "آلفا"}))
            .await,
        Err(CommandError::NotFound(_))
    ));
}

// ---- sort and paging ------------------------------------------------------

/// Walks every page of `input` two products at a time.
async fn walk(s: &Site, mut input: Value) -> Vec<String> {
    input["limit"] = json!(2);
    let mut seen = vec![];
    for _ in 0..10 {
        let out = s.run("shop.catalogue", input.clone()).await.unwrap();
        assert_eq!(out["total"], 7, "the count is of every page");
        let got = slugs(&out);
        assert!(got.len() <= 2);
        seen.extend(got);
        match out["next"].as_str() {
            Some(next) => {
                assert_eq!(Some(next), seen.last().map(String::as_str));
                input["after"] = json!(next);
            }
            None => return seen,
        }
    }
    panic!("the walk did not end: {seen:?}");
}

#[tokio::test]
async fn each_sort_orders_the_whole_list_and_pages_through_it() {
    let s = store().await;
    // Newest: the order of creation, the last made first; a price of 0 has
    // no special place.
    let newest = [
        "zeta", "case-b", "case-a", "repair", "gamma", "beta", "alpha",
    ];
    // Cheapest: by price; equal prices newest first; "call us" (0) last.
    let cheapest = [
        "case-a", "zeta", "case-b", "beta", "gamma", "alpha", "repair",
    ];
    // Dearest: by price downwards; equal prices newest first; "call us" last.
    let dearest = [
        "alpha", "gamma", "zeta", "case-b", "beta", "case-a", "repair",
    ];
    for (sort, expected) in [
        (None, newest),
        (Some("newest"), newest),
        (Some("cheapest"), cheapest),
        (Some("dearest"), dearest),
    ] {
        let input = match sort {
            Some(name) => json!({"sort": name}),
            None => json!({}),
        };
        assert_eq!(
            list(&s, input.clone()).await,
            expected,
            "{sort:?} in one page"
        );
        // Page by page: nothing twice, nothing missed, the same order.
        assert_eq!(walk(&s, input).await, expected, "{sort:?} page by page");
    }
    let out = s
        .run("shop.catalogue", json!({"sort": "dearest"}))
        .await
        .unwrap();
    assert_eq!(out["sort"], "dearest");
}

#[tokio::test]
async fn a_sort_outside_the_list_and_an_unknown_input_are_refused_by_the_command() {
    let s = store().await;
    for input in [
        json!({"sort": "random"}),
        json!({"sort": "price_rial DESC; --"}),
        json!({"sort": 1}),
        json!({"order": "cheapest"}),
        json!({"min_price": "ten"}),
        json!({"min_price": -1}),
        json!({"in_stock": "yes"}),
        json!({"attributes": {"colour": "آبی"}}),
    ] {
        let out = s.run("shop.catalogue", input.clone()).await;
        assert!(out.is_err(), "{input} was accepted: {out:?}");
    }
}

#[tokio::test]
async fn the_cursor_only_accepts_a_listed_product() {
    let s = store().await;
    for slug in ["draft", "hidden", "nothing"] {
        let out = s.run("shop.catalogue", json!({"after": slug})).await;
        assert!(out.is_err(), "{slug} was accepted as a cursor: {out:?}");
    }
    assert!(
        s.run("shop.catalogue", json!({"after": "alpha"}))
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn an_overlong_search_is_refused_by_the_command() {
    let s = store().await;
    let out = s.run("shop.catalogue", json!({"q": "a".repeat(101)})).await;
    assert!(out.is_err(), "{out:?}");
}

// ---- filters --------------------------------------------------------------

#[tokio::test]
async fn each_filter_narrows_the_list() {
    let s = store().await;
    // Category.
    assert_eq!(
        list(&s, json!({"category": "cases"})).await,
        ["case-b", "case-a"]
    );
    // In stock: `beta` is the only one that is not. `false` asks for nothing.
    let in_stock = list(&s, json!({"in_stock": true})).await;
    assert_eq!(in_stock.len(), 6);
    assert!(!in_stock.contains(&"beta".to_owned()));
    assert_eq!(list(&s, json!({"in_stock": false})).await.len(), 7);
    // A price range holds its two ends, and leaves out a product with no
    // known price (0, "call us").
    assert_eq!(
        list(
            &s,
            json!({"min_price": 100_000_000, "max_price": 200_000_000})
        )
        .await,
        ["zeta", "case-b", "gamma", "beta"]
    );
    assert_eq!(
        list(&s, json!({"max_price": 2_000_000})).await,
        ["case-a"],
        "the 0-priced repair is not «cheap»"
    );
    assert_eq!(list(&s, json!({"min_price": 0})).await.len(), 6);
    assert_eq!(list(&s, json!({"min_price": 300_000_001})).await.len(), 0);
    // A range the wrong way round finds nothing; it is not an error.
    assert_eq!(
        list(
            &s,
            json!({"min_price": 200_000_000, "max_price": 100_000_000})
        )
        .await,
        Vec::<String>::new()
    );
}

#[tokio::test]
async fn the_filters_work_together_with_search_sort_and_paging() {
    let s = store().await;
    let input = json!({"category": "phones", "q": "گوشی", "in_stock": true,
        "min_price": 100_000_000, "max_price": 300_000_000, "sort": "cheapest", "limit": 2});
    let first = s.run("shop.catalogue", input.clone()).await.unwrap();
    assert_eq!(slugs(&first), ["zeta", "gamma"]);
    assert_eq!(first["total"], 3);
    assert_eq!(first["next"], "gamma");
    let mut second = input;
    second["after"] = json!("gamma");
    let second = s.run("shop.catalogue", second).await.unwrap();
    assert_eq!(slugs(&second), ["alpha"]);
    assert_eq!(second["next"], Value::Null);
}

// ---- the page's address ---------------------------------------------------

#[tokio::test]
async fn the_page_reads_everything_from_its_address() {
    let s = store().await;
    let data = page(
        &s,
        &[
            ("category", "phones"),
            ("q", " گوشی "),
            ("sort", "cheapest"),
            ("min", "۱۰٬۰۰۰٬۰۰۰"),
            ("max", "30,000,000"),
            ("stock", "1"),
        ],
    )
    .await;
    // Prices in the address are toman, as the page shows them.
    assert_eq!(slugs(&data), ["zeta", "gamma", "alpha"]);
    assert_eq!(data["total"], 3);
    assert_eq!(data["current"]["slug"], "phones");
    assert_eq!(data["filtered"], true);
    assert_eq!(
        data["filter"],
        json!({"q": "گوشی", "sort": "cheapest", "min": 10_000_000, "max": 30_000_000,
            "stock": true})
    );
    assert_eq!(data["sorts"], json!(["newest", "cheapest", "dearest"]));
    assert_eq!(data["more"], Value::Null, "one page");

    // Nothing asked: nothing narrowed, the default order.
    let plain = page(&s, &[("q", ""), ("min", ""), ("max", ""), ("sort", "")]).await;
    assert_eq!(plain["filtered"], false);
    assert_eq!(plain["filter"]["sort"], "newest");
    assert_eq!(plain["filter"]["min"], Value::Null);
    assert_eq!(slugs(&plain).len(), 7);
}

#[tokio::test]
async fn the_page_ignores_a_value_it_cannot_read() {
    let s = store().await;
    let newest = slugs(&page(&s, &[]).await);
    for bad in [
        ("sort", "random"),
        ("sort", "CHEAPEST"),
        ("sort", "price_rial DESC; --"),
        ("min", "ten"),
        ("min", "-5"),
        ("min", "1.5"),
        ("max", "1e9"),
        ("max", "99999999999999999999999999"),
        ("max", "9223372036854775807"),
        ("stock", "yes"),
        ("stock", "0"),
        ("colour", "آبی"),
    ] {
        let data = page(&s, &[bad]).await;
        assert_eq!(slugs(&data), newest, "{bad:?} changed the list");
        assert_eq!(data["filtered"], false, "{bad:?}");
    }
    // A category or a cursor that names nothing stays not-found.
    for bad in [
        ("category", "secret"),
        ("category", "nope"),
        ("after", "nope"),
    ] {
        let mut read = Read::begin(s.pool()).await.unwrap();
        let e = catalogue_page(&mut read, query(&[bad])).await.unwrap_err();
        assert!(matches!(e, PageError::NotFound), "{bad:?}: {e:?}");
    }
}

#[tokio::test]
async fn the_next_page_link_carries_the_filters_on() {
    // 26 phones at two prices: more than one page of 24.
    let rows: Vec<(String, String, i64)> = (1..=26)
        .map(|n| {
            (
                format!("p{n:02}"),
                format!("P-{n:02}"),
                if n % 2 == 0 { 20 } else { 10 },
            )
        })
        .collect();
    let rows: Vec<Row> = rows
        .iter()
        .map(|(slug, code, price)| {
            (
                slug.as_str(),
                "گوشی ۵%",
                code.as_str(),
                "phones",
                *price,
                true,
                true,
            )
        })
        .collect();
    let s = store_of(&rows).await;
    let pairs = [
        ("category", "phones"),
        ("q", "۵%"),
        ("sort", "dearest"),
        ("stock", "1"),
    ];
    let first = page(&s, &pairs).await;
    assert_eq!(first["total"], 26);
    assert_eq!(slugs(&first).len(), 24);
    // Dearest: the 13 even ones (newest first), then the odd ones.
    assert_eq!(slugs(&first)[0], "p26");
    assert_eq!(slugs(&first)[13], "p25");
    assert_eq!(first["next"], "p05");
    assert_eq!(
        first["more"],
        "category=phones&q=%DB%B5%25&sort=dearest&stock=1&after=p05"
    );
    // The link's own values, read back, give the rest and end the walk.
    let mut next = pairs.to_vec();
    next.push(("after", "p05"));
    let second = page(&s, &next).await;
    assert_eq!(slugs(&second), ["p03", "p01"]);
    assert_eq!(second["more"], Value::Null);
}

// ---- a product's page -----------------------------------------------------

async fn product(s: &Site, slug: &str) -> Value {
    let mut read = Read::begin(s.pool()).await.unwrap();
    let mut input = PageInput::default();
    input.params.insert("slug".into(), slug.into());
    product_page(&mut read, input).await.unwrap()
}

#[tokio::test]
async fn a_product_page_has_its_gallery_and_specifications() {
    let s = store().await;
    let p = product(&s, "alpha").await;
    // Every photo, in the owner's order, each with its text.
    assert_eq!(
        p["photos"],
        json!([
            {"image": "alpha-1", "alt": "گوشی آلفا ۱۳ از رو"},
            {"image": "alpha-2", "alt": "گوشی آلفا ۱۳ از پشت"}
        ])
    );
    // The specifications: the category's attributes marked for the site, in
    // the category's order (storage before colour), with label and unit.
    assert_eq!(
        p["attributes"],
        json!([
            {"key": "storage", "label": "حافظه", "value": "128", "unit": "گیگابایت"},
            {"key": "colour", "label": "رنگ", "value": "آبی", "unit": null}
        ])
    );
    assert_eq!(p["description"], "خط یک\nخط دو");
    assert_eq!(p["price_rial"], 300_000_000);
    assert_eq!(p["in_stock"], true);
    assert_eq!(p["category"], json!({"slug": "phones", "name": "گوشی"}));
}

#[tokio::test]
async fn related_products_are_four_published_ones_of_the_same_category() {
    let s = store().await;
    // `phones` holds alpha, beta, gamma, repair, zeta and the draft.
    let p = product(&s, "alpha").await;
    let related: Vec<&str> = p["related"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["slug"].as_str().unwrap())
        .collect();
    assert_eq!(MAX_RELATED, 4);
    assert_eq!(
        related,
        ["zeta", "repair", "gamma", "beta"],
        "newest first; not itself, not the draft, not another category's"
    );
    // A related product is what a card shows.
    assert_eq!(
        p["related"][0],
        json!({"slug": "zeta", "name": "گوشی زتا", "code": "ZT-9", "price_rial": 100_000_000,
            "in_stock": true, "photo": "zeta-1", "category": "phones"})
    );
    // Five others in the category: still four.
    assert_eq!(
        product(&s, "zeta").await["related"]
            .as_array()
            .unwrap()
            .len(),
        4
    );
    // One other product in the category: one related.
    let cases = product(&s, "case-a").await;
    assert_eq!(cases["related"].as_array().unwrap().len(), 1);
    assert_eq!(cases["related"][0]["slug"], "case-b");
    // The command returns the same.
    assert_eq!(
        s.run("shop.product", json!({"slug": "case-a"}))
            .await
            .unwrap()["related"],
        cases["related"]
    );
}

#[tokio::test]
async fn a_product_alone_in_its_category_has_no_related_products() {
    let s = store_of(&[
        ("only", "گوشی تنها", "ONE", "phones", 1, true, true),
        ("draft", "پیش‌نویس", "D", "phones", 1, true, false),
        ("case", "قاب", "C", "cases", 1, true, true),
    ])
    .await;
    assert_eq!(product(&s, "only").await["related"], json!([]));
}
