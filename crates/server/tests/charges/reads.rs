//! The building charges' reads for a dashboard page: each says what its
//! command says, to whom the command says it.

use crate::read_site::Site;
use axum::body::Body;
use serde_json::{Value, json};

#[tokio::test]
async fn each_read_says_what_its_command_says() {
    let s = Site::new().await;
    let b = s
        .create("charges_building", json!({"title": "ساختمان نمونه"}))
        .await;
    let data = json!({"label": "۱", "building": b, "active": true});
    let unit = s.create("charges_unit", data).await;

    // Before anything is posted: answers, not errors, and nothing in them.
    let month = format!("charges.month?building={b}&month=1405-10");
    assert_eq!(
        s.given(&month).await,
        json!({"month": {"month": "1405-10", "posted": false, "expected_rial": 0,
            "received_rial": 0, "owed_rial": 0}, "owing": []})
    );
    let account = format!("charges.unit_account?unit={unit}");
    assert_eq!(
        s.given(&account).await,
        json!({"account": {"balance_rial": 0}, "lines": []})
    );
    let expenses = format!("charges.expenses?building={b}");
    assert_eq!(
        s.given(&expenses).await,
        json!({"sum": {"total_rial": 0}, "expenses": []})
    );
    assert_eq!(
        s.given("charges.leases_ending").await,
        json!({"leases": []})
    );

    let data = json!({"name": "مستأجر الف", "phone": "09120000001"});
    let tenant = s.create("charges_tenant", data).await;
    let soon = (chrono::Utc::now() + chrono::Duration::days(20)).date_naive();
    let data = json!({"unit": unit, "tenant": tenant, "from": "2026-01-01",
        "until": soon.to_string(), "rent_rial": 100_000_000});
    let lease = s.create("charges_lease", data).await;
    let input = json!({"building": b, "month": "1405-10", "shared_total_rial": 1000,
        "request_id": "request-1"});
    s.run("charges.month.post", input).await;
    let input = json!({"lease": lease, "amount_rial": 4_000_000, "paid_on": "2026-12-23",
        "method": "card", "tracking": "123456", "request_id": "request-2"});
    s.run("charges.payment.record", input).await;
    for (title, on, id) in [
        ("نظافت", "2026-12-23", "request-3"),
        ("آسانسور", "2026-11-01", "request-4"),
    ] {
        let input = json!({"building": b, "category": "other", "title": title,
            "amount_rial": 700_000, "spent_on": on, "request_id": id});
        s.run("charges.expense.add", input).await;
    }

    let said = s
        .run(
            "charges.month.view",
            json!({"building": b, "month": "1405-10"}),
        )
        .await;
    let got = s.given(&month).await;
    assert_eq!(got["owing"], said["owing"]);
    assert_eq!(got["owing"].as_array().unwrap().len(), 1);
    for (field, value) in got["month"].as_object().unwrap() {
        assert_eq!(value, &said[field], "{field}");
    }
    assert_eq!(got["month"]["received_rial"], 4_000_000);
    assert!(!got.to_string().contains("0912"), "{got}");

    let said = s.run("charges.unit.account", json!({"unit": unit})).await;
    let got = s.given(&account).await;
    assert_eq!(got["lines"], said["lines"]);
    assert!(got["lines"].as_array().unwrap().len() >= 2);
    assert_eq!(got["account"]["balance_rial"], said["balance_rial"]);

    for (query, input, n) in [
        ("", json!({"building": b}), 2),
        (
            "&month=1405-10",
            json!({"building": b, "month": "1405-10"}),
            1,
        ),
    ] {
        let said = s.run("charges.expense.list", input).await;
        let got = s.given(&format!("{expenses}{query}")).await;
        assert_eq!(got["expenses"], said["expenses"], "{query}");
        assert_eq!(got["expenses"].as_array().unwrap().len(), n, "{query}");
        assert_eq!(got["sum"]["total_rial"], said["total_rial"]);
    }

    for (query, input, n) in [
        ("", json!({}), 1),
        ("?days=30", json!({"days": 30}), 1),
        ("?days=5", json!({"days": 5}), 0),
    ] {
        let said = s.run("charges.leases.ending", input).await;
        let got = s.given(&format!("charges.leases_ending{query}")).await;
        assert_eq!(got, said, "{query}");
        assert_eq!(got["leases"].as_array().unwrap().len(), n, "{query}");
    }
}

/// The units and leases a page draws from three record lists today: the same
/// rows, in the same order, of one building only.
#[tokio::test]
async fn units_and_leases_are_what_the_page_joins_itself() {
    let s = Site::new().await;
    let mut buildings = vec![];
    for title in ["ساختمان الف", "ساختمان ب"] {
        buildings.push(s.create("charges_building", json!({"title": title})).await);
    }
    let mut units = vec![];
    for (label, b) in [("1", 0), ("2", 0), ("9", 1)] {
        let data = json!({"label": label, "building": buildings[b], "active": true});
        units.push(s.create("charges_unit", data).await);
    }
    let person = json!({"name": "مستأجر الف", "phone": "09120000001"});
    let tenant = s.create("charges_tenant", person).await;
    let day = |n: i64| (chrono::Utc::now() + chrono::Duration::days(n)).date_naive();
    let mut leases = vec![];
    for (unit, from, until, rent) in [
        (0, -90, json!(day(20).to_string()), 100_000_000),
        (1, -90, json!(day(300).to_string()), 200_000_000),
        (1, 301, Value::Null, 300_000_000),
        (2, -90, Value::Null, 400_000_000),
    ] {
        let data = json!({"unit": units[unit], "tenant": tenant, "from": day(from).to_string(),
            "until": until, "rent_rial": rent});
        leases.push((s.create("charges_lease", data).await, until));
    }

    let b = &buildings[0];
    let got = s.given(&format!("charges.units?building={b}")).await;
    let mine = [
        json!({"id": units[1], "label": "2"}),
        json!({"id": units[0], "label": "1"}),
    ];
    assert_eq!(got["units"], json!(mine));
    let lists = s.send(&s.boss, "GET", "/v1/entities/charges_unit", Body::empty());
    let (_, listed) = lists.await;
    let listed = listed["items"].as_array().unwrap().iter();
    let listed: Vec<&Value> = listed.map(|u| &u["id"]).collect();
    assert_eq!(listed, [&units[2], &units[1], &units[0]]);

    let got = s.given(&format!("charges.leases?building={b}")).await;
    let row = |n: usize, unit: &str, rent: i64, soon: bool| {
        json!({"id": leases[n].0, "unit_label": unit, "tenant_name": "مستأجر الف",
            "rent_rial": rent, "until": leases[n].1, "ends_soon": soon})
    };
    let mine = [
        row(2, "2", 300_000_000, false),
        row(1, "2", 200_000_000, false),
        row(0, "1", 100_000_000, true),
    ];
    assert_eq!(got["leases"], json!(mine));
    assert!(!got.to_string().contains("0912"), "{got}");
}

#[tokio::test]
async fn a_read_is_refused_as_its_command_is() {
    let s = Site::new().await;
    let all = [
        "charges.month?building=b&month=1405-10",
        "charges.unit_account?unit=u",
        "charges.expenses?building=b",
        "charges.leases_ending",
        "charges.units?building=b",
        "charges.leases?building=b",
    ];
    // What names nothing is a wrong field, not an empty answer.
    for name in [
        "charges.month",
        "charges.month?building=b",
        "charges.month?building=b&month=x",
        "charges.unit_account",
        "charges.unit_account?unit=",
        "charges.expenses",
        "charges.leases_ending?days=x",
        "charges.leases_ending?days=400",
        "charges.leases_ending?zz=1",
        "charges.units",
        "charges.leases",
    ] {
        assert_eq!(s.read(&s.boss, name).await.0, 422, "{name}");
    }
    for name in all {
        assert_eq!(s.read(&s.boss, name).await.0, 200, "{name}");
        assert_eq!(s.read(&s.writer, name).await.0, 403, "{name}");
        assert_eq!(s.read("", name).await.0, 401, "{name}");
    }
    let off = json!({"module": "charges", "enabled": false});
    s.run("modules.set_enabled", off).await;
    for name in all {
        let (status, out) = s.read(&s.boss, name).await;
        assert_eq!((status, &out["code"]), (404, &json!("module.disabled")));
    }
}
