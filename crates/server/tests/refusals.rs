//! A refusal through the generic commands is a 422 with a code the dashboard
//! has a sentence for, not a 500.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app;
use serde_json::{Value, json};
use tower::ServiceExt;

struct Site {
    app: Router,
    cookie: String,
    _dir: tempfile::TempDir,
}

async fn site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    // Built at run time so no secret-looking literal sits in the source.
    let pw = format!("pw-{}-refusals", std::process::id());
    create_user(&state.pool, "admin", &pw, "admin")
        .await
        .unwrap();
    let body = json!({"username": "admin", "password": pw}).to_string();
    let req = Request::builder()
        .method("POST")
        .uri("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let set = res.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = set.split(';').next().unwrap().to_owned();
    Site {
        app,
        cookie,
        _dir: dir,
    }
}

impl Site {
    async fn run(&self, command: &str, input: Value) -> (StatusCode, Value) {
        let req = Request::builder()
            .method("POST")
            .uri(format!("/v1/commands/{command}"))
            .header(header::COOKIE, &self.cookie)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(input.to_string()))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn create(&self, ty: &str, data: Value) -> String {
        let (status, out) = self
            .run(&format!("{ty}.create"), json!({ "data": data }))
            .await;
        assert!(status.is_success(), "{ty}: {status} {out}");
        out["id"].as_str().unwrap().to_owned()
    }

    async fn refused(&self, command: &str, input: Value, at: &str, code: &str) {
        let (status, out) = self.run(command, input).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{command}: {out}");
        assert_eq!(out["error_codes"][at], code, "{command}: {out}");
    }
}

#[cfg(feature = "seo")]
#[tokio::test]
async fn a_second_seo_row() {
    let s = site().await;
    let row = json!({"address": "/a", "title": "x"});
    s.create("seo_meta", row.clone()).await;
    let again = json!({ "data": row });
    s.refused("seo_meta.create", again, "/data/address", "slug.taken")
        .await;
    s.create("seo_site", json!({"name": "x", "defaults": false}))
        .await;
    let again = json!({"data": {"name": "y", "defaults": false}});
    s.refused("seo_site.create", again, "", "seo.one_site")
        .await;
}

#[cfg(feature = "redirects")]
#[tokio::test]
async fn a_redirect_that_leads_back() {
    let s = site().await;
    s.create(
        "redirects_rule",
        json!({"from": "/a", "to": "/b", "kind": "moved"}),
    )
    .await;
    let back = json!({"data": {"from": "/b", "to": "/a", "kind": "moved"}});
    s.refused("redirects_rule.create", back, "/data/to", "redirect.loop")
        .await;
}

#[tokio::test]
async fn a_piece_version_saved_twice_skipped_or_edited() {
    let s = site().await;
    let (status, out) = s
        .run(
            "settings.update",
            json!({"group": "layout", "version": 0, "value": {"enabled": true}}),
        )
        .await;
    assert!(status.is_success(), "{out}");
    let piece = json!({"type": "lib_k1_row", "version": 1, "label": "x",
        "region": "page", "schema": {"type": "object", "additionalProperties": false,
            "properties": {"title": {"type": "string", "maxLength": 80}}},
        "variants": [{"id": "card", "label": "x", "body": {"id": "title",
            "type": "heading", "props": {"text": "{{props.title}}", "level": 2}}}],
        "fixtures": [{"title": "x"}]});
    let id = s.create("composition", piece.clone()).await;
    let again = json!({ "data": piece });
    s.refused(
        "composition.create",
        again,
        "/data/version",
        "composition.taken",
    )
    .await;
    let mut skip = piece.clone();
    skip["version"] = json!(9);
    let skip = json!({ "data": skip });
    s.refused(
        "composition.create",
        skip,
        "/data/version",
        "composition.next",
    )
    .await;
    let mut other = piece;
    other["label"] = json!("y");
    let edit = json!({"id": id, "version": 1, "data": other});
    s.refused("composition.update", edit, "", "composition.immutable")
        .await;
}

#[cfg(feature = "appointments")]
#[tokio::test]
async fn a_booking_on_a_taken_time() {
    let s = site().await;
    let location = s.create("location", json!({"name": "x"})).await;
    let service = json!({"name": "x", "duration_min": 30, "location": location});
    let service = s.create("service", service).await;
    let provider = json!({"name": "x", "location": location});
    let provider = s.create("provider", provider).await;
    let booking = |code: &str| {
        json!({"service": service, "provider": provider, "location": location,
            "location_mode": "in_person", "start_at": "2026-12-20T06:00:00Z",
            "end_at": "2026-12-20T06:30:00Z", "local_date": "2026-12-20", "status": "booked",
            "tracking_code": code, "name": "x", "mobile": "09121234567", "source": "web"})
    };
    s.create("booking", booking("A1")).await;
    let again = json!({"data": booking("A2")});
    s.refused("booking.create", again, "", "slot.taken").await;
}

#[tokio::test]
async fn what_a_site_request_with_a_job_is_for() {
    let s = site().await;
    let on = json!({"module": "fleet", "enabled": true});
    let (status, out) = s.run("modules.set_enabled", on).await;
    assert!(status.is_success(), "{out}");
    let mut data = json!({"site": "x-site", "pack": "professional", "business_name": "x",
        "city": "x", "phone": "09121234567", "consent": true, "host_id": "host-1",
        "purpose": "sample",
        "job_id": "0123456789abcdef0123456789abcdef"});
    let id = s.create("fleet_site_request", data.clone()).await;
    data["purpose"] = json!("client");
    let edit = json!({"id": id, "version": 1, "data": data});
    s.refused("fleet_site_request.update", edit, "", "fleet.purpose_fixed")
        .await;
}
