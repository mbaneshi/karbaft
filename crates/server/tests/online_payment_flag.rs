//! A module's page loader learns whether the site takes payments online, and
//! nothing else about the gateway.

use axum::{body::Body, extract::ConnectInfo, http::Request};
use http_body_util::BodyExt;
use karb_core::{
    capability::{Capabilities, FakePayments},
    config::Config,
    module::{Module, ModuleBuilder},
    module_db::Read,
    public_page::{PageFuture, PageInput, PublicPage},
    site::SiteModule,
};
use karb_server::app::build_app_with;
use serde_json::json;
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceExt;

fn load(_: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let online = if input.online_payment { "on" } else { "off" };
        Ok(json!({ "online": online }))
    })
}

struct Flag;

impl Module for Flag {
    fn manifest(&self) -> &'static str {
        "id = \"payflag\"\nversion = \"0.1.0\"\nlabel = \"flag\"\nkernel = \">=0.0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.templates(&[("payflag/page.html", "online:{{ data.online }}")]);
        m.public_page(PublicPage {
            path: "/payflag",
            load,
            template: "payflag/page.html",
            intake: None,
        });
    }
}

async fn page(caps: Capabilities) -> String {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule), Box::new(Flag)];
    let (app, _state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let mut req = Request::get("/payflag").body(Body::empty()).unwrap();
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 9))));
    let res = app.oneshot(req).await.unwrap();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(body.to_vec()).unwrap()
}

#[tokio::test]
async fn a_page_loader_learns_whether_online_payment_is_on() {
    assert_eq!(page(Capabilities::default()).await, "online:off");
    let caps = Capabilities::default().with_payments(Arc::new(FakePayments::default()));
    assert_eq!(page(caps).await, "online:on");
}
