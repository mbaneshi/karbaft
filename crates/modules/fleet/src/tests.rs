use super::*;
use crate::usage::{day_of_host, month};
use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{CommandError, json, sqlx};
use karb_fleet_proto::{SiteStatus, SiteUsage, StatusReport};

fn report(host: &str, sites: &[&str]) -> StatusReport {
    StatusReport {
        protocol: "v1".into(),
        agent_version: "0.1.0".into(),
        host_id: host.into(),
        generated_at: "2026-12-11T10:00:00Z".into(),
        disk_free_bytes: Some(1000),
        disk_total_bytes: None,
        public_ipv4: None,
        sites: sites
            .iter()
            .map(|s| SiteStatus {
                site: (*s).into(),
                domain: format!("{s}.example.ir"),
                unit: format!("karb@{s}"),
                version: Some("0.1.0".into()),
                ready: true,
                newest_backup_at: None,
                care: None,
                usage: None,
            })
            .collect(),
        offsite: None,
    }
}

/// Writes as the program does, by the module's own command.
struct Kept(std::sync::Arc<TestSite>);

impl Kept {
    async fn keep(&self, input: serde_json::Value) -> Result<(), karb_core::sdk::CommandError> {
        let program = karb_core::sdk::Actor::job(&[crate::KEEP_PERMISSION]);
        self.0.run_as(&program, "fleet.report.keep", input).await?;
        Ok(())
    }

    async fn record_ok(
        &self,
        host: &str,
        at: &str,
        report: &StatusReport,
    ) -> Result<(), karb_core::sdk::CommandError> {
        self.keep(json!({"host": host, "at": at, "report": report}))
            .await
    }

    async fn record_err(
        &self,
        host: &str,
        at: &str,
        error: &str,
    ) -> Result<(), karb_core::sdk::CommandError> {
        self.keep(json!({"host": host, "at": at, "error": error}))
            .await
    }

    async fn latest(&self) -> karb_core::sdk::anyhow::Result<Vec<crate::HostRow>> {
        SqliteFleetStore::new(self.0.pool().clone()).latest().await
    }
}

async fn store() -> (std::sync::Arc<TestSite>, Kept) {
    let site = TestSite::new(vec![
        Box::new(karb_module_crm::Crm),
        Box::new(Fleet::default()),
    ])
    .await;
    site.set_enabled("fleet", true).await;
    let site = std::sync::Arc::new(site);
    (site.clone(), Kept(site))
}

#[tokio::test]
async fn entity_registers() {
    let site = TestSite::new(vec![
        Box::new(karb_module_crm::Crm),
        Box::new(Fleet::default()),
    ])
    .await;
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
async fn a_domains_last_day_is_a_day_of_the_calendar_or_nothing() {
    let site = TestSite::new(vec![
        Box::new(karb_module_crm::Crm),
        Box::new(Fleet::default()),
    ])
    .await;
    site.set_enabled("crm", true).await;
    site.set_enabled("fleet", true).await;
    let body = |day: serde_json::Value| json!({"site_id": "s1", "host_id": "h1", "domain": "a.ir", "domain_expires_on": day});
    for bad in ["2027-02-30", "2027-2-3", "soon"] {
        assert!(
            site.create("fleet_customer_site", body(json!(bad)))
                .await
                .is_err(),
            "{bad}"
        );
    }
    let id = site
        .create("fleet_customer_site", body(json!("2027-03-01")))
        .await
        .unwrap();
    assert_eq!(
        site.get("fleet_customer_site", &id).await.unwrap()["data"]["domain_expires_on"],
        "2027-03-01"
    );
    // Not known is left empty.
    site.create("fleet_customer_site", body(serde_json::Value::Null))
        .await
        .unwrap();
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
    s.record_ok("h1", "2026-12-11T10:00:00Z", &report("h1", &["x", "y"]))
        .await
        .unwrap();
    s.record_ok("h1", "2026-12-11T10:00:01Z", &report("h1", &["x"]))
        .await
        .unwrap();
    let rows = s.latest().await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].report.as_ref().unwrap().sites.len(), 1);
    assert_eq!(rows[0].received_at, "2026-12-11T10:00:01Z");
}

#[tokio::test]
async fn record_err_keeps_last_ok() {
    let (_site, s) = store().await;
    s.record_ok("h1", "2026-12-11T10:00:00Z", &report("h1", &["x"]))
        .await
        .unwrap();
    s.record_err("h1", "2026-12-11T10:00:01Z", "timeout")
        .await
        .unwrap();
    let r = &s.latest().await.unwrap()[0];
    assert!(!r.ok);
    assert_eq!(r.error.as_deref(), Some("timeout"));
    assert_eq!(r.received_at, "2026-12-11T10:00:01Z");
    assert_eq!(r.report.as_ref().unwrap().sites[0].site, "x");
    assert_eq!(r.last_ok_at.as_deref(), Some("2026-12-11T10:00:00Z"));
}

#[tokio::test]
async fn err_before_any_ok_and_unparseable_report() {
    let (site, s) = store().await;
    s.record_err("h1", "2026-12-11T10:00:00Z", "down")
        .await
        .unwrap();
    let r = &s.latest().await.unwrap()[0];
    assert!(!r.ok && r.report.is_none() && r.last_ok_at.is_none());
    sqlx::query("INSERT INTO fleet_host_report (host_id, received_at, ok, report_json) VALUES ('h0','2026-12-11T10:00:00Z',1,'{bad')")
        .execute(site.pool())
        .await
        .unwrap();
    let rows = s.latest().await.unwrap();
    assert_eq!(rows[0].host_id, "h0");
    assert!(rows[0].report.is_none());
    assert!(rows[0].error.as_deref().unwrap().contains("unreadable"));
}

#[tokio::test]
async fn only_the_program_keeps_a_report() {
    let (site, s) = store().await;
    let input = json!({"host": "h1", "at": "2026-12-11T10:00:00Z", "error": "down"});
    for actor in [site.owner().clone(), site.agent()] {
        let refused = site
            .run_as(&actor, "fleet.report.keep", input.clone())
            .await;
        assert!(refused.is_err(), "{:?}", actor.kind);
    }
    assert!(s.latest().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_report_over_the_size_limit_is_refused_whole() {
    let (_site, s) = store().await;
    let big = "x".repeat(crate::REPORT_MAX);
    let out = s
        .record_ok("h1", "2026-12-11T10:00:00Z", &report("h1", &[&big]))
        .await;
    assert!(out.is_err());
    assert!(s.latest().await.unwrap().is_empty());
}

// ------------------------------------------------------------ site requests

async fn requests_site() -> TestSite {
    let site = TestSite::new(vec![
        Box::new(karb_module_crm::Crm),
        Box::new(Fleet::default()),
    ])
    .await;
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
async fn request_keeps_the_details_and_the_look() {
    let site = requests_site().await;
    let mut input = ask("demo-one", "09121234567");
    input["pack"] = json!("dental");
    for (k, v) in [
        ("public_phone", "۰۲۱ 0000 0000"),
        ("public_mobile", "0900 000 0000"),
        ("address", "خیابان نمونه، پلاک ۱"),
        ("map_link", "https://example.com/map?q=1"),
        ("instagram", "@example_page"),
        ("hours", " شنبه تا چهارشنبه ۹ تا ۱۷ "),
        ("tagline", "   "),
        ("look", "calm"),
    ] {
        input[k] = json!(v);
    }
    input["sample_data"] = json!(true);
    input["purpose"] = json!("sample");
    input["primary_color"] = json!("#112233");
    let out = site.run("fleet.site.request", input).await.unwrap();
    let row = site
        .get("fleet_site_request", out["id"].as_str().unwrap())
        .await
        .unwrap();
    let d = &row["data"];
    // The owner's own mobile and the public numbers are three fields.
    assert_eq!(d["phone"], "09121234567");
    assert_eq!(d["public_phone"], "۰۲۱ 0000 0000");
    assert_eq!(d["public_mobile"], "0900 000 0000");
    assert_eq!(d["hours"], "شنبه تا چهارشنبه ۹ تا ۱۷", "trimmed");
    assert!(d["tagline"].is_null(), "a blank is none");
    assert_eq!(d["look"], "calm");
    assert_eq!(d["sample_data"], true);
    assert_eq!(d["primary_color"], "#112233");
    assert!(d["accent_color"].is_null());
    let req: SiteRequest = serde_json::from_value(d.clone()).unwrap();
    assert_eq!(
        req.details().pairs().map(|(k, _)| k).collect::<Vec<_>>(),
        [
            "phone",
            "mobile",
            "address",
            "map_link",
            "instagram",
            "hours"
        ]
    );
    // A request stored before these fields still reads, with none of them.
    let old: SiteRequest = serde_json::from_value(json!({
        "site": "old-one", "pack": "dental", "business_name": "x", "city": "y",
        "phone": "09121234567", "consent": true, "host_id": "arvan-box"
    }))
    .unwrap();
    assert!(old.details().is_empty() && old.look.is_none());
}

#[tokio::test]
async fn request_refuses_a_bad_detail_and_a_look_the_pack_does_not_have() {
    let site = requests_site().await;
    for (pack, field, value) in [
        ("dental", "public_phone", json!("call me")),
        ("dental", "public_mobile", json!("0900\t0000000")),
        ("dental", "address", json!("ش".repeat(201))),
        ("dental", "address", json!("خط اول\nخط دوم")),
        ("dental", "map_link", json!("http://example.com/map")),
        ("dental", "instagram", json!("two words")),
        ("dental", "hours", json!("ش".repeat(81))),
        ("dental", "tagline", json!("ش".repeat(101))),
        // A look of another pack, of no pack, and not an id at all.
        ("dental", "look", json!("blueprint")),
        ("professional", "look", json!("calm")),
        ("dental", "look", json!("Calm one")),
    ] {
        let mut input = ask("demo-one", "09121234567");
        input["pack"] = json!(pack);
        input[field] = value;
        let e = site.run("fleet.site.request", input).await.unwrap_err();
        let CommandError::Invalid(errors) = &e else {
            panic!("{field}: {e:?}")
        };
        // Over-long text is caught by the schema, the rest by the entity's
        // own check; either way the error names the field.
        let shown = format!("{errors:?}");
        assert!(
            shown.contains(&format!("/{field}\"")),
            "{pack} {field}: {shown}"
        );
    }
    assert!(
        site.list("fleet_site_request").await.is_empty(),
        "nothing was recorded"
    );
    // `default` is the pack as written, on any pack; a pack this table does
    // not know is left to its host.
    for (name, pack, look) in [
        ("demo-one", "professional", "default"),
        ("demo-two", "their-own", "bold"),
    ] {
        let mut input = ask(name, "09121234567");
        input["pack"] = json!(pack);
        input["look"] = json!(look);
        site.run("fleet.site.request", input).await.unwrap();
    }
}

#[test]
fn the_look_table_is_what_the_packs_offer() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
    let mut found: Vec<(String, Vec<String>)> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| {
            let e = e.unwrap();
            let text = std::fs::read_to_string(e.path().join("pack.json")).ok()?;
            let pack: serde_json::Value = serde_json::from_str(&text).unwrap();
            let looks = pack["directions"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|d| d["id"].as_str().unwrap().to_owned())
                        .collect()
                })
                .unwrap_or_default();
            Some((e.file_name().into_string().unwrap(), looks))
        })
        .collect();
    found.sort();
    let table: Vec<(String, Vec<String>)> = crate::PACK_LOOKS
        .iter()
        .map(|(p, l)| ((*p).to_owned(), l.iter().map(|x| (*x).to_owned()).collect()))
        .collect();
    assert_eq!(
        table, found,
        "update PACK_LOOKS (and the form's LOOKS) from packs/"
    );
    for (_, looks) in &found {
        assert!(looks.iter().all(|l| karb_fleet_proto::valid_look(l)));
    }
}

#[tokio::test]
async fn one_lead_makes_one_request() {
    let site = requests_site().await;
    let from_lead = |name: &str, phone: &str| {
        let mut data = ask(name, phone);
        data["lead_id"] = json!("lead-1");
        data
    };
    let asker = requester();
    let run = async |data| site.run_as(&asker, "fleet.site.request", data).await;
    let first = run(from_lead("from-lead", "09121111111")).await.unwrap();
    // A second press, under any name, is refused while the first one stands.
    let err = run(from_lead("from-lead-2", "09122222222"))
        .await
        .unwrap_err();
    assert!(format!("{err:?}").contains("lead_used"), "{err:?}");
    // One that can still be sent again holds the lead; one that cannot does not.
    let set = async |step: &str| {
        sqlx::query("UPDATE fleet_fleet_site_request SET data = json_set(data, '$.state', 'failed', '$.failed_step', ?) WHERE id = ?")
            .bind(step)
            .bind(first["id"].as_str().unwrap())
            .execute(site.pool())
            .await
            .unwrap();
    };
    set("pack_applied").await;
    assert!(run(from_lead("from-lead-3", "09123333333")).await.is_err());
    set("name_taken").await;
    run(from_lead("from-lead-4", "09124444444")).await.unwrap();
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
        ("fleet.site.retry", "fleet:accept"),
        ("fleet.site.suspend", "fleet:lifecycle"),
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

#[tokio::test]
async fn sample_data_is_refused_unless_the_site_is_a_sample() {
    let site = requests_site().await;
    for (name, purpose) in [("real-one", json!("client")), ("unsaid-one", json!(null))] {
        let mut input = ask(name, "09120000001");
        input["sample_data"] = json!(true);
        input["purpose"] = purpose;
        let e = site.run("fleet.site.request", input).await.unwrap_err();
        assert!(matches!(e, CommandError::Invalid(_)), "{name}: {e:?}");
    }
    let mut input = ask("show-one", "09120000002");
    input["sample_data"] = json!(true);
    input["purpose"] = json!("sample");
    site.run("fleet.site.request", input).await.unwrap();
}

#[tokio::test]
async fn the_showcase_pack_is_only_for_a_sample_with_its_data() {
    let site = requests_site().await;
    let showcase = |name: &str, purpose: &str, data: bool| {
        let mut input = ask(name, "09120000001");
        input["pack"] = json!("showcase");
        input["purpose"] = json!(purpose);
        input["sample_data"] = json!(data);
        input
    };
    for (name, purpose, data) in [("real-one", "client", false), ("bare-one", "sample", false)] {
        let e = site
            .run("fleet.site.request", showcase(name, purpose, data))
            .await
            .unwrap_err();
        assert!(matches!(e, CommandError::Invalid(_)), "{name}: {e:?}");
    }
    site.run("fleet.site.request", showcase("show-one", "sample", true))
        .await
        .unwrap();
}

#[tokio::test]
async fn what_a_request_is_for_is_fixed_once_it_has_a_job() {
    let site = requests_site().await;
    let mut input = ask("real-one", "09120000001");
    input["purpose"] = json!("client");
    let id = site.run("fleet.site.request", input).await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let change = async |edit: fn(&mut Value)| {
        let row = site.get("fleet_site_request", &id).await.unwrap();
        let mut data = row["data"].clone();
        edit(&mut data);
        site.run(
            "fleet_site_request.update",
            json!({"id": id, "data": data, "version": row["version"]}),
        )
        .await
    };
    // Before there is a job it can still be corrected.
    change(|d| d["purpose"] = json!("sample")).await.unwrap();
    change(|d| d["purpose"] = json!("client")).await.unwrap();
    site.run("fleet.site.accept", json!({"id": id}))
        .await
        .unwrap();
    assert!(change(|d| d["purpose"] = json!("sample")).await.is_err());
    // Nor by taking the job away first.
    assert!(change(|d| d["job_id"] = Value::Null).await.is_err());
    let row = site.get("fleet_site_request", &id).await.unwrap();
    assert_eq!(row["data"]["purpose"], "client");
    change(|d| d["city"] = json!("تبریز")).await.unwrap();
}

/// A failed request as the follower leaves it.
async fn failed_at(site: &TestSite, name: &str, phone: &str, step: &str) -> String {
    let id = site
        .run("fleet.site.request", ask(name, phone))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let row = site.get("fleet_site_request", &id).await.unwrap();
    let mut data = row["data"].clone();
    data["state"] = json!("failed");
    data["failed_step"] = json!(step);
    site.run(
        "fleet_site_request.update",
        json!({"id": id, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
    id
}

#[tokio::test]
async fn a_request_no_host_took_is_tried_again_once() {
    let site = requests_site().await;
    for (n, step) in ["host_old", "refused", "host"].into_iter().enumerate() {
        let id = failed_at(
            &site,
            &format!("demo-{n}-x"),
            &format!("0912000000{n}"),
            step,
        )
        .await;
        let first = site
            .run("fleet.site.retry", json!({"id": id}))
            .await
            .unwrap();
        // A double tap is the same job.
        let again = site
            .run("fleet.site.retry", json!({"id": id}))
            .await
            .unwrap();
        assert_eq!(first["job_id"], again["job_id"], "{step}");
        let row = site.get("fleet_site_request", &id).await.unwrap();
        assert_eq!(row["data"]["state"], "accepted", "{step}");
        assert!(row["data"]["failed_step"].is_null(), "{step}");
    }
}

#[tokio::test]
async fn a_request_that_ran_on_a_host_is_not_tried_again() {
    let site = requests_site().await;
    for (n, step) in ["name_taken", "suspended", "refused_later"]
        .into_iter()
        .enumerate()
    {
        let id = failed_at(
            &site,
            &format!("demo-{n}-x"),
            &format!("0912000000{n}"),
            step,
        )
        .await;
        let e = site
            .run("fleet.site.retry", json!({"id": id}))
            .await
            .unwrap_err();
        assert!(matches!(e, CommandError::Invalid(_)), "{step}: {e:?}");
    }
}

#[tokio::test]
async fn retry_is_refused_when_the_name_was_asked_for_again_and_for_an_agent() {
    let site = requests_site().await;
    let id = failed_at(&site, "demo-one", "09120000001", "refused").await;
    let e = site
        .run_as(&site.agent(), "fleet.site.retry", json!({"id": id}))
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::NeedsApproval), "{e:?}");
    site.run("fleet.site.request", ask("demo-one", "09120000002"))
        .await
        .unwrap();
    let e = site
        .run("fleet.site.retry", json!({"id": id}))
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Invalid(_)), "{e:?}");
}

#[tokio::test]
async fn trying_again_keeps_the_job_number_only_where_the_host_may_not_have_run_it() {
    let site = requests_site().await;
    for (n, step) in crate::RETRYABLE_STEPS.iter().enumerate() {
        let id = failed_at(
            &site,
            &format!("demo-{n}-x"),
            &format!("091200001{n:02}"),
            step,
        )
        .await;
        let row = site.get("fleet_site_request", &id).await.unwrap();
        let mut data = row["data"].clone();
        data["job_id"] = json!("0".repeat(32));
        data["job_step"] = json!("provisioned");
        data["link_sent"] = json!(true);
        site.run(
            "fleet_site_request.update",
            json!({"id": id, "data": data, "version": row["version"]}),
        )
        .await
        .unwrap();
        let job = site
            .run("fleet.site.retry", json!({"id": id}))
            .await
            .unwrap();
        let kept = job["job_id"] == json!("0".repeat(32));
        assert_eq!(kept, crate::NEVER_RAN_STEPS.contains(step), "{step}");
        let row = site.get("fleet_site_request", &id).await.unwrap();
        assert!(row["data"]["job_step"].is_null(), "{step}");
        assert_eq!(row["data"]["link_sent"], false, "{step}");
        assert!(row["data"]["since"].is_string(), "{step}");
    }
}

fn used(u: SiteUsage) -> StatusReport {
    let mut r = report("h1", &["x"]);
    r.sites[0].usage = Some(u);
    r
}

fn counters(run: &str, cpu: u64, slowed: u64, restarts: u64) -> SiteUsage {
    SiteUsage {
        run: Some(run.into()),
        cpu_nsec: Some(cpu),
        memory_slowed: Some(slowed),
        restarts: Some(restarts),
        memory_bytes: Some(10),
        ..Default::default()
    }
}

#[tokio::test]
async fn a_day_holds_what_the_counters_grew_by_and_a_reset_is_not_counted_twice() {
    let (site, s) = store().await;
    for (at, u) in [
        // The first report counts nothing: its totals are older than today.
        ("2026-12-11T06:00:00.000Z", counters("a", 1000, 5, 0)),
        ("2026-12-11T07:00:00.000Z", counters("a", 1500, 7, 0)),
        // A new run (restart, upgrade, reboot): its counters are all today's.
        ("2026-12-11T08:00:00.000Z", counters("b", 200, 1, 1)),
        ("2026-12-11T09:00:00.000Z", counters("b", 300, 1, 1)),
    ] {
        s.record_ok("h1", at, &used(u)).await.unwrap();
    }
    let days = month(&mut site.read_as("fleet").await, "h1", "x")
        .await
        .unwrap();
    assert_eq!(days.len(), 1);
    let d = &days[0];
    assert_eq!(d.cpu_used_nsec, 500 + 200 + 100);
    assert_eq!(d.slowed, 2 + 1);
    assert_eq!(d.restarts, 1);
    assert_eq!(d.warnings(), ["memory_slowed", "restarts"]);
}

#[tokio::test]
async fn days_are_tehran_days_and_disk_not_read_keeps_the_last_reading() {
    let (site, s) = store().await;
    let mut first = counters("a", 100, 0, 0);
    first.data_bytes = Some(4096);
    s.record_ok("h1", "2026-12-11T19:00:00.000Z", &used(first))
        .await
        .unwrap();
    s.record_ok(
        "h1",
        "2026-12-11T20:00:00.000Z",
        &used(counters("a", 150, 0, 0)),
    )
    .await
    .unwrap();
    // 20:40 UTC is past midnight in Tehran.
    s.record_ok(
        "h1",
        "2026-12-11T20:40:00.000Z",
        &used(counters("a", 180, 0, 0)),
    )
    .await
    .unwrap();
    let days = month(&mut site.read_as("fleet").await, "h1", "x")
        .await
        .unwrap();
    let seen: Vec<_> = days
        .iter()
        .map(|d| (d.day.as_str(), d.cpu_used_nsec, d.data_bytes))
        .collect();
    assert_eq!(
        seen,
        [("2026-12-12", 30, None), ("2026-12-11", 50, Some(4096))]
    );
}

#[tokio::test]
async fn an_old_host_gets_no_line() {
    let (site, s) = store().await;
    s.record_ok("h1", "2026-12-11T06:00:00.000Z", &report("h1", &["x"]))
        .await
        .unwrap();
    assert!(
        month(&mut site.read_as("fleet").await, "h1", "x")
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        day_of_host(&mut site.read_as("fleet").await, "h1", "2026-12-11")
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn a_line_is_deleted_after_its_keep_time() {
    let (site, s) = store().await;
    for at in [
        "2026-01-01T06:00:00.000Z",
        "2027-02-05T06:00:00.000Z",
        "2027-02-06T06:00:00.000Z",
    ] {
        s.record_ok("h1", at, &used(counters("a", 1, 0, 0)))
            .await
            .unwrap();
    }
    // 2026-01-01 is 400 days before 2027-02-05, and 401 before the 6th.
    let days: Vec<_> = month(&mut site.read_as("fleet").await, "h1", "x")
        .await
        .unwrap()
        .into_iter()
        .map(|d| d.day)
        .collect();
    assert_eq!(days, ["2027-02-06", "2027-02-05"]);
}

#[test]
fn near_the_limit() {
    let d = SiteDay {
        memory_peak_bytes: Some(64),
        memory_high_bytes: Some(64),
        cpu_quota_percent: Some(50),
        cpu_used_nsec: 34_560_000_000_000,
        ..Default::default()
    };
    assert_eq!(d.warnings(), ["memory_peak", "cpu"]);
    let quiet = SiteDay {
        cpu_used_nsec: 34_559_999_999_999,
        memory_peak_bytes: Some(63),
        ..d
    };
    assert!(quiet.warnings().is_empty());
}

#[tokio::test]
async fn a_site_the_table_would_refuse_is_left_out_alone() {
    let (site, s) = store().await;
    let long_run = "r".repeat(5000);
    let mut report = report("h1", &["a b", "a\u{7}b", "long", "x"]);
    for site in &mut report.sites {
        let run = if site.site == "long" {
            long_run.as_str()
        } else {
            "a"
        };
        site.usage = Some(counters(run, 1, 0, 0));
    }
    s.record_ok("h1", "2026-12-11T06:00:00.000Z", &report)
        .await
        .unwrap();
    for (name, days) in [("a b", 0), ("a\u{7}b", 0), ("long", 0), ("x", 1)] {
        let kept = month(&mut site.read_as("fleet").await, "h1", name)
            .await
            .unwrap();
        assert_eq!(kept.len(), days, "{name}");
    }
}
