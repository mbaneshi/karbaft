//! What `leads` does today, held before its SQL moves into the kernel
//! (docs/operations/2026-12-28-leads-without-sql.md).

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Value, json, sqlx};
use karb_module_crm::Crm;
use karb_module_leads::Leads;

async fn site() -> Site {
    Site::new(vec![Box::new(Leads), Box::new(Crm)]).await
}

async fn lead(s: &Site, phone: &str) -> String {
    let data = json!({"name": "نام آزمایشی", "phone": phone, "message": "پیام آزمایشی",
                      "page": "contact", "consent": true});
    let out = s
        .run_as(&s.visitor(), "lead.intake", json!({ "data": data }))
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn the_database_holds_the_same_tables_to_the_byte() {
    let s = site().await;
    let rows: Vec<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT type, name, sql FROM sqlite_master WHERE tbl_name LIKE 'leads\\_%' ESCAPE '\\'
         ORDER BY name",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    let got: Vec<String> = rows
        .into_iter()
        .map(|(t, n, q)| format!("{t} {n}: {}", q.unwrap_or_default()))
        .collect();
    assert_eq!(got, TABLES, "{got:#?}");
}

const TABLES: [&str; 9] = [
    "table leads_follow_up: CREATE TABLE leads_follow_up (\n        lead TEXT PRIMARY KEY,\n        asked_at TEXT NOT NULL,\n        sent_at TEXT\n    )",
    "table leads_lead: CREATE TABLE leads_lead (\n                id TEXT PRIMARY KEY, data TEXT NOT NULL, version INTEGER NOT NULL,\n                search_key TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL,\n                created_by TEXT, updated_by TEXT)",
    "index leads_lead_created_at: CREATE INDEX leads_lead_created_at ON leads_lead (created_at, id)",
    "trigger leads_lead_shape_delete_1: CREATE TRIGGER leads_lead_shape_delete_1 AFTER DELETE ON leads_lead\n             BEGIN DELETE FROM record_shape WHERE kind = 'lead' AND id IN (OLD.id); END",
    "trigger leads_lead_shape_insert_1: CREATE TRIGGER leads_lead_shape_insert_1 AFTER INSERT ON leads_lead\n             BEGIN DELETE FROM record_shape WHERE kind = 'lead' AND id IN (NEW.id); END",
    "trigger leads_lead_shape_update_1: CREATE TRIGGER leads_lead_shape_update_1 AFTER UPDATE OF data, id ON leads_lead\n             BEGIN DELETE FROM record_shape WHERE kind = 'lead' AND id IN (OLD.id, NEW.id); END",
    "index leads_lead_updated_at: CREATE INDEX leads_lead_updated_at ON leads_lead (updated_at)",
    "index sqlite_autoindex_leads_follow_up_1: ",
    "index sqlite_autoindex_leads_lead_1: ",
];

/// A stored number may be written with spaces, hyphens or `+98`: it is still
/// the same number, and another number with other digits is not.
#[tokio::test]
async fn a_number_answered_once_is_known_however_it_is_stored() {
    for (stored, waits) in [
        ("09120000000", false),
        ("+98 912 000 0000", false),
        ("0912-000-0000", false),
        ("00989120000000", false),
        ("9120000000", false),
        ("09120000001", true),
    ] {
        let s = site().await;
        let first = lead(&s, "09130000000").await;
        sqlx::query(
            "UPDATE leads_lead SET data = json_set(data, '$.phone', ?, '$.status', 'won')
             WHERE id = ?",
        )
        .bind(stored)
        .bind(&first)
        .execute(s.pool())
        .await
        .unwrap();
        let second = lead(&s, "09120000000").await;
        let out: Value = s
            .run("lead.followup.check", json!({ "id": second }))
            .await
            .unwrap();
        assert_eq!(out, json!({ "waiting": waits }), "{stored}");
    }
}

/// What the owner is told of a new request: who, which channel and the words.
#[tokio::test]
async fn the_owner_is_told_in_these_words() {
    let s = site().await;
    s.link_owner_chat("777").await;
    sqlx::query(
        "UPDATE settings SET value = json_set(value, '$.sms_phone', '09129999999')
         WHERE \"group\" = 'notify'",
    )
    .execute(s.pool())
    .await
    .unwrap();
    let data = json!({"name": "نام آزمایشی", "phone": "09120000000", "message": "پیام آزمایشی",
                      "page": "contact", "consent": true,
                      "answers": [{"label": "متراژ", "value": "۳۰۰"}]});
    s.run_as(&s.visitor(), "lead.intake", json!({ "data": data }))
        .await
        .unwrap();
    let got = s.outbox().await;
    let got: Vec<(&str, &str, &str)> = got
        .iter()
        .map(|m| (m.0.as_str(), m.1.as_str(), m.2.as_str()))
        .collect();
    assert_eq!(got, TOLD, "{got:#?}");
}

/// The chat gets each answer; the SMS says how many there are.
const LONG: &str =
    "سرنخ تازه از contact\nنام: نام آزمایشی\nتلفن: 09120000000\nمتراژ: ۳۰۰\nپیام آزمایشی";
const SHORT: &str = "سرنخ تازه از contact\nنام: نام آزمایشی\nتلفن: 09120000000\nپاسخ به 1 پرسش، در پیشخوان\nپیام آزمایشی";
const TOLD: [(&str, &str, &str); 2] = [("bale", "777", LONG), ("sms", "09129999999", SHORT)];
