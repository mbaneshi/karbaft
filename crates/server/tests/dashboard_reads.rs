//! A module's dashboard reads (`m.dashboard`): whoever may read the record
//! gets every field `/v1/entities` gives, unmasked; whoever may not gets
//! nothing, not a row, a count or a title.
#![cfg(all(feature = "leads", feature = "shop", feature = "appointments"))]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    ctx::Ctx,
    module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

/// A password made at run time from the process id and the clock.
fn password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("p{}-{nanos:x}", std::process::id())
}

struct T {
    app: Router,
    state: AppState,
    admin: Ctx,
    _dir: tempfile::TempDir,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    let admin = create_user(&state.pool, "admin", &password(), "admin")
        .await
        .unwrap();
    T {
        app,
        state,
        admin: Ctx::system(admin),
        _dir: dir,
    }
}

impl T {
    async fn create(&self, type_: &str, data: Value) -> String {
        let command = format!("{type_}.create");
        let out = self
            .state
            .commands
            .run(&self.admin, &command, json!({ "data": data }))
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"));
        out["id"].as_str().unwrap().to_owned()
    }

    /// The session cookie of a new user whose one role holds `perms`.
    async fn sign_in(&self, role: &str, perms: &[&str]) -> String {
        sqlx::query("INSERT INTO roles (id, name, perms) VALUES (?1, ?1, ?2)")
            .bind(role)
            .bind(serde_json::to_string(perms).unwrap())
            .execute(&self.state.pool)
            .await
            .unwrap();
        let pw = password();
        create_user(&self.state.pool, role, &pw, role)
            .await
            .unwrap();
        let body = json!({"username": role, "password": pw}).to_string();
        let req = Request::post("/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap();
        let res = self.app.clone().oneshot(req).await.unwrap();
        let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
        cookie.split(';').next().unwrap().to_owned()
    }

    async fn get(&self, uri: &str, cookie: &str) -> (StatusCode, String) {
        let r = Request::get(uri).header(header::COOKIE, cookie);
        let res = self
            .app
            .clone()
            .oneshot(r.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = res.status();
        let b = res.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8_lossy(&b).into_owned())
    }

    async fn json(&self, uri: &str, cookie: &str) -> Value {
        let (s, body) = self.get(uri, cookie).await;
        assert_eq!(s, StatusCode::OK, "{uri}: {body}");
        serde_json::from_str(&body).unwrap()
    }
}

struct Seed {
    cases: String,
    branch: String,
}

/// Six products in two categories (two sold out, one of them a draft), two
/// people who take bookings.
async fn seed(t: &T) -> Seed {
    let category = |name: &str, slug: &str| json!({"name": name, "slug": slug, "position": 1, "published": true, "attributes": []});
    let cases = t.create("shop_category", category("قاب", "cases")).await;
    let cables = t.create("shop_category", category("کابل", "cables")).await;
    for i in 0..6 {
        let data = json!({
            "name": format!("کالای {i}"), "slug": format!("p-{i}"), "code": format!("C{i}"),
            "category": if i < 2 { &cables } else { &cases }, "price_rial": i * 1000,
            "in_stock": i % 3 != 0, "photos": [], "attributes": [], "published": i != 3
        });
        t.create("shop_product", data).await;
    }
    let branch = t
        .create(
            "location",
            json!({"name": "شعبهٔ مرکزی", "address": "نشانی", "phone": "02100000000"}),
        )
        .await;
    for name in ["دکتر نشانگر", "دکتر دومی"] {
        t.create(
            "provider",
            json!({"name": name, "title": "متخصص", "location": branch, "active": true}),
        )
        .await;
    }
    Seed { cases, branch }
}

const PRODUCTS: &str = "/v1/reads/shop.product_list";
const PEOPLE: &str = "/v1/reads/appointments.provider_list";

/// `{id: data}` of a list answer.
fn by_id(list: &Value) -> std::collections::BTreeMap<String, Value> {
    list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| (r["id"].as_str().unwrap().to_owned(), r["data"].clone()))
        .collect()
}

#[tokio::test]
async fn who_may_read_the_record_gets_every_field_unmasked() {
    let t = setup().await;
    let s = seed(&t).await;
    let desk = t
        .sign_in(
            "desk",
            &[
                "shop_product:read",
                "shop_category:read",
                "provider:read",
                "location:read",
            ],
        )
        .await;
    for (read, type_, titles) in [
        (PRODUCTS, "shop_product", &s.cases),
        (PEOPLE, "provider", &s.branch),
    ] {
        let got = t.json(read, &desk).await;
        let entities = t
            .json(&format!("/v1/entities/{type_}?limit=50"), &desk)
            .await;
        assert_eq!(
            by_id(&got),
            by_id(&entities),
            "{read}: the same fields as /v1/entities"
        );
        assert_eq!(got["ref_titles"], entities["ref_titles"], "{read}");
        assert!(
            got["ref_titles"][titles.as_str()].is_string(),
            "{read}: {got}"
        );
        assert!(got.get("count").is_none(), "{read}: counted unasked");
    }
    // Newest first, and the two numbers of a narrowed list.
    let got = t.json(&format!("{PRODUCTS}?count=true"), &desk).await;
    assert_eq!(
        (got["count"].as_i64(), got["total"].as_i64()),
        (Some(6), Some(6))
    );
    assert_eq!(got["items"][0]["data"]["slug"], "p-5");
    let narrowed = format!(
        "{PRODUCTS}?count=true&where=%7B%22category%22%3A%22{}%22%2C%22in_stock%22%3Atrue%7D",
        s.cases
    );
    let got = t.json(&narrowed, &desk).await;
    assert_eq!(
        (got["count"].as_i64(), got["total"].as_i64()),
        (Some(3), Some(6)),
        "{got}"
    );
    assert_eq!(got["items"].as_array().unwrap().len(), 3);
    // The data browser still masks what it masked.
    let raw = t
        .json("/v1/daftar/tables/appointments_provider/rows", &desk)
        .await;
    assert_eq!(raw["rows"][0]["cells"]["data.name"]["state"], "masked");
    // A filter the read does not declare, or a shape it does not take.
    for bad in [
        "where=%7B%22name%22%3A%22x%22%7D",
        "where=%7B%22category%22%3A%5B1%5D%7D",
        "where=nonsense",
    ] {
        let (status, body) = t.get(&format!("{PRODUCTS}?{bad}"), &desk).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}: {body}");
    }
    // Every screen a module gives is served, and names its reads.
    let dash = t.json("/v1/dashboard", &desk).await;
    assert_eq!(dash["screens"].as_array().unwrap().len(), 2);
    assert_eq!(dash["reads"].as_array().unwrap().len(), 2);
    // The words of every key, in the reader's language; the schema keeps the key.
    for (lang, word) in [
        ("fa", "ناموجود"),
        ("en", "Out of stock"),
        ("pt", "Esgotado"),
    ] {
        let dash = t.json(&format!("/v1/dashboard?lang={lang}"), &desk).await;
        assert_eq!(dash["words"]["shop.out_of_stock"], word);
        let words = dash["words"].as_object().unwrap();
        assert!(words.values().all(|w| w != "??"), "{words:?}");
        assert!(words.contains_key("shop.ask_price"));
    }
}

#[tokio::test]
async fn who_may_not_read_the_record_gets_nothing_of_it() {
    let t = setup().await;
    let s = seed(&t).await;
    // May read products, not providers, and not the categories they point at.
    let seller = t.sign_in("seller", &["shop_product:read"]).await;
    let got = t.json(&format!("{PRODUCTS}?count=true"), &seller).await;
    assert_eq!(got["count"], 6);
    // The declarations too: only what the caller may read.
    let dash = t.json("/v1/dashboard", &seller).await;
    let names: Vec<&Value> = dash["reads"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| &r["name"])
        .collect();
    assert_eq!(names, [&json!("shop.product_list")], "{dash}");
    assert_eq!(dash["screens"].as_array().unwrap().len(), 1);
    assert!(!dash.to_string().contains("provider"), "{dash}");
    assert_eq!(
        got["ref_titles"],
        json!({}),
        "a title of a record the role may not read"
    );
    let body = got.to_string();
    assert!(!body.contains("قاب"), "{body}");

    let after = "%5B%22z%22%2C%22z%22%5D";
    let tries = [
        PEOPLE.to_owned(),
        format!("{PEOPLE}?count=true"),
        format!("{PEOPLE}?q=%D8%AF%DA%A9%D8%AA%D8%B1&count=true"),
        format!(
            "{PEOPLE}?where=%7B%22location%22%3A%22{}%22%7D&count=true",
            s.branch
        ),
        format!("{PEOPLE}?where=%7B%22name%22%3A%22x%22%7D"),
        format!("{PEOPLE}?after={after}"),
        "/v1/entities/provider".to_owned(),
    ];
    let none = t.sign_in("nobody", &[]).await;
    for (who, extra) in [
        (&seller, vec![]),
        (
            &none,
            vec![PRODUCTS.to_owned(), format!("{PRODUCTS}?count=true")],
        ),
    ] {
        for uri in tries.iter().chain(&extra) {
            let (status, body) = t.get(uri, who).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{uri}: {body}");
            for secret in ["دکتر", "کالای", "count", "total", "items"] {
                assert!(!body.contains(secret), "{uri}: {body}");
            }
        }
    }
    for uri in [PRODUCTS, PEOPLE, "/v1/dashboard"] {
        let (status, _) = t.get(uri, "karb_session=none").await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{uri}");
    }
}
