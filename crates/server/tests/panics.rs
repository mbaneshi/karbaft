//! A handler that panics is a fault of ours: the caller gets a 500 that says
//! nothing of it, and the next request is answered.

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::config::Config;
use karb_core::module::{Module, ModuleBuilder};
use karb_core::sdk::{Address, Answer, Method as Asks, PublicPage, Refuse, Who, async_trait, json};
use karb_server::app::build_app_with;
use tower::ServiceExt;

const SAID: &str = "a secret of the panic";

/// Panics when asked; `.0` is where, `.1` how.
struct Falls(&'static str, Asks);

#[async_trait]
impl Address for Falls {
    fn path(&self) -> &'static str {
        self.0
    }
    fn who(&self) -> Who {
        Who::Visitor("falls:see")
    }
    fn method(&self) -> Asks {
        self.1
    }
    async fn answer(&self, req: karb_core::sdk::Request) -> Result<Answer, Refuse> {
        assert!(req.param("how") != "badly", "{SAID}");
        Ok(Answer::Data {
            status: 200,
            body: json!({"well": true}),
        })
    }
}

struct Fallen;

impl Module for Fallen {
    fn manifest(&self) -> &'static str {
        "id = \"falls\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(Falls("/v1/falls/{how}", Asks::Get));
        m.address(Falls("/falls/{how}", Asks::Get));
        m.address(Falls("/falls/{how}", Asks::Post));
        m.address(PublicPage {
            path: "/falling",
            load: |_, _| Box::pin(async { panic!("{SAID}") }),
            template: "falls/page.html",
            intake: None,
        });
        m.templates(&[("falls/page.html", "x")]);
    }
}

async fn ask(app: &Router, method: Method, uri: &str) -> (StatusCode, String, String) {
    let req = Request::builder().method(method).uri(uri);
    let res = app
        .clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let kind = res.headers().get(header::CONTENT_TYPE);
    let kind = kind.map_or("", |v| v.to_str().unwrap()).to_owned();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, kind, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::test]
async fn a_panic_is_a_500_that_says_nothing_and_the_next_request_works() {
    let dir = tempfile::tempdir().unwrap();
    let mut modules = karb_modules::all();
    modules.push(Box::new(Fallen));
    let config = Config::minimal(dir.path());
    let built = build_app_with(config, modules, Default::default()).await;
    let (app, _state) = built.unwrap();
    for (method, uri, kind, next) in [
        (Method::GET, "/v1/falls/badly", "json", "/v1/falls/well"),
        (Method::GET, "/falls/badly", "text/html", "/falls/well"),
        (Method::POST, "/falls/badly", "text/html", "/falls/well"),
        (Method::GET, "/falling", "text/html", "/"),
    ] {
        let (status, sent_as, body) = ask(&app, method.clone(), uri).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{method} {uri}");
        assert!(sent_as.contains(kind), "{method} {uri}: {sent_as}");
        assert!(!body.is_empty(), "{method} {uri}");
        for told in [SAID, "panic", "badly", "falls"] {
            assert!(!body.contains(told), "{method} {uri} tells {told}: {body}");
        }
        let (status, _, body) = ask(&app, Method::GET, next).await;
        assert_eq!(status, StatusCode::OK, "{next}: {body}");
    }
}
