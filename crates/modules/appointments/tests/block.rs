//! The `appointments_services` page section: its source and its boot checks.

use karb_core::sdk::source::{self, Bind};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Read, Value, json};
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
    let mut r = Read::begin(s.pool()).await.unwrap();
    let bind = Bind {
        from: "appointments.services".into(),
        where_: Default::default(),
        limit,
    };
    let data = source::read(&mut r, &bind, None).await.unwrap();
    data["services"].as_array().unwrap().clone()
}

#[tokio::test]
async fn lists_what_a_visitor_can_book_with_its_price() {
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
    assert_eq!(names, ["words", "amount", "no price"]);
    assert_eq!(got[0]["price"], "رایگان");
    assert_eq!(got[1]["price"], "۵۰۰٬۰۰۰ تومان");
    assert_eq!(got[1]["duration"], "۳۰ دقیقه");
    assert!(got[2].get("price").is_none() && got[2].get("price_rial").is_none());
    // Public fields only: nothing else of the record leaves.
    let fields = [
        "name",
        "duration_min",
        "price_text",
        "price_rial",
        "price",
        "duration",
    ];
    for item in &got {
        let mut keys = item.as_object().unwrap().keys();
        assert!(keys.all(|k| fields.contains(&k.as_str())), "{item}");
    }
    // Hidden services do not count against the limit.
    assert_eq!(read(&s, Some(2)).await.len(), 2);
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
