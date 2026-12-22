use super::*;
use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{CommandError, json, sqlx};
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

// ------------------------------------------------------------ site requests

async fn requests_site() -> TestSite {
    let site = TestSite::new(vec![Box::new(karb_module_crm::Crm), Box::new(Fleet)]).await;
    site.set_enabled("fleet", true).await;
    site
}

/// Someone who may ask for a site but not accept one (self-serve).
fn requester() -> karb_core::sdk::Actor {
    karb_core::sdk::Actor {
        sub: "asker".into(),
        username: "asker".into(),
        perms: vec!["fleet:request".into()],
        kind: karb_core::sdk::ActorKind::Human,
    }
}

#[tokio::test]
async fn the_operator_is_not_throttled_by_phone() {
    // #373: the operator makes demos with their own number.
    let site = requests_site().await;
    site.run("fleet.site.request", ask("demo-one", "09121234567"))
        .await
        .unwrap();
    site.run("fleet.site.request", ask("demo-two", "09121234567"))
        .await
        .unwrap();
    assert_eq!(site.list("fleet_site_request").await.len(), 2);
}

fn ask(site: &str, phone: &str) -> serde_json::Value {
    json!({"site": site, "pack": "professional", "business_name": "کلینیک «لبخند» $(x)",
           "city": "شیراز", "phone": phone, "consent": true, "host_id": "arvan-box"})
}

#[tokio::test]
async fn request_records_a_requested_row() {
    let site = requests_site().await;
    let out = site
        .run("fleet.site.request", ask("demo-one", "09121234567"))
        .await
        .unwrap();
    let row = site
        .get("fleet_site_request", out["id"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(row["data"]["state"], "requested");
    assert_eq!(row["data"]["business_name"], "کلینیک «لبخند» $(x)");
    assert!(row["data"]["job_id"].is_null());
}

#[tokio::test]
async fn second_request_same_phone_within_24h_is_refused() {
    let site = requests_site().await;
    let asker = requester();
    site.run_as(&asker, "fleet.site.request", ask("demo-one", "09121234567"))
        .await
        .unwrap();
    // The same number written another way is the same person.
    let e = site
        .run_as(
            &asker,
            "fleet.site.request",
            ask("demo-two", "+989121234567"),
        )
        .await
        .unwrap_err();
    match e {
        CommandError::Invalid(f) => assert_eq!(f.codes["/phone"], "throttle", "{f:?}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(site.list("fleet_site_request").await.len(), 1);
    // Another number is fine; a day later the same number is too.
    site.run_as(&asker, "fleet.site.request", ask("demo-two", "09129999999"))
        .await
        .unwrap();
    sqlx::query("UPDATE fleet_fleet_site_request SET created_at = '2026-01-01T00:00:00.000Z'")
        .execute(site.pool())
        .await
        .unwrap();
    site.run_as(
        &asker,
        "fleet.site.request",
        ask("demo-three", "09121234567"),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn request_without_consent_is_refused() {
    let site = requests_site().await;
    let mut input = ask("demo-one", "09121234567");
    input["consent"] = json!(false);
    let e = site.run("fleet.site.request", input).await.unwrap_err();
    assert!(matches!(e, CommandError::Invalid(_)), "{e:?}");
    // The generated create holds the same rule.
    let mut data = ask("demo-one", "09121234567");
    data["consent"] = json!(false);
    assert!(site.create("fleet_site_request", data).await.is_err());
    assert!(site.list("fleet_site_request").await.is_empty());
}

#[tokio::test]
async fn request_refuses_bad_names_and_multi_line_text() {
    let site = requests_site().await;
    for (field, value) in [
        ("site", json!("ab")),
        ("site", json!("../x")),
        ("pack", json!("Pro")),
        ("release", json!("../stable")),
        ("business_name", json!("خط اول\nخط دوم")),
        ("city", json!("ش".repeat(101))),
    ] {
        let mut input = ask("demo-one", "09121234567");
        input[field] = value;
        let e = site.run("fleet.site.request", input).await.unwrap_err();
        assert!(matches!(e, CommandError::Invalid(_)), "{field}: {e:?}");
    }
}

#[tokio::test]
async fn a_site_name_in_use_is_refused() {
    let site = requests_site().await;
    site.run("fleet.site.request", ask("demo-one", "09121234567"))
        .await
        .unwrap();
    let e = site
        .run("fleet.site.request", ask("demo-one", "09129999999"))
        .await
        .unwrap_err();
    match e {
        CommandError::Invalid(f) => assert_eq!(f.codes["/site"], "taken", "{f:?}"),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn accept_sets_one_job_id() {
    let site = requests_site().await;
    let id = site
        .run("fleet.site.request", ask("demo-one", "09121234567"))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let first = site
        .run("fleet.site.accept", json!({"id": id}))
        .await
        .unwrap();
    let job = first["job_id"].as_str().unwrap().to_owned();
    assert!(karb_fleet_proto::valid_job_id(&job), "{job}");
    // A repeated accept (a double tap) is the same job.
    let again = site
        .run("fleet.site.accept", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(again["job_id"], job.as_str());
    let row = site.get("fleet_site_request", &id).await.unwrap();
    assert_eq!(row["data"]["state"], "accepted");
    assert_eq!(row["data"]["job_id"], job.as_str());
    assert_eq!(row["version"], 2, "the second accept wrote nothing");
}

#[tokio::test]
async fn accept_is_the_owners_and_an_agent_must_ask() {
    let site = requests_site().await;
    let id = site
        .run("fleet.site.request", ask("demo-one", "09121234567"))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let e = site
        .run_as(&site.agent(), "fleet.site.accept", json!({"id": id}))
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::NeedsApproval), "{e:?}");
    let e = site
        .run_as(&site.visitor(), "fleet.site.accept", json!({"id": id}))
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Forbidden { .. }), "{e:?}");
    let cmds = site.commands();
    for (name, perm) in [
        ("fleet.site.request", "fleet:request"),
        ("fleet.site.accept", "fleet:accept"),
        ("fleet.site.suspend", "fleet:lifecycle"),
        ("fleet.site.relink", "fleet:lifecycle"),
        ("fleet.site.resume", "fleet:lifecycle"),
    ] {
        let c = cmds
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == name)
            .unwrap_or_else(|| panic!("{name} registered"));
        assert_eq!(c["permission"], perm);
        assert_eq!(c["autonomy"], "ask");
    }
    assert_eq!(
        site.get("fleet_site_request", &id).await.unwrap()["data"]["state"],
        "requested"
    );
}

#[tokio::test]
async fn suspend_and_resume_follow_the_states() {
    let site = requests_site().await;
    let id = site
        .run("fleet.site.request", ask("demo-one", "09121234567"))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    // Not built yet: nothing to suspend or resume.
    for cmd in ["fleet.site.suspend", "fleet.site.resume"] {
        let e = site.run(cmd, json!({"id": id})).await.unwrap_err();
        assert!(matches!(e, CommandError::Invalid(_)), "{cmd}: {e:?}");
    }
    let accept = site
        .run("fleet.site.accept", json!({"id": id}))
        .await
        .unwrap();
    // The follower marks it ready (here by hand).
    let row = site.get("fleet_site_request", &id).await.unwrap();
    let mut data = row["data"].clone();
    data["state"] = json!("ready");
    site.run(
        "fleet_site_request.update",
        json!({"id": id, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();

    let s = site
        .run("fleet.site.suspend", json!({"id": id}))
        .await
        .unwrap();
    assert_ne!(s["job_id"], accept["job_id"], "a new job for a new verb");
    let row = site.get("fleet_site_request", &id).await.unwrap();
    assert_eq!(row["data"]["state"], "suspending");
    let e = site
        .run("fleet.site.resume", json!({"id": id}))
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Invalid(_)), "{e:?}");
    let again = site
        .run("fleet.site.suspend", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(again["job_id"], s["job_id"]);
}

/// #355: a new link only for `link_failed`, three times a day, and the
/// number can be corrected with it.
#[tokio::test]
async fn relink_acts_only_on_link_failed_and_is_limited() {
    let site = requests_site().await;
    let id = site
        .run("fleet.site.request", ask("demo-one", "09121234567"))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let e = site
        .run("fleet.site.relink", json!({"id": id}))
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Invalid(_)), "{e:?}");

    let set_state = async |state: &str| {
        let row = site.get("fleet_site_request", &id).await.unwrap();
        let mut data = row["data"].clone();
        data["state"] = json!(state);
        site.run(
            "fleet_site_request.update",
            json!({"id": id, "data": data, "version": row["version"]}),
        )
        .await
        .unwrap();
    };
    set_state("ready").await;
    let e = site
        .run("fleet.site.relink", json!({"id": id}))
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Invalid(_)), "ready: {e:?}");

    set_state("link_failed").await;
    let first = site
        .run(
            "fleet.site.relink",
            json!({"id": id, "phone": "09351112233"}),
        )
        .await
        .unwrap();
    let row = site.get("fleet_site_request", &id).await.unwrap();
    assert_eq!(row["data"]["state"], "relinking");
    assert_eq!(row["data"]["job_id"], first["job_id"]);
    assert!(
        row["data"]["phone"]
            .as_str()
            .unwrap()
            .ends_with("9351112233"),
        "{}",
        row["data"]["phone"]
    );
    // A double tap is one job and one count.
    let again = site
        .run("fleet.site.relink", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(again["job_id"], first["job_id"]);

    for _ in 1..crate::RELINKS_PER_DAY {
        set_state("link_failed").await;
        site.run("fleet.site.relink", json!({"id": id}))
            .await
            .unwrap();
    }
    set_state("link_failed").await;
    let e = site
        .run("fleet.site.relink", json!({"id": id}))
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Invalid(_)), "fourth: {e:?}");
    let row = site.get("fleet_site_request", &id).await.unwrap();
    assert_eq!(
        row["data"]["state"], "link_failed",
        "the refusal changed nothing"
    );
}

#[tokio::test]
async fn site_request_is_personal_data() {
    use karb_core::sdk::Entity;
    assert!(SiteRequest::RETENTION_DAYS.is_some());
    for personal in ["phone", "business_name", "city"] {
        assert!(!SiteRequest::AUDIT_VALUES.contains(&personal), "{personal}");
    }
    let site = requests_site().await;
    let names: Vec<String> = site
        .commands()
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect();
    assert!(names.contains(&"fleet_site_request.erase".to_owned()));
    let id = site
        .run("fleet.site.request", ask("demo-one", "09121234567"))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let log: Vec<(Option<String>,)> =
        sqlx::query_as("SELECT after FROM event_log WHERE entity_id = ?")
            .bind(&id)
            .fetch_all(site.pool())
            .await
            .unwrap();
    for (after,) in log {
        let after = after.unwrap_or_default();
        assert!(
            !after.contains("0912") && !after.contains("لبخند"),
            "{after}"
        );
    }
}
