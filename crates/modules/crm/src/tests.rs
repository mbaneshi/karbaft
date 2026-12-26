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
            "demo_prepared",
            "ready_for_contact",
            "contacted",
            "responded",
            "meeting",
            "proposal",
            "negotiation",
            "payment_received",
            "onboarding",
            "delivered",
            "active",
            "lost",
            "demo",
            "won"
        ])
    );
    let labels = stage["x-labels"].as_array().unwrap();
    assert_eq!(labels.len(), 16);
    // The founder's wording for the fourteen, and the old wording kept for the two legacy keys.
    assert_eq!(labels[0], "شناسایی‌شده");
    assert_eq!(labels[9], "پرداخت دریافت شد");
    assert_eq!(labels[13], "از دست رفته");
    assert_eq!(labels[14], "نمایش محصول");
    assert_eq!(labels[15], "قرارداد بستیم");
    for legacy in crate::LEGACY_STAGES {
        assert!(stage["enum"].as_array().unwrap()[14..].contains(&json!(legacy)));
    }
    // Every stage but `lost` is open or a customer stage, never both and never neither.
    let all = stage["enum"].as_array().unwrap();
    for s in all
        .iter()
        .filter_map(Value::as_str)
        .filter(|s| *s != "lost")
    {
        assert!(
            crate::OPEN_STAGES.contains(&s) != crate::CUSTOMER_STAGES.contains(&s),
            "{s} is open or a customer stage, never both and never neither"
        );
    }
    // A stored row keeps its meaning: the nine keys of before this list all still parse.
    for old in [
        "discovered",
        "qualified",
        "contacted",
        "meeting",
        "demo",
        "proposal",
        "won",
        "lost",
        "onboarding",
    ] {
        assert!(all.contains(&json!(old)), "{old} is still a stage");
    }
}

#[test]
fn every_field_is_labelled_and_ordered() {
    for s in [
        schema_of::<Business>(),
        schema_of::<Contact>(),
        schema_of::<Opportunity>(),
        schema_of::<Activity>(),
        schema_of::<GrowthAsset>(),
        schema_of::<OutreachDraft>(),
        schema_of::<OutreachSettings>(),
    ] {
        let props = s["properties"].as_object().unwrap();
        let order: Vec<&str> = s["x-order"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        let hidden = |p: &Value| p["x-hidden"] == true;
        let visible = props.values().filter(|p| !hidden(p)).count();
        assert_eq!(order.len(), visible, "x-order lists every visible field");
        for (name, p) in props {
            assert_eq!(
                order.contains(&name.as_str()),
                !hidden(p),
                "{name} in x-order"
            );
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

#[test]
fn activity_kinds_keep_old_values_and_add_three() {
    let s = schema_of::<Activity>();
    let kind = &s["properties"]["kind"];
    assert_eq!(
        kind["enum"],
        json!([
            "note",
            "call",
            "meeting",
            "demo",
            "message",
            "outreach_sent",
            "reply",
            "link_opened"
        ])
    );
    assert_eq!(kind["x-labels"].as_array().unwrap().len(), 8);
}

#[test]
fn old_activity_kinds_still_deserialize() {
    let a: Activity = serde_json::from_value(json!({
        "opportunity": "o1",
        "kind": "message",
        "occurred_at": "2026-12-01T10:00:00Z",
        "summary": "x"
    }))
    .unwrap();
    assert_eq!(a.kind, ActivityKind::Message);
    assert_eq!(
        serde_json::to_value(ActivityKind::Message).unwrap(),
        "message"
    );
    assert_eq!(
        serde_json::to_value(ActivityKind::OutreachSent).unwrap(),
        "outreach_sent"
    );
}

#[test]
fn score_is_a_bounded_integer() {
    let s = schema_of::<Business>();
    let score = &s["properties"]["score"];
    assert_eq!(score["minimum"], 0);
    assert_eq!(score["maximum"], 100);
}

#[test]
fn new_fields_are_audited_without_personal_text() {
    for f in ["score", "score_reason"] {
        assert!(Business::AUDIT_VALUES.contains(&f), "{f}");
    }
    for f in ["demo_url", "source_campaign"] {
        assert!(Opportunity::AUDIT_VALUES.contains(&f), "{f}");
    }
    assert!(Activity::AUDIT_VALUES.contains(&"asset_tag"));
    assert!(!Activity::AUDIT_VALUES.contains(&"summary"));
}

#[test]
fn growth_asset_is_labelled_and_ordered() {
    let s = schema_of::<GrowthAsset>();
    assert_eq!(s["properties"].as_object().unwrap().len(), 7);
    assert_eq!(GrowthAsset::TYPE, "crm_growth_asset");
}

#[test]
fn growth_asset_body_is_masked() {
    assert!(!GrowthAsset::AUDIT_VALUES.contains(&"body"));
    assert!(GrowthAsset::AUDIT_VALUES.contains(&"tag"));
}

#[test]
fn demo_url_rules() {
    let long = format!("https://example.ir/{}", "a".repeat(290));
    let exact = format!("https://example.ir/{}", "a".repeat(300 - 19));
    let over = format!("https://example.ir/{}", "a".repeat(301 - 19));
    assert_eq!(exact.len(), 300);
    assert_eq!(over.len(), 301);
    for (url, ok) in [
        ("https://amir.example.ir", true),
        ("https://amir.example.ir/path?x=1", true),
        ("http://amir.example.ir", false),
        ("javascript:alert(1)", false),
        ("//amir.example.ir", false),
        ("https://user:pw@amir.example.ir", false),
        ("https://localhost", false),
        ("https://amir example.ir", false),
        ("https://", false),
        ("", false),
        (long.as_str(), false),
        (exact.as_str(), true),
        (over.as_str(), false),
    ] {
        assert_eq!(valid_demo_url(url), ok, "{url}");
    }
}

#[test]
fn demo_tag_is_audited_and_patterned() {
    assert!(Opportunity::AUDIT_VALUES.contains(&"demo_tag"));
    let s = schema_of::<Opportunity>();
    assert_eq!(s["properties"]["demo_tag"]["pattern"], "^([a-f0-9]{12})?$");
}

#[test]
fn do_not_contact_defaults_false_on_old_rows() {
    let b: Business = serde_json::from_value(json!({"name": "x"})).unwrap();
    assert!(!b.do_not_contact);
    let c: Contact = serde_json::from_value(json!({"business": "b", "name": "x"})).unwrap();
    assert!(!c.do_not_contact);
    assert_eq!(c.bale_id, None);
    let a: GrowthAsset = serde_json::from_value(json!({"title": "t", "tag": "abc"})).unwrap();
    assert_eq!(a.body_file, None);
    assert!(Business::AUDIT_VALUES.contains(&"do_not_contact"));
    assert!(Contact::AUDIT_VALUES.contains(&"do_not_contact"));
    assert!(
        !Contact::AUDIT_VALUES.contains(&"bale_id"),
        "bale_id is masked"
    );
}

#[test]
fn settings_default_has_referrals_off() {
    let d = OutreachSettings::default();
    assert!(d.referral_asset_tag.is_empty());
    assert_eq!(d.referral_after_days, 30);
    let from_empty: OutreachSettings = serde_json::from_value(json!({})).unwrap();
    assert_eq!(from_empty, d);
    assert!(OutreachSettings::AUDIT_VALUES.contains(&"referral_after_days"));
}

#[test]
fn opportunity_old_rows_still_parse_without_the_new_fields() {
    let o: Opportunity = serde_json::from_value(json!({"business": "b", "title": "t"})).unwrap();
    assert_eq!(o.won_at, None);
    assert_eq!(o.won_value_rial, None);
    assert_eq!(o.referral_asked_at, None);
    let s = schema_of::<Opportunity>();
    assert_eq!(s["properties"]["referral_asked_at"]["x-hidden"], true);
    assert_eq!(s["properties"]["won_at"]["x-hidden"], true);
    // The unit left the label: the dashboard writes it from the site's currency.
    assert_eq!(s["properties"]["won_value_rial"]["x-label"], "ارزش قرارداد");
    assert_eq!(s["properties"]["won_value_rial"]["x-money"], true);
    assert!(Opportunity::AUDIT_VALUES.contains(&"won_value_rial"));
}

#[test]
fn outreach_draft_body_is_masked_in_audit() {
    assert!(!OutreachDraft::AUDIT_VALUES.contains(&"body"));
    // The reason is free text the founder types: masked too.
    assert!(!OutreachDraft::AUDIT_VALUES.contains(&"reason"));
    assert!(OutreachDraft::AUDIT_VALUES.contains(&"asset_tag"));
    assert!(OutreachDraft::AUDIT_VALUES.contains(&"state"));
    let s = schema_of::<OutreachDraft>();
    assert_eq!(s["properties"]["outbox_id"]["x-hidden"], true);
    // The queue moves the state; the founder edits only the body.
    assert_eq!(s["properties"]["state"]["x-hidden"], true);
    assert!(s["properties"]["body"].get("x-hidden").is_none());
    assert_eq!(s["properties"]["decided_at"]["x-hidden"], true);
    assert_eq!(
        s["properties"]["channel"]["enum"],
        json!(["manual", "bale", "sms"])
    );
    assert_eq!(
        s["properties"]["state"]["enum"],
        json!([
            "draft",
            "approved",
            "queued",
            "sent",
            "failed",
            "sent_manual",
            "rejected"
        ])
    );
}

#[test]
fn settings_defaults_match_ruling_seven() {
    let d = OutreachSettings::default();
    assert_eq!(
        (
            d.daily_cap,
            d.quiet_from_hour,
            d.quiet_to_hour,
            d.recontact_days
        ),
        (20, 21, 9, 14)
    );
    assert_eq!(d.timezone, "", "the site's own zone");
    assert!(!d.cold_sms_enabled && d.optout_line.is_empty() && d.link_base.is_empty());
    assert!(!d.pulse_enabled && d.followup_asset_tag.is_empty());
    assert_eq!((d.max_followups, d.stale_days), (2, 30));
    let from_empty: OutreachSettings = serde_json::from_value(json!({})).unwrap();
    assert_eq!(from_empty, d);
}

#[test]
fn opportunity_stale_defaults_false_and_is_hidden() {
    let o: Opportunity = serde_json::from_value(json!({"business": "b", "title": "t"})).unwrap();
    assert!(!o.stale);
    assert!(Opportunity::AUDIT_VALUES.contains(&"stale"));
}

#[test]
fn settings_check_timezone_and_link_base() {
    assert!(OutreachSettings::check(&json!({"timezone": "Asia/Tehran"})).is_empty());
    assert!(OutreachSettings::check(&json!({"timezone": ""})).is_empty());
    assert_eq!(
        OutreachSettings::check(&json!({"timezone": "Mars/Base"})),
        vec![("/timezone".to_owned(), "timezone".to_owned())]
    );
    assert!(OutreachSettings::check(&json!({"link_base": "https://example.ir"})).is_empty());
    for bad in ["http://example.ir", "example.ir", "https://example.ir/?a=1"] {
        assert_eq!(
            OutreachSettings::check(&json!({ "link_base": bad })),
            vec![("/link_base".to_owned(), "format".to_owned())],
            "{bad}"
        );
    }
}

#[test]
fn settings_check_quiet_hours_and_cold_sms_rules() {
    assert_eq!(
        OutreachSettings::check(&json!({"quiet_from_hour": 9, "quiet_to_hour": 9})),
        vec![("/quiet_to_hour".to_owned(), "quiet_hours".to_owned())]
    );
    assert!(
        OutreachSettings::check(&json!({"quiet_from_hour": 21, "quiet_to_hour": 9})).is_empty()
    );
    assert_eq!(
        OutreachSettings::check(&json!({"cold_sms_enabled": true, "optout_line": " "})),
        vec![("/optout_line".to_owned(), "optout_required".to_owned())]
    );
    assert!(
        OutreachSettings::check(&json!({"cold_sms_enabled": true, "optout_line": "لغو ۱"}))
            .is_empty()
    );
    assert!(OutreachSettings::check(&json!({"cold_sms_enabled": false})).is_empty());
}

#[test]
fn acquisition_source_is_a_closed_list_that_starts_unknown() {
    let old: Opportunity = serde_json::from_value(json!({"business": "b", "title": "t"})).unwrap();
    assert_eq!(old.acquisition_source, AcquisitionSource::Unknown);
    let schema = schema_of::<Opportunity>();
    let field = &schema["properties"]["acquisition_source"];
    assert_eq!(
        field["enum"],
        json!([
            "unknown",
            "own_network",
            "referral",
            "discovery",
            "inbound_form",
            "partner",
            "other"
        ])
    );
    assert_eq!(field["x-labels"].as_array().unwrap().len(), 7);
}
