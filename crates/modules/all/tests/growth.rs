//! A question asked of every record must not cost four times as much when the
//! records double: that is every row held against every other. The steps
//! SQLite takes are counted, not the time, so a slow machine changes nothing.
//!
//! A test that refuses `SCAN` in a query plan does not see this: the slow
//! retention query used an index too, but one that finds most of the table.

use karb_core::entity::EntityDef;
use karb_core::sdk::sqlx;
use karb_core::testkit::{Pool, TestSite};
#[cfg(feature = "charges")]
use serde_json::json;

const FEW: usize = 200;
/// Twice the rows may cost this many times the steps: 2 for a walk, a little
/// over it with a search in each row, 4 for each row against each.
const MOST: f64 = 3.0;
/// Older than every retention rule, and what the sweep is asked with.
const OLD: &str = "2020-01-01T00:00:00.000Z";
const RECENT: &str = "2026-06-01T00:00:00.000Z";
const CUTOFF: &str = "2024-01-01T00:00:00.000Z";

/// `rows` records of every type, all old. The n-th points at the n-th of each
/// type it refers to, so the numbers grow alike.
async fn site_of(rows: usize) -> TestSite {
    let site = TestSite::new(karb_modules::all()).await;
    for def in site.types() {
        let refs: String = (def.refs.iter())
            .map(|r| format!(", '{}', '{}-' || n", r.field, r.target))
            .collect();
        let sql = format!(
            "WITH RECURSIVE n(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM n WHERE n < {rows})
             INSERT INTO {} (id, data, version, search_key, created_at, updated_at)
             SELECT '{}-' || n, json_object('n', n{refs}), 1, '', '{OLD}', '{OLD}' FROM n",
            def.table, def.type_
        );
        write(site.pool(), sql, &def.type_).await;
    }
    site
}

async fn write(pool: &Pool, sql: String, what: &str) {
    let done = sqlx::query(sqlx::AssertSqlSafe(sql)).execute(pool).await;
    done.unwrap_or_else(|e| panic!("{what}: {e}"));
}

/// Makes the records of `def` old or recent.
async fn aged(site: &TestSite, def: &EntityDef, at: &str) {
    let sql = format!(
        "UPDATE {} SET created_at = '{at}', updated_at = '{at}'",
        def.table
    );
    write(site.pool(), sql, &def.type_).await;
}

/// Each rule is asked with the records it looks at old and recent in every
/// mix: the contacts' rule is slow only while old contacts stand beside recent
/// activities, and fast with both old.
#[tokio::test]
async fn no_retention_rule_holds_each_record_against_every_other() {
    let sites = [site_of(FEW).await, site_of(2 * FEW).await];
    let counts = [sites[0].count_steps().await, sites[1].count_steps().await];
    let types = sites[0].types();
    let (mut asked, mut slow) = (Vec::new(), Vec::new());
    for def in &types {
        let Some(rule) = &def.retention_where else {
            continue;
        };
        asked.push(def.type_.as_str());
        let beside: Vec<_> = (types.iter())
            .filter(|t| t.type_ != def.type_ && rule.contains(&t.table))
            .collect();
        for mix in 0..1_u32 << beside.len() {
            let mut steps = [0.0; 2];
            for (n, site) in sites.iter().enumerate() {
                for (bit, other) in beside.iter().enumerate() {
                    let at = if mix >> bit & 1 == 1 { RECENT } else { OLD };
                    aged(site, other, at).await;
                }
                counts[n].taken();
                let sql = sqlx::AssertSqlSafe(site.retention_sql(def));
                sqlx::query(sql)
                    .bind(CUTOFF)
                    .fetch_all(site.pool())
                    .await
                    .unwrap();
                steps[n] = counts[n].taken() as f64;
            }
            let times = steps[1] / steps[0];
            let said = format!(
                "{}, mix {mix}: {steps:?} steps, {times:.2} times",
                def.type_
            );
            println!("{said}");
            if times > MOST {
                slow.push(said);
            }
        }
        for other in beside {
            aged(&sites[0], other, OLD).await;
            aged(&sites[1], other, OLD).await;
        }
    }
    assert!(asked.contains(&"crm_contact"), "{asked:?}");
    assert!(slow.is_empty(), "twice the records, but: {slow:#?}");
}

/// What a building's month and the tenants' rule cost, as the commands ask.
#[cfg(feature = "charges")]
#[tokio::test]
async fn a_buildings_month_and_its_tenants_do_not_hold_each_against_every_other() {
    let mut steps = [[0.0; 2]; 2];
    for (n, rows) in [FEW, 2 * FEW].into_iter().enumerate() {
        let site = site_of(rows).await;
        for (table, with) in [
            (
                "charges_charges_unit",
                "'$.building', 'charges_building-1', '$.label', '1', '$.active', json('true')",
            ),
            (
                "charges_charges_lease",
                "'$.from', '2020-01-01', '$.rent_rial', 1",
            ),
            ("charges_charges_tenant", "'$.name', 'x'"),
        ] {
            let sql = format!("UPDATE {table} SET data = json_set(data, {with})");
            write(site.pool(), sql, table).await;
        }
        let count = site.count_steps().await;
        let month = json!({"building": "charges_building-1", "month": "1405-10"});
        let seen = site.run("charges.month.preview", month).await.unwrap();
        assert_eq!(seen["billed_rial"], rows);
        steps[0][n] = count.taken() as f64;
        site.run("charges.retention", json!({})).await.unwrap();
        steps[1][n] = count.taken() as f64;
    }
    for (what, [few, many]) in ["the month", "the tenants' rule"].iter().zip(steps) {
        let times = many / few;
        println!("{what}: {few} -> {many} steps, {times:.2} times");
        assert!(times <= MOST, "{what}: {few} -> {many}, {times:.1} times");
    }
}
