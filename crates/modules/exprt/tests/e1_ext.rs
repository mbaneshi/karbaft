//! E1 extended expressiveness (level 3): the same engine after adding four
//! grammar pieces — relative dates, `via` (look at a referenced record),
//! `exists` (look for a related record), `unique_together`, `max_count`.

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{Actor, ActorKind, Value, json};
use karb_module_exprt::Rt;

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(karb_module_crm::Crm), Box::new(Rt)]).await
}
fn staff() -> Actor {
    Actor { sub: "u-staff".into(), username: "staff".into(), perms: vec!["rt_record:write".into(), "insurance:edit".into()], kind: ActorKind::Human }
}
async fn define(site: &TestSite, def: Value) {
    let name = def["name"].as_str().unwrap().to_owned();
    site.create("rt_type", json!({"name": name, "def": def})).await.expect("type");
}
async fn rec(site: &TestSite, rtype: &str, data: Value) -> Result<String, String> {
    site.run_as(&staff(), "rt_record.create", json!({"data": {"rtype": rtype, "data": data}}))
        .await
        .map(|v| v["id"].as_str().unwrap().to_owned())
        .map_err(|e| format!("{e:?}"))
}

/// R01 logic without the duplicated `insured` flag: the treatment rule asks
/// whether an insurance record exists for the same patient.
#[tokio::test]
async fn r01_cross_record_rule() {
    let site = site().await;
    define(&site, json!({"name": "patient_insurance", "label": "بیمه", "fields": [
        {"name": "patient", "label": "بیمار", "kind": "text", "required": true, "unique": true},
        {"name": "insurer", "label": "بیمه‌گر", "kind": "enum", "values": ["tamin", "salamat"], "required": true}]})).await;
    define(&site, json!({"name": "treatment", "label": "درمان", "fields": [
        {"name": "patient", "label": "بیمار", "kind": "text", "required": true},
        {"name": "amount", "label": "مبلغ", "kind": "money", "required": true},
        {"name": "preapproval_ref", "label": "پیش‌تأیید", "kind": "text"}],
      "constraints": [{"c": "deny", "message": "پیش‌تأیید بیمه لازم است", "when": {"p": "and", "all": [
        {"p": "exists", "rtype": "patient_insurance", "link": "patient", "equals": "patient"},
        {"p": "cmp", "field": "amount", "op": "gt", "value": 50000000},
        {"p": "not", "not": {"p": "is_set", "field": "preapproval_ref"}}]}}]})).await;
    rec(&site, "treatment", json!({"patient": "p1", "amount": 90000000})).await.expect("uninsured: allowed");
    rec(&site, "patient_insurance", json!({"patient": "p1", "insurer": "tamin"})).await.unwrap();
    let e = rec(&site, "treatment", json!({"patient": "p1", "amount": 90000000})).await.unwrap_err();
    assert!(e.contains("پیش‌تأیید بیمه لازم است"));
    rec(&site, "treatment", json!({"patient": "p1", "amount": 90000000, "preapproval_ref": "PA-7"})).await.unwrap();
}

/// R14: expired equipment cannot be assigned (relative date through a reference).
#[tokio::test]
async fn r14_expired_equipment_is_refused() {
    let site = site().await;
    define(&site, json!({"name": "equipment", "label": "تجهیزات", "fields": [
        {"name": "title", "label": "نام", "kind": "text", "required": true},
        {"name": "calibration_due", "label": "سررسید کالیبراسیون", "kind": "date", "required": true}]})).await;
    define(&site, json!({"name": "assignment", "label": "تخصیص", "fields": [
        {"name": "project", "label": "پروژه", "kind": "text", "required": true},
        {"name": "equipment", "label": "دستگاه", "kind": "ref", "target": "equipment", "required": true}],
      "constraints": [{"c": "deny", "message": "کالیبراسیون منقضی شده", "when":
        {"p": "via", "field": "equipment", "pred": {"p": "cmp", "field": "calibration_due", "op": "lt", "value": {"today_plus_days": 0}}}}]})).await;
    let old = rec(&site, "equipment", json!({"title": "توتال استیشن", "calibration_due": "2020-01-01"})).await.unwrap();
    let fresh = rec(&site, "equipment", json!({"title": "GPS", "calibration_due": "2099-01-01"})).await.unwrap();
    assert!(rec(&site, "assignment", json!({"project": "x", "equipment": old})).await.unwrap_err().contains("کالیبراسیون منقضی شده"));
    rec(&site, "assignment", json!({"project": "x", "equipment": fresh})).await.unwrap();
}

/// R18: one use per customer per code, and no use after expiry.
#[tokio::test]
async fn r18_discount_rules() {
    let site = site().await;
    define(&site, json!({"name": "discount_code", "label": "کد تخفیف", "fields": [
        {"name": "code", "label": "کد", "kind": "text", "required": true, "unique": true},
        {"name": "expires", "label": "انقضا", "kind": "date", "required": true}]})).await;
    define(&site, json!({"name": "discount_use", "label": "استفاده", "fields": [
        {"name": "customer", "label": "مشتری", "kind": "text", "required": true},
        {"name": "code", "label": "کد", "kind": "ref", "target": "discount_code", "required": true}],
      "constraints": [
        {"c": "unique_together", "fields": ["customer", "code"]},
        {"c": "deny", "message": "کد منقضی شده", "when": {"p": "via", "field": "code", "pred":
            {"p": "cmp", "field": "expires", "op": "lt", "value": {"today_plus_days": 0}}}}]})).await;
    let live = rec(&site, "discount_code", json!({"code": "FIRST10", "expires": "2099-01-01"})).await.unwrap();
    let dead = rec(&site, "discount_code", json!({"code": "OLD", "expires": "2020-01-01"})).await.unwrap();
    rec(&site, "discount_use", json!({"customer": "c1", "code": live})).await.unwrap();
    assert!(rec(&site, "discount_use", json!({"customer": "c1", "code": live})).await.unwrap_err().contains("unique together"));
    rec(&site, "discount_use", json!({"customer": "c2", "code": live})).await.unwrap();
    assert!(rec(&site, "discount_use", json!({"customer": "c3", "code": dead})).await.unwrap_err().contains("کد منقضی شده"));
}

/// R22: class capacity 12; the 13th enrolment must be waitlisted.
#[tokio::test]
async fn r22_capacity() {
    let site = site().await;
    define(&site, json!({"name": "enrolment", "label": "ثبت‌نام", "fields": [
        {"name": "class", "label": "کلاس", "kind": "text", "required": true},
        {"name": "student", "label": "دانش‌آموز", "kind": "text", "required": true},
        {"name": "status", "label": "وضعیت", "kind": "enum", "values": ["enrolled", "waitlist"], "required": true}],
      "constraints": [{"c": "max_count", "group": ["class"], "max": 12, "message": "ظرفیت کلاس پر است",
        "when": {"p": "cmp", "field": "status", "op": "eq", "value": "enrolled"}}]})).await;
    for i in 0..12 {
        rec(&site, "enrolment", json!({"class": "A", "student": format!("s{i}"), "status": "enrolled"})).await.unwrap();
    }
    assert!(rec(&site, "enrolment", json!({"class": "A", "student": "s12", "status": "enrolled"})).await.unwrap_err().contains("ظرفیت"));
    rec(&site, "enrolment", json!({"class": "A", "student": "s12", "status": "waitlist"})).await.unwrap();
    rec(&site, "enrolment", json!({"class": "B", "student": "s0", "status": "enrolled"})).await.unwrap();
}

/// Extension definitions are typechecked too.
#[tokio::test]
async fn extension_is_typechecked() {
    let site = site().await;
    let err = site.create("rt_type", json!({"name": "bad", "def": {"name": "bad", "label": "b", "fields": [
        {"name": "x", "label": "x", "kind": "text"}],
      "constraints": [
        {"c": "deny", "message": "m", "when": {"p": "via", "field": "x", "pred": {"p": "is_set", "field": "y"}}},
        {"c": "unique_together", "fields": ["x", "ghost"]},
        {"c": "deny", "message": "m", "when": {"p": "exists", "rtype": "nope", "link": "a", "equals": "x"}}]}})).await.unwrap_err();
    let m = format!("{err:?}");
    assert!(m.contains("not a reference field") && m.contains("ghost") && m.contains("nope"), "{m}");
}
