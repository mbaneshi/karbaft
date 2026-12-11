//! E1 executed evidence (level 3). Each test names the corpus requests and
//! the element it exercises. A test that passes here is "executed"; what the
//! engine cannot do is asserted as a gap, so the evidence of a limit is
//! executable too.

use karb_core::sdk::{Actor, ActorKind, Value, json};
use karb_core::sdk::testkit::TestSite;
use karb_module_exprt::model::*;
use karb_module_exprt::Rt;
use std::collections::{BTreeMap, HashSet};

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(karb_module_crm::Crm), Box::new(Rt)]).await
}

fn human(perms: &[&str]) -> Actor {
    Actor {
        sub: "u-test".into(),
        username: "tester".into(),
        perms: perms.iter().map(|s| s.to_string()).collect(),
        kind: ActorKind::Human,
    }
}

async fn define(site: &TestSite, def: Value) -> Result<String, String> {
    let name = def["name"].as_str().unwrap().to_owned();
    site.create("rt_type", json!({"name": name, "def": def})).await.map_err(|e| format!("{e:?}"))
}

async fn record(site: &TestSite, actor: &Actor, rtype: &str, data: Value) -> Result<String, String> {
    site.run_as(actor, "rt_record.create", json!({"data": {"rtype": rtype, "data": data}}))
        .await
        .map(|v| v["id"].as_str().unwrap_or_default().to_owned())
        .map_err(|e| format!("{e:?}"))
}

fn insurance_def() -> Value {
    json!({
        "name": "patient_insurance", "label": "بیمهٔ بیمار",
        "fields": [
            {"name": "patient", "label": "بیمار", "kind": "ref", "target": "crm_contact", "required": true, "unique": true},
            {"name": "insurer", "label": "بیمه‌گر", "kind": "enum", "values": ["tamin", "salamat", "takmili_a"], "required": true, "write_perm": "insurance:edit"},
            {"name": "policy_no", "label": "شمارهٔ بیمه‌نامه", "kind": "text", "max": 40, "write_perm": "insurance:edit", "personal": true}
        ],
        "constraints": [
            {"c": "required_when", "field": "policy_no", "when": {"p": "cmp", "field": "insurer", "op": "in", "value": ["takmili_a"]}}
        ],
        "views": {"form": ["patient", "insurer", "policy_no"], "list": ["patient", "insurer"]}
    })
}

fn treatment_def() -> Value {
    json!({
        "name": "treatment", "label": "درمان",
        "fields": [
            {"name": "patient", "label": "بیمار", "kind": "ref", "target": "crm_contact", "required": true},
            {"name": "kind", "label": "نوع", "kind": "enum", "values": ["scaling", "filling", "root_canal", "implant"], "required": true},
            {"name": "amount", "label": "مبلغ", "kind": "money", "required": true},
            // Duplicated from patient_insurance: a predicate cannot reach another record (see r01_gap_cross_record).
            {"name": "insured", "label": "بیمه دارد", "kind": "bool"},
            {"name": "preapproval_ref", "label": "کد پیش‌تأیید", "kind": "text"},
            {"name": "date", "label": "تاریخ", "kind": "date", "required": true},
            {"name": "status", "label": "وضعیت", "kind": "enum", "values": ["planned", "done", "no_show"], "required": true}
        ],
        "constraints": [
            {"c": "deny", "message": "پیش‌تأیید بیمه لازم است",
             "when": {"p": "and", "all": [
                 {"p": "cmp", "field": "insured", "op": "eq", "value": true},
                 {"p": "cmp", "field": "amount", "op": "gt", "value": 50000000},
                 {"p": "not", "not": {"p": "is_set", "field": "preapproval_ref"}}
             ]}}
        ],
        "views": {"form": ["patient", "kind", "amount", "date", "status"]}
    })
}

/// Semantic-model finding: there is no compiled "person" a B2C business can
/// use. A patient must be a CRM contact, and a CRM contact must belong to a
/// business (the CRM is B2B), so every patient needs a placeholder business.
async fn contact(site: &TestSite) -> String {
    let b = site.create("crm_business", json!({"name": "بیماران"})).await.expect("placeholder business");
    site.create("crm_contact", json!({"name": "بیمار نمونه", "phone": "09120000000", "business": b}))
        .await
        .expect("contact")
}

/// R01 db + permissions + logic (single-record): executed.
#[tokio::test]
async fn r01_insurance_db_permissions_logic() {
    let site = site().await;
    define(&site, insurance_def()).await.expect("insurance type");
    define(&site, treatment_def()).await.expect("treatment type");
    let p = contact(&site).await;

    let reception = human(&["rt_record:write", "insurance:edit"]);
    let doctor = human(&["rt_record:write"]);

    // Field-level permission: only reception may set insurance data.
    let denied = record(&site, &doctor, "patient_insurance", json!({"patient": p, "insurer": "tamin"})).await;
    assert!(denied.unwrap_err().contains("needs permission insurance:edit"));
    record(&site, &reception, "patient_insurance", json!({"patient": p, "insurer": "tamin"}))
        .await
        .expect("reception sets insurance");

    // Uniqueness (one insurance record per patient) and conditional requirement.
    let dup = record(&site, &reception, "patient_insurance", json!({"patient": p, "insurer": "salamat"})).await;
    assert!(dup.unwrap_err().contains("must be unique"));
    let p2 = contact(&site).await;
    let missing = record(&site, &reception, "patient_insurance", json!({"patient": p2, "insurer": "takmili_a"})).await;
    assert!(missing.unwrap_err().contains("policy_no: required in this case"));

    // Reference integrity to a compiled entity.
    let dangling = record(&site, &reception, "patient_insurance", json!({"patient": "nope", "insurer": "tamin"})).await;
    assert!(dangling.unwrap_err().contains("no crm_contact with this id"));

    // Logic: insured treatment above 50M rials needs a pre-approval code.
    let t = json!({"patient": p, "kind": "implant", "amount": 90000000, "insured": true, "date": "2026-12-01", "status": "planned"});
    let blocked = record(&site, &doctor, "treatment", t.clone()).await;
    assert!(blocked.unwrap_err().contains("پیش‌تأیید بیمه لازم است"));
    let mut ok = t;
    ok["preapproval_ref"] = json!("PA-1");
    record(&site, &doctor, "treatment", ok).await.expect("with pre-approval");
}

/// Type definitions are typechecked against the registry before they are stored.
#[tokio::test]
async fn definitions_are_typechecked_on_save() {
    let site = site().await;
    let mut bad = insurance_def();
    bad["fields"][0]["target"] = json!("no_such_type");
    bad["constraints"][0]["when"]["value"] = json!(["not_an_insurer"]);
    bad["views"]["form"] = json!(["ghost"]);
    let err = define(&site, bad).await.unwrap_err();
    assert!(err.contains("unknown type \\\"no_such_type\\\"") || err.contains("no_such_type"));
    assert!(err.contains("does not fit field"));
    assert!(err.contains("ghost"));
}

/// Cross-layer coherence: removing a field a constraint and a view still use is rejected loudly.
#[tokio::test]
async fn coherence_rename_is_loud() {
    let site = site().await;
    let id = define(&site, insurance_def()).await.unwrap();
    let mut renamed = insurance_def();
    renamed["fields"][2]["name"] = json!("policy_number");
    let err = site
        .run("rt_type.update", json!({"id": id, "version": 1, "data": {"name": "patient_insurance", "def": renamed}}))
        .await
        .unwrap_err();
    let msg = format!("{err:?}");
    assert!(msg.contains("policy_no"), "{msg}");
}

/// Coherence gap: existing records are NOT revalidated when their type changes.
#[tokio::test]
async fn gap_type_change_leaves_old_records_invalid_silently() {
    let site = site().await;
    let id = define(&site, insurance_def()).await.unwrap();
    let p = contact(&site).await;
    let reception = human(&["rt_record:write", "insurance:edit"]);
    record(&site, &reception, "patient_insurance", json!({"patient": p, "insurer": "tamin"})).await.unwrap();
    let mut stricter = insurance_def();
    stricter["fields"][2]["required"] = json!(true); // policy_no now required
    site.run("rt_type.update", json!({"id": id, "version": 1, "data": {"name": "patient_insurance", "def": stricter}}))
        .await
        .expect("accepted although an existing record now violates it");
    let rows = site.list("rt_record").await;
    let r = &rows[0]["data"]["data"];
    let def: TypeDef = serde_json::from_value(stricter_def()).unwrap();
    assert!(!validate(&def, r, &|_| true).is_empty(), "the stored record is now invalid, and nothing said so");
}

fn stricter_def() -> Value {
    let mut d = insurance_def();
    d["fields"][2]["required"] = json!(true);
    d
}

/// R01 UI: the form schema is derived from the one definition (executed as
/// generation; rendering by the dashboard is NOT executed — it reads compiled
/// entity schemas only).
#[test]
fn r01_ui_schema_is_derived() {
    let def: TypeDef = serde_json::from_value(insurance_def()).unwrap();
    let s = json_schema(&def);
    assert_eq!(s["x-order"], json!(["patient", "insurer", "policy_no"]));
    assert_eq!(s["properties"]["policy_no"]["x-personal"], json!(true));
    assert_eq!(s["properties"]["patient"]["x-ref"], json!("crm_contact"));
    assert_eq!(s["required"], json!(["patient", "insurer"]));
}

/// R01 AI gap: the agent's tool for runtime records is one generic schema
/// (`data: any`), not the runtime type's fields.
#[tokio::test]
async fn r01_gap_agent_sees_generic_tool() {
    let site = site().await;
    let cmds = site.commands();
    let create = cmds.as_array().unwrap().iter().find(|c| c["name"] == "rt_record.create").unwrap();
    let schema = create["input_schema"].to_string();
    assert!(!schema.contains("insurer"), "the agent cannot see runtime fields: {schema}");
}

/// R25 / R13 row-level visibility: the evaluator decides correctly...
#[test]
fn r25_row_visibility_evaluates() {
    let p = Pred::ActorIs { field: "parent".into() };
    assert!(eval(&p, &json!({"parent": "u-1", "grade": 18}), Some("u-1")));
    assert!(!eval(&p, &json!({"parent": "u-2", "grade": 18}), Some("u-1")));
}

/// ...but the engine's read path ignores it: any reader sees every row.
#[tokio::test]
async fn r25_gap_reads_are_not_filtered() {
    let site = site().await;
    define(&site, json!({
        "name": "grade", "label": "نمره",
        "fields": [
            {"name": "parent", "label": "ولی", "kind": "text", "required": true},
            {"name": "score", "label": "نمره", "kind": "int", "min": 0, "max": 20, "required": true}
        ],
        "visible_when": {"p": "actor_is", "field": "parent"}
    })).await.unwrap();
    let t = human(&["rt_record:write"]);
    record(&site, &t, "grade", json!({"parent": "u-1", "score": 18})).await.unwrap();
    record(&site, &t, "grade", json!({"parent": "u-2", "score": 11})).await.unwrap();
    assert_eq!(site.list("rt_record").await.len(), 2, "no read hook exists to apply visible_when");
}

/// R09 / R30 / R24 metrics over runtime records: executed.
#[test]
fn r09_metrics_execute() {
    let mut types = BTreeMap::new();
    types.insert("treatment".to_owned(), serde_json::from_value::<TypeDef>(treatment_def()).unwrap());
    let rows = vec![
        json!({"kind": "implant", "amount": 90, "date": "2026-12-05", "status": "done"}),
        json!({"kind": "scaling", "amount": 10, "date": "2026-12-06", "status": "no_show"}),
        json!({"kind": "scaling", "amount": 12, "date": "2026-12-07", "status": "done"}),
        json!({"kind": "filling", "amount": 30, "date": "2026-10-01", "status": "done"}),
    ];
    let revenue: MetricDef = serde_json::from_value(json!({
        "name": "revenue_by_kind", "of": "treatment", "agg": "sum", "field": "amount",
        "filter": {"p": "cmp", "field": "status", "op": "eq", "value": "done"},
        "window": {"date_field": "date", "days": 30}, "group_by": "kind"
    })).unwrap();
    assert!(typecheck_metric(&revenue, &types).is_empty());
    let r = eval_metric(&revenue, &rows, "2026-12-11");
    assert_eq!(r.get("implant"), Some(&90));
    assert_eq!(r.get("scaling"), Some(&12));
    assert_eq!(r.get("filling"), None, "outside the 30-day window");

    let no_show: MetricDef = serde_json::from_value(json!({
        "name": "no_show_rate", "of": "treatment", "agg": "ratio",
        "num": {"p": "cmp", "field": "status", "op": "eq", "value": "no_show"},
        "window": {"date_field": "date", "days": 30}
    })).unwrap();
    assert_eq!(eval_metric(&no_show, &rows, "2026-12-11").get(""), Some(&333));

    let bad: MetricDef = serde_json::from_value(json!({"name": "x", "of": "treatment", "agg": "sum", "field": "kind"})).unwrap();
    assert!(!typecheck_metric(&bad, &types).is_empty(), "sum over an enum is rejected");
}

/// Command composition: typechecked against the registry, expanded, run.
#[tokio::test]
async fn composition_runs_but_is_not_atomic() {
    let site = site().await;
    define(&site, json!({
        "name": "permit", "label": "مجوز",
        "fields": [
            {"name": "title", "label": "عنوان", "kind": "text", "required": true},
            {"name": "deadline", "label": "مهلت", "kind": "date", "required": true}
        ]
    })).await.unwrap();
    let names: HashSet<String> = site.commands().as_array().unwrap().iter()
        .map(|c| c["name"].as_str().unwrap().to_owned()).collect();
    let m: MacroDef = serde_json::from_value(json!({
        "name": "open_permits", "params": ["title", "deadline"],
        "steps": [
            {"command": "rt_record.create", "input": {"data": {"rtype": "permit", "data": {"title": "${title}", "deadline": "${deadline}"}}}},
            {"command": "rt_record.create", "input": {"data": {"rtype": "permit", "data": {"title": "${title}"}}}}
        ]
    })).unwrap();
    assert!(typecheck_macro(&m, &names).is_empty());
    let mut args = BTreeMap::new();
    args.insert("title".to_owned(), json!("استعلام شهرداری"));
    args.insert("deadline".to_owned(), json!("2027-01-10"));
    let mut results = Vec::new();
    for (cmd, input) in expand(&m, &args) {
        results.push(site.run(&cmd, input).await.is_ok());
    }
    assert_eq!(results, vec![true, false], "second step fails (deadline missing)...");
    assert_eq!(site.list("rt_record").await.len(), 1, "...and the first step is NOT rolled back");

    let typo: MacroDef = serde_json::from_value(json!({"name": "t", "params": [], "steps": [{"command": "rt_recrod.create", "input": {}}]})).unwrap();
    assert!(!typecheck_macro(&typo, &names).is_empty());
}

/// The agent cannot define types or write records without approval: runtime
/// definitions ride the same autonomy rule as everything else.
#[tokio::test]
async fn agent_definitions_need_approval() {
    let site = site().await;
    let err = site
        .run_as(&site.agent(), "rt_type.create", json!({"data": {"name": "x", "def": {}}}))
        .await
        .unwrap_err();
    assert!(format!("{err:?}").contains("NeedsApproval"));
}
