//! The public page loaders and the sitemap, on a read snapshot as the
//! server runs them.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{PageError, PageInput, Read, Value, json, sqlx};
use karb_module_licenses::{
    Licenses, addresses, compare_page, detail_page, list_page, sector_page, sectors_page,
};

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
async fn sitemap_lists_index_sectors_and_every_license() {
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
    // The list, the sectors and the one sector the two licences are in
    // («صنفی», percent-encoded), then every licence.
    assert_eq!(
        paths,
        [
            "/licenses",
            "/sectors",
            "/sectors/%D8%B5%D9%86%D9%81%DB%8C",
            "/licenses/7",
            "/licenses/9"
        ]
    );
}

// --- The finder (stage 2): search and filters in the address.

/// [`license`] with some fields replaced.
fn with(id: &str, title: &str, extra: Value) -> Value {
    let mut l = license(id, title, json!([]));
    for (k, v) in extra.as_object().unwrap() {
        l[k] = v.clone();
    }
    l
}

fn item(kind: &str, seq: i64, label: &str, mode: Option<&str>) -> Value {
    json!({"kind": kind, "seq": seq, "label": label, "mode": mode})
}

/// Five licences (those of rah-andaz's own search test) with what the
/// filters read, and the names of their three sectors.
async fn finder_site() -> Site {
    let s = Site::new(vec![Box::new(Licenses)]).await;
    let licenses = json!([
        with(
            "1",
            "پروانه کسب رستوران",
            json!({
            "tags": "غذا، پذیرایی", "issuer": "اتحادیه صنفی", "sector": "food",
            "issue_duration": "7 روز کاری", "receiver_types": "اشخاص حقیقی",
            "items": [item("document", 1, "کارت ملی", None),
                      item("inquiry", 1, "استعلام پست", Some("برخط"))]})
        ),
        with(
            "2",
            "پروانه کسب رستوران سنتی (عرضه قلیان ممنوع است)",
            json!({
            "tags": "غذا", "sector": "food", "issue_duration": "2 ماه",
            "receiver_types": "اشخاص حقوقی",
            "items": [item("condition", 1, "حداقل سن ۱۸ سال", None),
                      item("document", 1, "کارت ملی", None),
                      item("inquiry", 1, "استعلام اماکن", Some("غیر برخط"))]})
        ),
        with(
            "3",
            "پروانه کسب خرده فروشی لبنیات ارگانيك",
            json!({
            "tags": "شیر، ماست", "sector": "retail", "issue_duration": "20 روز کاری",
            "receiver_types": "اشخاص حقیقی، اشخاص حقوقی"})
        ),
        with(
            "4",
            "پروانه کسب کافی شاپ",
            json!({
            "tags": "قهوه، رستوران کوچک", "sector": "food"})
        ),
        with(
            "5",
            "مجوز آموزشگاه رانندگی",
            json!({
            "issuer": "پلیس راهور", "sector": "education", "issue_duration": "45 روز",
            "receiver_types": "اشخاص حقیقی، اتباع خارجی حقیقی"})
        ),
    ]);
    s.run(
        "licenses.import",
        json!({"licenses": licenses, "sectors": [
            {"slug": "food", "name": "غذا و خوراکی"},
            {"slug": "retail", "name": "فروشگاه و بازرگانی"},
            {"slug": "education", "name": "آموزش"}]}),
    )
    .await
    .unwrap();
    s
}

#[tokio::test]
async fn a_licence_names_its_sector() {
    let s = finder_site().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let d = detail_page(&mut read, by_id("1")).await.unwrap();
    assert_eq!(d["sector"], "food");
    assert_eq!(d["sector_name"], "غذا و خوراکی");
}

fn asks(pairs: &[(&str, &str)]) -> PageInput {
    let mut input = PageInput::default();
    for (k, v) in pairs {
        input.query.insert((*k).into(), (*v).into());
    }
    input
}

async fn found(s: &Site, pairs: &[(&str, &str)]) -> Vec<String> {
    let mut read = Read::begin(s.pool()).await.unwrap();
    let data = list_page(&mut read, asks(pairs)).await.unwrap();
    ids(&data).into_iter().map(str::to_owned).collect()
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

#[tokio::test]
async fn the_finder_searches_title_tags_and_issuer() {
    let s = finder_site().await;
    // Title hits first, the shorter title first; then the tag hit.
    assert_eq!(found(&s, &[("q", "رستوران")]).await, ["1", "2", "4"]);
    // Arabic or Persian spelling, in the data or in the query.
    assert_eq!(found(&s, &[("q", "لبنیات ارگانیک")]).await, ["3"]);
    assert_eq!(found(&s, &[("q", "ماست")]).await, ["3"]);
    assert_eq!(found(&s, &[("q", "راهور")]).await, ["5"]);
    assert_eq!(found(&s, &[("q", "رستوران سنتی")]).await, ["2"]);
}

#[tokio::test]
async fn a_view_that_matches_nothing_is_a_page_that_says_so() {
    let s = finder_site().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let data = list_page(&mut read, asks(&[("q", "رستوران رانندگی")]))
        .await
        .unwrap();
    assert_eq!(data["total"], json!(0));
    assert_eq!(data["filtered"], json!(true));
    assert_eq!(data["catalogue"], json!(5));
    assert!(ids(&data).is_empty());
    // A page past the last is still not found.
    let e = list_page(&mut read, asks(&[("q", "رستوران"), ("p", "2")]))
        .await
        .unwrap_err();
    assert!(matches!(e, PageError::NotFound));
}

#[tokio::test]
async fn the_finder_filters_by_sector_applicant_speed_and_offline_checks() {
    let s = finder_site().await;
    assert_eq!(
        sorted(found(&s, &[("sector", "food")]).await),
        ["1", "2", "4"]
    );
    assert_eq!(found(&s, &[("who", "foreign")]).await, ["5"]);
    assert_eq!(sorted(found(&s, &[("who", "company")]).await), ["2", "3"]);
    // Up to a working week; up to 30 working days; longer (2 months are 44).
    assert_eq!(found(&s, &[("speed", "fast")]).await, ["1"]);
    assert_eq!(found(&s, &[("speed", "mid")]).await, ["3"]);
    assert_eq!(sorted(found(&s, &[("speed", "slow")]).await), ["2", "5"]);
    assert_eq!(found(&s, &[("offline", "some")]).await, ["2"]);
    assert_eq!(
        sorted(found(&s, &[("offline", "none")]).await),
        ["1", "3", "4", "5"]
    );
    // Filters combine with each other and with a query.
    assert_eq!(
        found(
            &s,
            &[("q", "رستوران"), ("sector", "food"), ("who", "company")]
        )
        .await,
        ["2"]
    );
    // A value that is not one of the choices is no filter.
    assert_eq!(found(&s, &[("speed", "instant")]).await.len(), 5);
}

#[tokio::test]
async fn without_a_query_the_lightest_licences_come_first() {
    let s = finder_site().await;
    // Requirements 0, 0, 0, 2, 3; among the three with none: 20 days, 45
    // days, no stated time.
    assert_eq!(found(&s, &[]).await, ["3", "5", "4", "1", "2"]);
}

#[tokio::test]
async fn the_list_carries_what_a_card_shows_and_the_sectors_by_name() {
    let s = finder_site().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let data = list_page(&mut read, asks(&[("q", "رستوران سنتی")]))
        .await
        .unwrap();
    assert_eq!(
        data["licenses"][0],
        json!({"id": "2", "title": "پروانه کسب رستوران سنتی (عرضه قلیان ممنوع است)",
               "issuer": null, "sector": "food", "sector_name": "غذا و خوراکی",
               "requirements": 3, "days": 44, "offline": true})
    );
    assert_eq!(
        data["sectors"],
        json!([
            {"slug": "food", "name": "غذا و خوراکی", "count": 3},
            {"slug": "education", "name": "آموزش", "count": 1},
            {"slug": "retail", "name": "فروشگاه و بازرگانی", "count": 1}
        ])
    );
    assert_eq!(data["q"], json!("رستوران سنتی"));
}

#[tokio::test]
async fn paging_links_keep_the_view() {
    let s = site_with(thirty_one()).await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let one = list_page(&mut read, asks(&[("q", "مجوز"), ("who", "nobody")]))
        .await
        .unwrap();
    assert_eq!(one["total"], json!(31));
    assert_eq!(one["prev_href"], json!(null));
    assert_eq!(
        one["next_href"],
        json!("/licenses?q=%D9%85%D8%AC%D9%88%D8%B2&p=2")
    );
    // `?p=` is the page, as on the old site; `?page=` still works.
    let two = list_page(&mut read, asks(&[("q", "مجوز"), ("p", "2")]))
        .await
        .unwrap();
    assert_eq!(ids(&two).len(), 1);
    assert_eq!(
        two["prev_href"],
        json!("/licenses?q=%D9%85%D8%AC%D9%88%D8%B2")
    );
    let plain = list_page(&mut read, asks(&[("page", "2")])).await.unwrap();
    assert_eq!(plain["page"], json!(2));
    assert_eq!(plain["prev_href"], json!("/licenses"));
    assert_eq!(plain["filtered"], json!(false));
}

#[tokio::test]
async fn a_site_imported_before_the_finder_still_lists_and_searches_titles() {
    let s = finder_site().await;
    sqlx::query("DELETE FROM licenses_finder")
        .execute(s.pool())
        .await
        .unwrap();
    assert_eq!(found(&s, &[]).await.len(), 5);
    // The title is folded on the way; tags and the issuer are not there.
    assert_eq!(found(&s, &[("q", "رستوران")]).await, ["1", "2"]);
    assert!(found(&s, &[("q", "ماست")]).await.is_empty());
    // What was never worked out matches no speed or offline filter.
    assert!(found(&s, &[("speed", "fast")]).await.is_empty());
    assert_eq!(
        sorted(found(&s, &[("sector", "food")]).await),
        ["1", "2", "4"]
    );
}

// --- The sectors (stage 2).

fn by_slug(slug: &str) -> PageInput {
    let mut input = PageInput::default();
    input.params.insert("slug".into(), slug.into());
    input
}

#[tokio::test]
async fn the_sectors_page_lists_each_sector_with_its_count_and_median_time() {
    let s = finder_site().await;
    // A licence no rule placed: its sector has no page and is not listed.
    s.run(
        "licenses.import",
        json!({"licenses": [with("6", "مجوز بی‌نام", json!({"sector": "other"}))]}),
    )
    .await
    .unwrap();
    let mut read = Read::begin(s.pool()).await.unwrap();
    let data = sectors_page(&mut read, PageInput::default()).await.unwrap();
    // Largest first. Food: 7 and 44 working days stated, the upper middle is
    // 44; the third states none.
    assert_eq!(
        data["sectors"],
        json!([
            {"slug": "food", "name": "غذا و خوراکی", "count": 3, "href": "/sectors/food",
             "median_days": 44},
            {"slug": "education", "name": "آموزش", "count": 1, "href": "/sectors/education",
             "median_days": 45},
            {"slug": "retail", "name": "فروشگاه و بازرگانی", "count": 1,
             "href": "/sectors/retail", "median_days": 20}
        ])
    );
    assert_eq!(data["total"], json!(5));
}

#[tokio::test]
async fn a_sector_page_shows_its_profile() {
    let s = finder_site().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let data = sector_page(&mut read, by_slug("food")).await.unwrap();
    assert_eq!(data["name"], json!("غذا و خوراکی"));
    assert_eq!(data["count"], json!(3));
    assert_eq!(data["median_days"], json!(44));
    assert_eq!(data["with_offline_checks"], json!(1));
    assert_eq!(data["finder_href"], json!("/licenses?sector=food"));
    // Two of the three have no issuing body.
    assert_eq!(
        data["issuers"],
        json!([{"label": "نامشخص", "count": 2}, {"label": "اتحادیه صنفی", "count": 1}])
    );
    // 7 days is in «۴ تا ۷», 44 in «۳۱ تا ۶۰», where the median is.
    let bins: Vec<(i64, bool)> = data["time"]["bins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| (b["count"].as_i64().unwrap(), b["median"].as_bool().unwrap()))
        .collect();
    assert_eq!(
        bins,
        [
            (0, false),
            (1, false),
            (0, false),
            (0, false),
            (1, true),
            (0, false)
        ]
    );
    assert_eq!(data["time"]["known"], json!(2));
    assert_eq!(data["time"]["unknown"], json!(1));
    // «کارت ملی» is asked by two licences; one inquiry is answered offline.
    assert_eq!(
        data["documents"],
        json!([{"label": "کارت ملی", "count": 2, "offline": 0}])
    );
    assert_eq!(
        data["checks"],
        json!([
            {"label": "استعلام اماکن", "count": 1, "offline": 1},
            {"label": "استعلام پست", "count": 1, "offline": 0}
        ])
    );
    assert_eq!(
        data["applicants"],
        json!({"total": 3, "person": 1, "company": 1, "foreign": 0})
    );
}

#[tokio::test]
async fn a_sector_with_no_page_is_not_found() {
    let s = finder_site().await;
    s.run(
        "licenses.import",
        json!({"licenses": [with("6", "مجوز بی‌نام", json!({"sector": "other"}))]}),
    )
    .await
    .unwrap();
    let mut read = Read::begin(s.pool()).await.unwrap();
    for slug in ["other", "nowhere", ""] {
        let e = sector_page(&mut read, by_slug(slug)).await.unwrap_err();
        assert!(matches!(e, PageError::NotFound), "{slug}");
    }
    // A store whose only licences are in `other` has no sectors page.
    let lone = site_with(vec![with("1", "الف", json!({"sector": "other"}))]).await;
    let mut read = Read::begin(lone.pool()).await.unwrap();
    let e = sectors_page(&mut read, PageInput::default())
        .await
        .unwrap_err();
    assert!(matches!(e, PageError::NotFound));
}

// --- The comparison (stage 2).

async fn compared(s: &Site, pairs: &[(&str, &str)]) -> Value {
    let mut read = Read::begin(s.pool()).await.unwrap();
    compare_page(&mut read, asks(pairs)).await.unwrap()
}

fn titles(data: &Value) -> Vec<&str> {
    data["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn a_comparison_shows_what_each_licence_has_apart_from_the_others() {
    let s = finder_site().await;
    let data = compared(&s, &[("ids", "1,2")]).await;
    assert_eq!(data["enough"], json!(true));
    assert_eq!(titles(&data), ["1", "2"]);
    // Licence 1: seven working days, two requirements; both share «کارت ملی»,
    // so only its online inquiry is its own.
    assert_eq!(
        data["columns"][0],
        json!({"id": "1", "title": "پروانه کسب رستوران", "issuer": "اتحادیه صنفی", "days": 7,
               "validity": null, "receivers": "اشخاص حقیقی", "requirements": 2,
               "offline_checks": 0,
               "only_here": [{"kind": "inquiry", "kind_name": "استعلام",
                              "label": "استعلام پست", "offline": false}]})
    );
    // Licence 2: a condition and an offline inquiry of its own, in the order stored.
    assert_eq!(
        data["columns"][1]["only_here"],
        json!([
            {"kind": "condition", "kind_name": "شرط", "label": "حداقل سن ۱۸ سال", "offline": false},
            {"kind": "inquiry", "kind_name": "استعلام", "label": "استعلام اماکن", "offline": true}
        ])
    );
    assert_eq!(data["columns"][1]["days"], json!(44));
    assert_eq!(data["columns"][1]["offline_checks"], json!(1));
}

#[tokio::test]
async fn the_picks_come_from_the_address_in_either_form() {
    let s = finder_site().await;
    // The finder's ticked boxes, named by their place in the list; an unknown
    // id is skipped, a licence is taken once.
    let ticked = compared(&s, &[("c.1", "3"), ("c.2", "5"), ("c.3", "nowhere")]).await;
    assert_eq!(titles(&ticked), ["3", "5"]);
    assert_eq!(ticked["more"], json!(false));
    // The old site's list first, then the boxes; never more than three.
    let both = compared(&s, &[("ids", "2, 1,2,<x>"), ("c.1", "3"), ("c.2", "4")]).await;
    assert_eq!(titles(&both), ["2", "1", "3"]);
    assert_eq!(both["max"], json!(3));
    assert_eq!(both["more"], json!(true));
    // More than three boxes: the three highest in the list are kept (place 10
    // comes after place 2, not before), and the page is told that some were left.
    let many = compared(
        &s,
        &[("c.10", "1"), ("c.2", "5"), ("c.3", "3"), ("c.4", "4")],
    )
    .await;
    assert_eq!(titles(&many), ["5", "3", "4"]);
    assert_eq!(many["more"], json!(true));
}

#[tokio::test]
async fn fewer_than_two_licences_is_a_page_that_says_how_to_pick() {
    let s = finder_site().await;
    for pairs in [
        &[][..],
        &[("ids", "1")][..],
        &[("ids", "nowhere,also-nowhere")][..],
    ] {
        let data = compared(&s, pairs).await;
        assert_eq!(data["enough"], json!(false), "{pairs:?}");
    }
    // Rules and costs never count as a licence's own requirement.
    s.run(
        "licenses.import",
        json!({"licenses": [with("8", "مجوز هشت", json!({"items": [
            item("condition", 1, "* شرایط ابطال پروانه", None),
            {"kind": "cost", "seq": 1, "label": "هزینه صدور"}]}))]}),
    )
    .await
    .unwrap();
    let data = compared(&s, &[("ids", "8,3")]).await;
    assert_eq!(data["columns"][0]["only_here"], json!([]));
    assert_eq!(data["columns"][0]["requirements"], json!(0));
}

#[tokio::test]
async fn a_search_on_an_empty_store_finds_nothing_and_is_a_page() {
    let s = site_with(vec![]).await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let data = list_page(&mut read, asks(&[("q", "رستوران")]))
        .await
        .unwrap();
    assert_eq!(data["total"], json!(0));
}

#[tokio::test]
async fn a_sector_page_reads_its_numbers_from_the_store() {
    let cost = |seq: i64, amount: &str| json!({"kind": "cost", "seq": seq, "label": "هزینه صدور", "amount": amount});
    let s = site_with(vec![
        with(
            "1",
            "الف",
            json!({"sector": "food", "items": [cost(1, "1,000"), cost(2, "500"),
                                          item("document", 1, "کارت ملی", None)]}),
        ),
        with(
            "2",
            "ب",
            json!({"sector": "food", "items": [cost(1, "200")]}),
        ),
    ])
    .await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let data = sector_page(&mut read, by_slug("food")).await.unwrap();
    // Totals 1500 and 200: the upper middle is 1500.
    assert_eq!(
        data["fee"],
        json!({"median": 1500, "median_text": "۱٬۵۰۰", "licences": 2, "by_city": 0,
               "unreadable": 0})
    );
    // Licence 2 lists no requirement (a fee is not one): not known, not zero.
    assert_eq!(data["unknown_requirements"], 1);
    assert_eq!(data["fewest"].as_array().unwrap().len(), 1);
    assert_eq!(data["fewest"][0]["href"], "/licenses/1");
    assert_eq!(data["fewest"][0]["requirements"], 1);
    assert_eq!(data["fastest"], json!([]));
}

#[tokio::test]
async fn a_licence_with_no_sector_makes_no_sector_page() {
    let s = site_with(vec![
        with("1", "الف", json!({"sector": "food"})),
        with("2", "ب", json!({"sector": ""})),
    ])
    .await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let data = sectors_page(&mut read, PageInput::default()).await.unwrap();
    assert_eq!(data["total"], json!(1));
    let e = sector_page(&mut read, by_slug("")).await.unwrap_err();
    assert!(matches!(e, PageError::NotFound));
}
