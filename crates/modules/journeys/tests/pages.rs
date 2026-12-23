//! The public page loaders, on a read snapshot as the server runs them.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{PageError, PageInput, Read, Value, json};
use karb_module_journeys::{Journeys, assessment_page, roadmap_page};
use karb_module_licenses::Licenses;

fn item(kind: &str, seq: i64, label: &str) -> Value {
    json!({"kind": kind, "seq": seq, "label": label, "description": null, "amount": null})
}

async fn site() -> Site {
    let s = Site::new(vec![Box::new(Licenses), Box::new(Journeys)]).await;
    let one = |id: &str, items: Value| {
        json!({
            "id": id, "code": null, "title": "پروانه نمونه", "official_title": null,
            "issuer": "اتحادیه", "sector": "صنفی", "introduction": null, "guide": null,
            "receive_method": null, "issue_duration": null, "validity": null,
            "source_url": format!("https://example.test/{id}"),
            "retrieved_at": "2026-11-25T19:06:48Z", "items": items,
        })
    };
    let batch = json!({"licenses": [
        one("7", json!([
            item("document", 1, "اساسنامه شخص حقوقی"),
            item("document", 2, "کارت ملی"),
            item("cost", 1, "هزینه"),
            item("inquiry", 1, "استعلام ۱۲۳")])),
        one("empty", json!([])),
        one("a-b_c", json!([item("condition", 1, "شرط")])),
    ]});
    s.run("licenses.import", batch).await.unwrap();
    s
}

fn q(pairs: &[(&str, &str)]) -> PageInput {
    let mut input = PageInput::default();
    for (k, v) in pairs {
        input.query.insert((*k).to_owned(), (*v).to_owned());
    }
    input
}

async fn roadmap(s: &Site, pairs: &[(&str, &str)]) -> Result<Value, PageError> {
    let mut read = Read::begin(s.pool()).await.unwrap();
    roadmap_page(&mut read, q(pairs)).await
}

async fn assessment(s: &Site, pairs: &[(&str, &str)]) -> Result<Value, PageError> {
    let mut read = Read::begin(s.pool()).await.unwrap();
    assessment_page(&mut read, q(pairs)).await
}

fn stage<'a>(data: &'a Value, id: &str) -> &'a Value {
    data["stages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == id)
        .unwrap()
}

#[tokio::test]
async fn roadmap_page_shows_the_stages_for_a_known_licence() {
    let s = site().await;
    let data = roadmap(&s, &[("l", "7")]).await.unwrap();
    assert_eq!(data["title"], "پروانه نمونه");
    assert_eq!(data["total"], 4);
    assert_eq!(stage(&data, "documents")["count"], 2);
    assert_eq!(stage(&data, "costs")["count"], 1);
    assert_eq!(stage(&data, "checks")["items"][0]["label"], "استعلام ۱۲۳");
}

#[tokio::test]
async fn an_applicant_marks_items_and_drops_none() {
    let s = site().await;
    let data = roadmap(&s, &[("l", "7"), ("who", "person")]).await.unwrap();
    assert_eq!(data["who"], "person");
    assert_eq!(data["total"], 4);
    let docs = stage(&data, "documents")["items"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(docs.len(), 2);
    assert_eq!(
        docs[0]["for_applicant"], false,
        "company-only item is marked"
    );
    assert_eq!(docs[1]["for_applicant"], true);
}

#[tokio::test]
async fn unknown_licence_is_not_found() {
    let s = site().await;
    let pairs = &[("l", "nope")][..];
    assert!(matches!(roadmap(&s, pairs).await, Err(PageError::NotFound)));
    assert!(matches!(
        assessment(&s, pairs).await,
        Err(PageError::NotFound)
    ));
}

#[tokio::test]
async fn without_a_licence_the_assessment_is_the_search_for_one() {
    let s = site().await;
    // Nothing is listed until the visitor searches or picks a sector.
    for pairs in [&[][..], &[("l", "")][..], &[("l", "   ")][..]] {
        let start = assessment(&s, pairs).await.unwrap();
        assert_eq!(start["start"], json!(true));
        assert_eq!(start["searched"], json!(false));
        assert_eq!(start["licenses"], json!([]));
        assert_eq!(
            start["sectors"],
            json!([{"slug": "صنفی", "name": "صنفی", "count": 3}])
        );
    }
    // A search lists the licences, each leading to the choice of applicant.
    let found = assessment(&s, &[("q", "پروانه")]).await.unwrap();
    assert_eq!(found["searched"], json!(true));
    assert_eq!(found["total"], json!(3));
    let hrefs: Vec<&str> = found["licenses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["href"].as_str().unwrap())
        .collect();
    assert_eq!(
        hrefs,
        [
            "/assessment?l=7",
            "/assessment?l=a-b_c",
            "/assessment?l=empty"
        ]
    );
    // A sector does too; a search that finds nothing is still a page.
    let sector = assessment(&s, &[("sector", "صنفی")]).await.unwrap();
    assert_eq!(sector["total"], json!(3));
    let none = assessment(&s, &[("q", "هیچ")]).await.unwrap();
    assert_eq!(none["total"], json!(0));
    assert_eq!(none["licenses"], json!([]));
    // The finder's other filters are not this page's.
    let who = assessment(&s, &[("who", "foreign")]).await.unwrap();
    assert_eq!(who["searched"], json!(false));
}

#[tokio::test]
async fn without_a_licence_the_roadmap_points_to_the_start() {
    let s = site().await;
    for pairs in [&[][..], &[("l", " ")][..], &[("who", "person")][..]] {
        assert_eq!(roadmap(&s, pairs).await.unwrap(), json!({"start": true}));
    }
    // A site with no catalogue has neither page.
    let empty = Site::new(vec![Box::new(Licenses), Box::new(Journeys)]).await;
    assert!(matches!(
        roadmap(&empty, &[]).await,
        Err(PageError::NotFound)
    ));
    assert!(matches!(
        assessment(&empty, &[]).await,
        Err(PageError::NotFound)
    ));
}

#[tokio::test]
async fn unknown_applicant_falls_back_to_no_marking() {
    let s = site().await;
    let data = roadmap(&s, &[("l", "7"), ("who", "martian")])
        .await
        .unwrap();
    assert_eq!(data["who"], Value::Null);
    assert!(
        data["stages"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|s| s["items"].as_array().unwrap())
            .all(|i| i["for_applicant"] == true)
    );
}

#[tokio::test]
async fn overlong_or_markup_query_never_errors() {
    let s = site().await;
    let long = "9".repeat(100_000);
    let markup = "<script>alert(1)</script>&\"'%00";
    for value in [
        long.as_str(),
        markup,
        "۱۲۳",
        "../../etc/passwd",
        "7' OR '1'='1",
    ] {
        for pairs in [
            vec![("l", value)],
            vec![("l", "7"), ("who", value)],
            vec![("l", value), ("who", value)],
        ] {
            let r = roadmap(&s, &pairs).await;
            assert!(
                r.is_ok() || matches!(r, Err(PageError::NotFound)),
                "{pairs:?}"
            );
            let a = assessment(&s, &pairs).await;
            assert!(
                a.is_ok() || matches!(a, Err(PageError::NotFound)),
                "{pairs:?}"
            );
        }
    }
}

#[tokio::test]
async fn a_licence_with_no_items_gives_an_honest_empty_roadmap() {
    let s = site().await;
    let data = roadmap(&s, &[("l", "empty")]).await.unwrap();
    assert_eq!(data["total"], 0);
    assert!(
        data["stages"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["count"] == 0)
    );
}

#[tokio::test]
async fn assessment_offers_three_applicants_with_the_answer_in_the_address() {
    let s = site().await;
    let data = assessment(&s, &[("l", "a-b_c")]).await.unwrap();
    let hrefs: Vec<&str> = data["choices"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["href"].as_str().unwrap())
        .collect();
    assert_eq!(hrefs.len(), 3);
    assert_eq!(hrefs[0], "/roadmap?l=a-b_c&who=person");
    assert_eq!(data["plain_href"], "/roadmap?l=a-b_c");
}
