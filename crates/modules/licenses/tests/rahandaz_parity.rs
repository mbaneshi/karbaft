//! The real-data proof for the licences import v2: KarBaft's own derivation
//! equals rah-andaz's stored values on its whole catalogue.
//!
//! CI cannot hold the 4,902-licence catalogue, so this test is `#[ignore]`d
//! and run by hand (the small-catalogue tests in `derive.rs` are the CI
//! proof of the same rules):
//!
//! ```text
//! python3 scripts/export-licenses.py <rah-andaz.sqlite> lic.jsonl --oracle oracle.json   # the last line derives
//! KARB_RAHANDAZ_JSONL=lic.jsonl KARB_RAHANDAZ_ORACLE=oracle.json \
//!   cargo test -p karb-module-licenses --test rahandaz_parity -- --ignored --nocapture
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use karb_core::sdk::sqlx;
use karb_core::sdk::testkit::TestSite as Site;
use karb_module_licenses::Licenses;

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("set {name} (see the header of this file)"))
}

#[tokio::test]
#[ignore = "needs the real catalogue: see the header"]
async fn derivation_equals_rah_andaz_on_the_real_catalogue() {
    let jsonl = std::fs::read_to_string(env("KARB_RAHANDAZ_JSONL")).unwrap();
    let oracle: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(env("KARB_RAHANDAZ_ORACLE")).unwrap())
            .unwrap();

    let s = Site::new(vec![Box::new(Licenses)]).await;
    // The operator path: the exporter's last line carries `"derive": true`.
    let t = Instant::now();
    let mut last = serde_json::Value::Null;
    for line in jsonl.lines() {
        last = s
            .run("licenses.import", serde_json::from_str(line).unwrap())
            .await
            .unwrap();
    }
    eprintln!("import with derive on the last line: {:?}", t.elapsed());
    let derived = last["derived"].clone();
    assert!(
        derived.is_object(),
        "the last line should have derived: {last}"
    );
    let t = Instant::now();
    let again = s
        .run("licenses.derive", serde_json::json!({}))
        .await
        .unwrap();
    eprintln!("derive alone: {:?} -> {again}", t.elapsed());
    assert_eq!(derived, again, "deriving again changes nothing");

    // Base kit.
    let kit: Vec<String> =
        sqlx::query_scalar("SELECT label FROM licenses_check WHERE is_base_kit = 1 ORDER BY label")
            .fetch_all(s.pool())
            .await
            .unwrap();
    let want_kit: Vec<String> = oracle["base_kit"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(kit, want_kit, "base kit");

    // Families, as a partition (ids differ: ours is the smallest member id).
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT license_id, family_id FROM licenses_license_meta WHERE family_id IS NOT NULL",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    let mut by_family: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (license, family) in rows {
        by_family.entry(family).or_default().insert(license);
    }
    let ours: BTreeSet<BTreeSet<String>> = by_family.into_values().collect();
    let theirs: BTreeSet<BTreeSet<String>> = oracle["families"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            f.as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_str().unwrap().to_owned())
                .collect()
        })
        .collect();
    assert_eq!(ours.len(), theirs.len(), "family count");
    assert!(ours == theirs, "families differ as partitions");

    // Authorities: every distinct answerer.
    let authorities: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT answered_by FROM licenses_item_meta WHERE answered_by IS NOT NULL ORDER BY 1",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    let want_auth: BTreeSet<String> = oracle["authorities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        authorities.into_iter().collect::<BTreeSet<_>>(),
        want_auth,
        "authorities"
    );

    // Applicant flags, every licence.
    let flags: Vec<(String, i64, i64, i64)> = sqlx::query_as(
        "SELECT license_id, for_person, for_company, for_foreign FROM licenses_license_meta",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    let applicant = oracle["applicant"].as_object().unwrap();
    assert_eq!(flags.len(), applicant.len(), "a flag row for every licence");
    let differing = flags
        .iter()
        .filter(|(id, p, c, f)| {
            let want: Vec<i64> = applicant[id]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_i64().unwrap())
                .collect();
            want != vec![*p, *c, *f]
        })
        .count();
    eprintln!(
        "base kit {}, families {}, authorities {}, applicant flags checked {}, differing {differing}",
        kit.len(),
        ours.len(),
        want_auth.len(),
        flags.len()
    );
    assert_eq!(differing, 0, "applicant flags");
}
