//! `crm.demo_link.open`, whose deal is read with the SQL in `src/sql`: real
//! deals among many, and what a broken row does to it.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json, sqlx};
use karb_module_crm::Crm;

/// A deal of `business`, with a demo address when there is one: its id and tag.
async fn deal(s: &Site, business: &str, demo: Option<&str>) -> (String, String) {
    let data = json!({"business": business, "title": "سایت"});
    let id = s.create("crm_opportunity", data).await.unwrap();
    let Some(url) = demo else {
        return (id, String::new());
    };
    let input = json!({"opportunity": id, "demo_url": url});
    let out = s.run("crm.opportunity.attach_demo", input).await.unwrap();
    (id, out["tag"].as_str().unwrap().to_owned())
}

async fn open(s: &Site, tag: &str) -> Result<Value, CommandError> {
    let input = json!({"tag": tag, "record": true});
    s.run("crm.demo_link.open", input).await
}

/// Two deals with a demo among three without, each link to its own deal.
async fn site() -> (Site, Vec<(String, String)>) {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let business = json!({"name": "کلینیک"});
    let business = s.create("crm_business", business).await.unwrap();
    let mut deals = Vec::new();
    for demo in [
        None,
        Some("https://a.example.test/x"),
        None,
        Some("https://b.example.test/"),
        None,
    ] {
        deals.push(deal(&s, &business, demo).await);
    }
    (s, deals)
}

#[tokio::test]
async fn a_link_opens_its_own_deal_and_a_deal_without_one_has_none() {
    let (s, deals) = site().await;
    for (n, url) in [
        (1, "https://a.example.test/x"),
        (3, "https://b.example.test/"),
    ] {
        let (id, tag) = &deals[n];
        assert_eq!(open(&s, tag).await.unwrap()["demo_url"], url);
        let noted = s.list("crm_activity").await;
        let of_deal = |a: &&Value| {
            a["data"]["kind"] == "link_opened" && a["data"]["opportunity"] == id.as_str()
        };
        assert_eq!(noted.iter().filter(of_deal).count(), 1, "{url}");
    }
    // No tag, one of the right shape that nobody has, and one in capitals.
    let capitals = deals[1].1.to_uppercase();
    for tag in ["", "ffffffffffff", capitals.as_str()] {
        if tag == deals[1].1 {
            continue; // a tag of digits alone has no capitals
        }
        let out = open(&s, tag).await;
        assert!(
            matches!(out, Err(CommandError::EntityNotFound)),
            "{tag}: {out:?}"
        );
    }
}

#[tokio::test]
async fn a_broken_deal_is_refused_and_where_one_got_in_a_link_is_an_error() {
    let (s, deals) = site().await;
    let break_one = || {
        sqlx::query("UPDATE crm_crm_opportunity SET data = 'not json' WHERE id = ?")
            .bind(&deals[0].0)
            .execute(s.pool())
    };
    assert!(break_one().await.is_err(), "the indexes read into the row");
    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'index'
         AND tbl_name = 'crm_crm_opportunity' AND sql LIKE '%json_extract%'",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    assert!(!indexes.is_empty());
    for name in indexes {
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP INDEX {name}")))
            .execute(s.pool())
            .await
            .unwrap();
    }
    break_one().await.unwrap();
    for tag in [deals[3].1.as_str(), "ffffffffffff"] {
        let out = open(&s, tag).await;
        assert!(matches!(out, Err(CommandError::Other(_))), "{tag}: {out:?}");
    }
}
