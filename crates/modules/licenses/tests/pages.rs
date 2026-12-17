//! The public page loaders and the sitemap, on a read snapshot as the
//! server runs them.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{PageError, PageInput, Read, Value, json};
use karb_module_licenses::{Licenses, addresses, detail_page, list_page};

fn license(id: &str, title: &str, items: Value) -> Value {
    json!({
        "id": id, "code": null, "title": title, "official_title": null, "issuer": null,
        "sector": "صنفی", "introduction": null, "guide": null, "receive_method": null,
        "issue_duration": null, "validity": null,
        "source_url": format!("https://example.test/{id}"),
        "retrieved_at": "2026-11-25T19:06:48Z", "items": items,
    })
}

async fn site_with(licenses: Vec<Value>) -> Site {
    let s = Site::new(vec![Box::new(Licenses)]).await;
    if !licenses.is_empty() {
        s.run("licenses.import", json!({"licenses": licenses}))
            .await
            .unwrap();
    }
    s
}

fn query(page: &str) -> PageInput {
    let mut input = PageInput::default();
    input.query.insert("page".into(), page.into());
    input
}

fn by_id(id: &str) -> PageInput {
    let mut input = PageInput::default();
    input.params.insert("id".into(), id.into());
    input
}

fn thirty_one() -> Vec<Value> {
    // Titles sort in id order: "مجوز 00" .. "مجوز 30".
    (0..31)
        .map(|i| license(&format!("id{i:02}"), &format!("مجوز {i:02}"), json!([])))
        .collect()
}

fn ids(data: &Value) -> Vec<&str> {
    data["licenses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["id"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn empty_store_is_not_found() {
    let s = site_with(vec![]).await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let e = list_page(&mut read, PageInput::default())
        .await
        .unwrap_err();
    assert!(matches!(e, PageError::NotFound));
    let e = detail_page(&mut read, by_id("x")).await.unwrap_err();
    assert!(matches!(e, PageError::NotFound));
    assert!(addresses(&mut read).await.unwrap().is_empty());
}

#[tokio::test]
async fn list_pages_thirty_at_a_time() {
    let s = site_with(thirty_one()).await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let one = list_page(&mut read, query("1")).await.unwrap();
    let got = ids(&one);
    assert_eq!(got.len(), 30);
    assert_eq!(got[0], "id00");
    assert_eq!(got[29], "id29");
    assert_eq!(one["next"], json!(2));
    let two = list_page(&mut read, query("2")).await.unwrap();
    assert_eq!(ids(&two), ["id30"]);
    assert_eq!(two["prev"], json!(1));
    assert_eq!(two["next"], Value::Null);
}

#[tokio::test]
async fn bad_page_numbers() {
    let s = site_with(thirty_one()).await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    for bad in ["abc", "0", "-3", "", "99999999999999999999999"] {
        let d = list_page(&mut read, query(bad)).await.unwrap();
        assert_eq!(d["page"], json!(1), "page={bad:?}");
    }
    let e = list_page(&mut read, query("999999")).await.unwrap_err();
    assert!(matches!(e, PageError::NotFound));
    let e = list_page(&mut read, query("3")).await.unwrap_err();
    assert!(matches!(e, PageError::NotFound));
}

#[tokio::test]
async fn detail_groups_items_by_kind() {
    let items = json!([
        {"kind": "cost", "seq": 1, "label": "عوارض", "description": null, "amount": "100"},
        {"kind": "condition", "seq": 2, "label": "دوم", "description": null, "amount": null},
        {"kind": "condition", "seq": 1, "label": "اول", "description": "توضیح", "amount": null},
    ]);
    let s = site_with(vec![license("7", "پروانه", items)]).await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let d = detail_page(&mut read, by_id("7")).await.unwrap();
    let groups = d["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 2, "kinds without items are left out");
    assert_eq!(groups[0]["heading"], "شرایط");
    assert_eq!(groups[0]["items"][0]["label"], "اول");
    assert_eq!(groups[0]["items"][1]["label"], "دوم");
    assert_eq!(groups[1]["heading"], "هزینه‌ها");
    assert_eq!(groups[1]["items"][0]["amount"], "100");
    // A licence with nothing optional carries no empty values.
    assert_eq!(d["issuer"], Value::Null);
    assert_eq!(d["guide"], Value::Null);
}

#[tokio::test]
async fn unknown_id_is_not_found() {
    let s = site_with(vec![license("7", "پروانه", json!([]))]).await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    for id in ["8", "compare", ""] {
        let e = detail_page(&mut read, by_id(id)).await.unwrap_err();
        assert!(matches!(e, PageError::NotFound), "{id:?}");
    }
}

#[tokio::test]
async fn sitemap_lists_index_and_every_license() {
    let s = site_with(vec![
        license("7", "ب", json!([])),
        license("9", "الف", json!([])),
    ])
    .await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let paths: Vec<String> = addresses(&mut read)
        .await
        .unwrap()
        .into_iter()
        .map(|e| e.path)
        .collect();
    assert_eq!(paths, ["/licenses", "/licenses/7", "/licenses/9"]);
}
