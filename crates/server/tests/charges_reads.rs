//! The building charges' reads for a dashboard page: each says what its
//! command says, to whom the command says it.
#![cfg(feature = "charges")]

use axum::{
    Router,
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app;
use serde_json::{Value, json};
use tower::ServiceExt;

struct Site {
    _dir: tempfile::TempDir,
    app: Router,
    boss: String,
    writer: String,
}

impl Site {
    async fn new() -> Site {
        let dir = tempfile::tempdir().unwrap();
        let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
        let mut cookies = vec![];
        for (user, role) in [("boss", "admin"), ("writer", "writer")] {
            create_user(&state.pool, user, "pw-123456", role)
                .await
                .unwrap();
            let body = json!({"username": user, "password": "pw-123456"});
            let req = Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap();
            let res = app.clone().oneshot(req).await.unwrap();
            let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
            cookies.push(cookie.split(';').next().unwrap().to_owned());
        }
        let (writer, boss) = (cookies.pop().unwrap(), cookies.pop().unwrap());
        Site {
            _dir: dir,
            app,
            boss,
            writer,
        }
    }

    async fn send(&self, who: &str, method: &str, uri: &str, body: Body) -> (u16, Value) {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::COOKIE, who)
            .header(header::CONTENT_TYPE, "application/json")
            .body(body)
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status().as_u16();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn run(&self, command: &str, input: Value) -> Value {
        let uri = format!("/v1/commands/{command}");
        let body = Body::from(input.to_string());
        let (status, out) = self.send(&self.boss, "POST", &uri, body).await;
        assert_eq!(status, 200, "{command}: {out}");
        out
    }

    async fn create(&self, type_: &str, data: Value) -> String {
        let out = self
            .run(&format!("{type_}.create"), json!({"data": data}))
            .await;
        out["id"].as_str().unwrap().to_owned()
    }

    async fn read(&self, who: &str, name: &str) -> (u16, Value) {
        let uri = format!("/v1/reads/{name}");
        self.send(who, "GET", &uri, Body::empty()).await
    }

    async fn given(&self, name: &str) -> Value {
        let (status, out) = self.read(&self.boss, name).await;
        assert_eq!(status, 200, "{name}: {out}");
        out
    }
}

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

#[tokio::test]
async fn a_read_is_refused_as_its_command_is() {
    let s = Site::new().await;
    let all = [
        "charges.month?building=b&month=1405-10",
        "charges.unit_account?unit=u",
        "charges.expenses?building=b",
        "charges.leases_ending",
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
