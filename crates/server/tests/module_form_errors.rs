//! A module page's form when the record's create hook refuses it: an error
//! that carries field errors is shown under its fields; every other error is
//! the plain failure page, with nothing internal in it.

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    capability::Capabilities,
    command::{CommandError, FieldErrors},
    config::Config,
    module::Module,
    sdk::{
        Ctx, Entity, ModuleBuilder, PageFuture, PageInput, PublicPage, Read, SqliteConnection,
        Value, anyhow, json,
    },
};
use karb_server::app::build_app_with;
use karb_site::SiteModule;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower::ServiceExt;

/// Never shown to a visitor.
const INTERNAL: &str = "internal-detail-of-the-hook";

#[derive(Serialize, Deserialize, JsonSchema)]
struct Note {
    #[schemars(extend("x-label" = "متن", "x-widget" = "text"))]
    text: String,
}

impl Entity for Note {
    const TYPE: &'static str = "probe_note";
    const LABEL: &'static str = "یادداشت";
    const LABEL_PLURAL: &'static str = "یادداشت‌ها";
    const TITLE_FIELD: &'static str = "text";
    const INTAKE_FIELDS: &'static [&'static str] = &["text"];

    async fn on_created(
        _tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        let field = |pointer: &str| {
            let mut e = FieldErrors::default();
            e.insert(pointer.into(), "required".into(), INTERNAL.into());
            Err(anyhow::Error::new(CommandError::Invalid(e)))
        };
        match data["text"].as_str() {
            Some("field") => field("/data/text"),
            Some("elsewhere") => field(""),
            Some("plain") => Err(anyhow::anyhow!(INTERNAL)),
            Some("other") => Err(anyhow::Error::new(CommandError::NotFound(INTERNAL.into()))),
            _ => Ok(()),
        }
    }
}

fn form(_: &mut Read, _: PageInput) -> PageFuture<'_> {
    Box::pin(async { Ok(json!({})) })
}

struct Probe;

impl Module for Probe {
    fn manifest(&self) -> &'static str {
        "id = \"probe\"\nversion = \"0.1.0\"\nlabel = \"probe\"\nkernel = \">=0.0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Note>();
        m.templates(&[(
            "probe/form.html",
            "<p>the form</p>{% if errors.text %}<p id=\"text-error\">{{ errors.text }}</p>{% endif %}",
        )]);
        m.address(PublicPage {
            path: "/probe",
            load: form,
            template: "probe/form.html",
            intake: Some("probe_note"),
        });
    }
}

async fn post(app: &Router, text: &str) -> (StatusCode, String) {
    let peer: SocketAddr = "203.0.113.7:40000".parse().unwrap();
    let res = app
        .clone()
        .oneshot(
            Request::post("/probe")
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .extension(ConnectInfo(peer))
                .body(Body::from(format!("text={text}")))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

#[tokio::test]
async fn only_field_errors_from_a_create_hook_are_shown() {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule), Box::new(Probe)];
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();

    let (status, body) = post(&app, "field").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("id=\"text-error\""), "{body}");
    assert!(!body.contains(INTERNAL), "{body}");

    // A field error that names no field, a plain error and another command
    // error are all the plain failure page.
    for text in ["elsewhere", "plain", "other"] {
        let (status, body) = post(&app, text).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{text}: {body}");
        assert!(!body.contains(INTERNAL), "{text}: {body}");
        assert!(!body.contains("the form"), "{text}: {body}");
    }
    let stored: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM probe_probe_note")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(stored, 0, "a refused record is not stored");
}
