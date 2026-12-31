//! The `appointments_services` page section: its source and its boot checks.

use karb_core::sdk::source::{self, Bind};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Lang, Read, Value, json, sqlx};
use karb_module_appointments::{Appointments, services_section};

async fn clinic() -> (Site, String) {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    let location = s.create("location", json!({"name": "مطب"})).await.unwrap();
    (s, location)
}

async fn add(s: &Site, location: &str, name: &str, extra: Value) {
    let mut data = json!({"name": name, "duration_min": 30, "location": location});
    for (k, v) in extra.as_object().unwrap() {
        data[k] = v.clone();
    }
    s.create("service", data).await.unwrap();
}

async fn read(s: &Site, limit: Option<u32>) -> Vec<Value> {
    read_in(s, limit, None).await
}

async fn read_in(s: &Site, limit: Option<u32>, lang: Option<Lang>) -> Vec<Value> {
    let mut r = Read::begin(s.pool()).await.unwrap();
    let bind = Bind {
        from: "appointments.services".into(),
        where_: Default::default(),
        limit,
    };
    let data = source::read(&mut r, &bind, lang).await.unwrap();
    data["services"].as_array().unwrap().clone()
}

#[tokio::test]
async fn lists_the_active_services_with_the_owners_price_text() {
    let (s, l) = clinic().await;
    assert!(read(&s, None).await.is_empty(), "no rows, nothing read");
    add(
        &s,
        &l,
        "words",
        json!({"price_text": "رایگان", "price_rial": 5_000_000}),
    )
    .await;
    add(
        &s,
        &l,
        "amount",
        json!({"price_rial": 5_000_000, "description": "x"}),
    )
    .await;
    add(&s, &l, "no price", json!({"price_rial": 0})).await;
    add(&s, &l, "inactive", json!({"active": false})).await;
    add(&s, &l, "staff only", json!({"online": false})).await;
    let got = read(&s, None).await;
    let names: Vec<&str> = got.iter().map(|x| x["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["words", "amount", "no price", "staff only"]);
    assert_eq!(got[0]["price"], "رایگان");
    assert!(got[1].get("price").is_none() && got[1].get("price_rial").is_none());
    assert!(got[2].get("price").is_none());
    assert_eq!(got[1]["description"], "x");
    // Public fields only: nothing else of the record leaves.
    let fields = [
        "name",
        "description",
        "duration_min",
        "price_text",
        "price",
        "duration",
    ];
    for item in &got {
        let mut keys = item.as_object().unwrap().keys();
        assert!(keys.all(|k| fields.contains(&k.as_str())), "{item}");
    }
    // Inactive services do not count against the limit.
    assert_eq!(read(&s, Some(2)).await.len(), 2);
}

async fn duration_on_a_page_in(lang: Lang) -> String {
    let (s, l) = clinic().await;
    add(&s, &l, "a", json!({})).await;
    read_in(&s, None, Some(lang)).await[0]["duration"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn the_duration_is_persian_on_a_persian_page() {
    assert_eq!(duration_on_a_page_in(Lang::Fa).await, "۳۰ دقیقه");
    // The base-language page of a site with no language setting.
    let (s, l) = clinic().await;
    add(&s, &l, "a", json!({})).await;
    assert_eq!(read(&s, None).await[0]["duration"], "۳۰ دقیقه");
}

#[tokio::test]
async fn the_duration_is_arabic_on_an_arabic_page() {
    assert_eq!(duration_on_a_page_in(Lang::Ar).await, "30 دقيقة");
}

#[tokio::test]
async fn the_duration_is_english_on_an_english_page() {
    assert_eq!(duration_on_a_page_in(Lang::En).await, "30 minutes");
}

/// A page whose query names no language is in the site's own.
#[tokio::test]
async fn the_duration_follows_the_sites_language_when_the_page_names_none() {
    let (s, l) = clinic().await;
    add(&s, &l, "visit", json!({})).await;
    for (languages, said) in [
        (None, "۳۰ دقیقه"),
        (Some(r#"{"base":"ar"}"#), "30 دقيقة"),
        (Some(r#"{"base":"en"}"#), "30 minutes"),
        (Some(r#"{"base":"pt"}"#), "30 min"),
        (Some(r#"{"base":"fa"}"#), "۳۰ دقیقه"),
        (Some(r#"{"base":"xx"}"#), "۳۰ دقیقه"),
        (Some("{}"), "۳۰ دقیقه"),
    ] {
        if let Some(value) = languages {
            let sql = r#"INSERT INTO settings ("group", value, version, updated_at)
                VALUES ('languages', ?1, 1, '2026-12-17T09:00:00.000Z')
                ON CONFLICT ("group") DO UPDATE SET value = ?1"#;
            let row = sqlx::query(sql).bind(value);
            row.execute(s.pool()).await.unwrap();
        }
        let got = read(&s, None).await;
        assert_eq!(got[0]["duration"], said, "{languages:?}");
    }
}

#[tokio::test]
async fn the_section_is_declared_and_checked_at_boot() {
    // Booting the module runs the kernel's checks: type prefix, template,
    // schema, fixture, and the source its block reads.
    let (_s, _) = clinic().await;
    let b = services_section();
    assert_eq!(b.def.type_, "appointments_services");
    assert_eq!(b.def.group, "appointments");
    assert_eq!(
        b.def.variants.iter().map(|v| v.id).collect::<Vec<_>>(),
        ["list", "cards"]
    );
    let (owner, d) = source::source("appointments.services").expect("declared at boot");
    assert_eq!(
        (owner.as_str(), d.record, d.key, d.max_limit),
        ("appointments", "service", "services", 48)
    );
}
