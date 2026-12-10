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

/// The contact retention rule against real SQLite tables of the engine's
/// entity shape (`id, data, version, search_key, created_at, updated_at`).
#[tokio::test]
async fn contact_retention_rule() {
    use sqlx::sqlite::SqlitePoolOptions;
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    for t in [
        "crm_crm_business",
        "crm_crm_contact",
        "crm_crm_opportunity",
        "crm_crm_activity",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "CREATE TABLE {t} (id TEXT PRIMARY KEY, data TEXT NOT NULL, version INTEGER NOT NULL,
             search_key TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL)"
        )))
        .execute(&pool)
        .await
        .unwrap();
    }
    let old = "2024-01-01T00:00:00.000Z";
    let recent = "2026-11-01T00:00:00.000Z";
    let cutoff = "2024-12-10T00:00:00.000Z"; // now (2026-12-10) minus 730 days
    let put = |t: &'static str, id: &'static str, data: Value, at: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "INSERT INTO {t} VALUES (?, ?, 1, '', ?, ?)"
            )))
            .bind(id)
            .bind(data.to_string())
            .bind(old)
            .bind(at)
            .execute(&pool)
            .await
            .unwrap();
        }
    };
    // A: lost two years ago, nothing since → erased.
    put(
        "crm_crm_opportunity",
        "oa",
        json!({"business": "a", "stage": "lost"}),
        old,
    )
    .await;
    put("crm_crm_contact", "ca", json!({"business": "a"}), old).await;
    // B: an open deal touched last month → kept.
    put(
        "crm_crm_opportunity",
        "ob",
        json!({"business": "b", "stage": "demo"}),
        recent,
    )
    .await;
    put("crm_crm_contact", "cb", json!({"business": "b"}), old).await;
    // C: the deal is idle but an activity was logged last month → kept.
    put(
        "crm_crm_opportunity",
        "oc",
        json!({"business": "c", "stage": "meeting"}),
        old,
    )
    .await;
    put(
        "crm_crm_activity",
        "ac",
        json!({"opportunity": "oc"}),
        recent,
    )
    .await;
    put("crm_crm_contact", "cc", json!({"business": "c"}), old).await;
    // D: an idle business, but the contact itself was edited recently → kept.
    put("crm_crm_contact", "cd", json!({"business": "d"}), recent).await;
    // E: no opportunity at all, idle 24 months → erased.
    put("crm_crm_contact", "ce", json!({"business": "e"}), old).await;

    let ids: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT t.id FROM crm_crm_contact t WHERE t.created_at < ?1 AND ({CONTACT_RETENTION_WHERE}) ORDER BY t.id"
    )))
    .bind(cutoff)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(ids, vec!["ca", "ce"]);
    assert_eq!(CONTACT_RETENTION_DAYS, 730);
}
