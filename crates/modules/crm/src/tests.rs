use super::*;
use karb_core::sdk::json;

fn schema_of<T: JsonSchema>() -> Value {
    serde_json::to_value(schemars::schema_for!(T)).unwrap()
}

#[test]
fn stages_in_pipeline_order_with_labels() {
    let s = schema_of::<Opportunity>();
    let stage = &s["properties"]["stage"];
    assert_eq!(
        stage["enum"],
        json!([
            "discovered",
            "qualified",
            "contacted",
            "meeting",
            "demo",
            "proposal",
            "won",
            "lost",
            "onboarding"
        ])
    );
    assert_eq!(stage["x-labels"].as_array().unwrap().len(), 9);
}

#[test]
fn every_field_is_labelled_and_ordered() {
    for s in [
        schema_of::<Business>(),
        schema_of::<Contact>(),
        schema_of::<Opportunity>(),
        schema_of::<Activity>(),
    ] {
        let props = s["properties"].as_object().unwrap();
        let order: Vec<&str> = s["x-order"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(order.len(), props.len(), "x-order lists every field");
        for (name, p) in props {
            assert!(order.contains(&name.as_str()), "{name} in x-order");
            assert!(p["x-label"].is_string(), "{name} has a Persian label");
        }
    }
}

#[test]
fn references_point_at_crm_types() {
    assert_eq!(
        schema_of::<Contact>()["properties"]["business"]["x-ref"],
        "crm_business"
    );
    assert_eq!(
        schema_of::<Opportunity>()["properties"]["business"]["x-ref"],
        "crm_business"
    );
    assert_eq!(
        schema_of::<Activity>()["properties"]["opportunity"]["x-ref"],
        "crm_opportunity"
    );
}

#[test]
fn personal_contact_fields_are_masked() {
    for f in ["name", "phone", "email", "consent_note"] {
        assert!(!Contact::AUDIT_VALUES.contains(&f), "{f} must stay masked");
    }
    assert!(!Activity::AUDIT_VALUES.contains(&"summary"));
    assert_eq!(
        schema_of::<Contact>()["properties"]["phone"]["x-type"],
        karb_core::sdk::json!("phone")
    );
}

#[test]
fn lost_needs_a_reason() {
    let lost = json!({"business": "b", "title": "t", "stage": "lost", "lost_reason": " "});
    assert_eq!(
        Opportunity::check(&lost),
        vec![("/lost_reason".to_owned(), "minLength".to_owned())]
    );
    let ok = json!({"business": "b", "title": "t", "stage": "lost", "lost_reason": "گران بود"});
    assert!(Opportunity::check(&ok).is_empty());
    assert!(Opportunity::check(&json!({"stage": "demo", "lost_reason": ""})).is_empty());
}
