use super::*;
use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{json, sqlx};
use karb_fleet_proto::{SiteStatus, StatusReport};

fn report(host: &str, sites: &[&str]) -> StatusReport {
    StatusReport {
        protocol: "v1".into(),
        agent_version: "0.1.0".into(),
        host_id: host.into(),
        generated_at: "2026-12-11T10:00:00Z".into(),
        disk_free_bytes: Some(1000),
        sites: sites
            .iter()
            .map(|s| SiteStatus {
                site: (*s).into(),
                domain: format!("{s}.example.ir"),
                unit: format!("karb@{s}"),
                version: Some("0.1.0".into()),
                ready: true,
                newest_backup_at: None,
            })
            .collect(),
        offsite: None,
    }
}

async fn store() -> (TestSite, SqliteFleetStore) {
    let site = TestSite::new(vec![Box::new(karb_module_crm::Crm), Box::new(Fleet)]).await;
    let s = SqliteFleetStore::new(site.pool().clone());
    (site, s)
}

#[tokio::test]
async fn entity_registers() {
    let site = TestSite::new(vec![Box::new(karb_module_crm::Crm), Box::new(Fleet)]).await;
    site.set_enabled("crm", true).await;
    site.set_enabled("fleet", true).await;
    let id = site
        .create(
            "fleet_customer_site",
            json!({"site_id": "s1", "host_id": "h1", "brand": "houshkar", "domain": "a.ir"}),
        )
        .await
        .unwrap();
    assert_eq!(
        site.get("fleet_customer_site", &id).await.unwrap()["data"]["brand"],
        "houshkar"
    );
    let s = serde_json::to_value(schemars::schema_for!(CustomerSite)).unwrap();
    assert_eq!(
        s["properties"]["brand"]["enum"],
        json!(["karbaft", "houshkar", "aiautobiz"])
    );
    assert_eq!(s["x-section"], "audience");
}

#[tokio::test]
async fn record_ok_then_latest() {
    let (_site, s) = store().await;
    s.record_ok("h2", "2026-12-11T10:00:00Z", &report("h2", &["x"]))
        .await
        .unwrap();
    s.record_ok("h1", "2026-12-11T10:00:01Z", &report("h1", &["y"]))
        .await
        .unwrap();
    let rows = s.latest().await.unwrap();
    assert_eq!(
        rows.iter().map(|r| r.host_id.as_str()).collect::<Vec<_>>(),
        ["h1", "h2"]
    );
    assert!(rows[0].ok && rows[0].error.is_none());
    assert_eq!(rows[0].report.as_ref().unwrap().sites[0].site, "y");
    assert_eq!(rows[0].last_ok_at.as_deref(), Some("2026-12-11T10:00:01Z"));
}

#[tokio::test]
async fn report_replaces_previous_sites() {
    let (_site, s) = store().await;
    s.record_ok("h1", "t1", &report("h1", &["x", "y"]))
        .await
        .unwrap();
    s.record_ok("h1", "t2", &report("h1", &["x"]))
        .await
        .unwrap();
    let rows = s.latest().await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].report.as_ref().unwrap().sites.len(), 1);
    assert_eq!(rows[0].received_at, "t2");
}

#[tokio::test]
async fn record_err_keeps_last_ok() {
    let (_site, s) = store().await;
    s.record_ok("h1", "t1", &report("h1", &["x"]))
        .await
        .unwrap();
    s.record_err("h1", "t2", "timeout").await.unwrap();
    let r = &s.latest().await.unwrap()[0];
    assert!(!r.ok);
    assert_eq!(r.error.as_deref(), Some("timeout"));
    assert_eq!(r.received_at, "t2");
    assert_eq!(r.report.as_ref().unwrap().sites[0].site, "x");
    assert_eq!(r.last_ok_at.as_deref(), Some("t1"));
}

#[tokio::test]
async fn err_before_any_ok_and_unparseable_report() {
    let (site, s) = store().await;
    s.record_err("h1", "t1", "down").await.unwrap();
    let r = &s.latest().await.unwrap()[0];
    assert!(!r.ok && r.report.is_none() && r.last_ok_at.is_none());
    sqlx::query("INSERT INTO fleet_host_report (host_id, received_at, ok, report_json) VALUES ('h0','t',1,'{bad')")
        .execute(site.pool())
        .await
        .unwrap();
    let rows = s.latest().await.unwrap();
    assert_eq!(rows[0].host_id, "h0");
    assert!(rows[0].report.is_none());
    assert!(rows[0].error.as_deref().unwrap().contains("unreadable"));
}
