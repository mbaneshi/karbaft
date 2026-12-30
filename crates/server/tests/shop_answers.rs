//! What the server says from the shop's own tables, held before the shop
//! module answers it through a door: the two setup steps and the sample text
//! still unreplaced, with the shop on, off, holding only a pack's samples, and
//! in a build that leaves it out.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::Capabilities,
    config::Config,
    module::{Module, ModuleBuilder},
    owner_work::Missing,
    sdk::{OwnerStep, Readiness, async_trait},
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use tower::ServiceExt;

struct Site {
    app: Router,
    state: AppState,
    owner: String,
    _dir: tempfile::TempDir,
}

async fn call(app: &Router, cookie: &str, method: &str, uri: &str, body: Value) -> Value {
    let req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&bytes);
    assert_eq!(status, StatusCode::OK, "{method} {uri}: {text}");
    serde_json::from_slice(&bytes).unwrap()
}

async fn site() -> Site {
    site_with(None).await
}

async fn site_with(extra: Option<Box<dyn Module>>) -> Site {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    modules.extend(extra);
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    // Made at run time: no literal password in a test.
    let pass = dir.path().display().to_string();
    create_user(&state.pool, "owner", &pass, "admin")
        .await
        .unwrap();
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "owner", "password": pass}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(res.status().is_success());
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    let owner = cookie.split(';').next().unwrap().to_owned();
    Site {
        app,
        state,
        owner,
        _dir: dir,
    }
}

impl Site {
    /// The setup step `key`, if the list holds it.
    async fn step(&self, key: &str) -> Option<Value> {
        let body = call(&self.app, &self.owner, "GET", "/v1/onboarding", json!({})).await;
        let steps = body["steps"].as_array().unwrap();
        steps.iter().find(|s| s["key"] == key).cloned()
    }

    /// The sample lines from the shop's records.
    async fn samples(&self) -> Vec<String> {
        let all = karb_server::pack::sample_strings(&self.state)
            .await
            .unwrap();
        all.into_iter()
            .filter(|l| l.starts_with("  category ") || l.starts_with("  product "))
            .collect()
    }
}

#[cfg(feature = "shop")]
mod with_the_shop {
    use super::*;

    impl Site {
        async fn create(&self, kind: &str, data: Value) -> String {
            let uri = format!("/v1/entities/{kind}");
            let got = call(&self.app, &self.owner, "POST", &uri, json!({"data": data})).await;
            got["id"].as_str().unwrap().to_owned()
        }

        /// A published category holding a published product, both with sample
        /// words; written as a pack writes them when `sample`.
        async fn goods(&self, sample: bool) {
            let cat = self
                .create(
                    "shop_category",
                    json!({"name": "گروه (نمونه)", "slug": "c1", "position": 1,
                        "attributes": [], "published": true}),
                )
                .await;
            self.create(
                "shop_product",
                json!({"name": "کالا (نمونه)", "slug": "p1", "code": "p1", "category": cat,
                    "price_rial": 1_000_000_i64, "in_stock": true, "photos": [],
                    "description": "", "attributes": [], "published": true}),
            )
            .await;
            if !sample {
                return;
            }
            for table in ["shop_shop_category", "shop_shop_product"] {
                let sql =
                    format!("UPDATE {table} SET created_by = 'system', updated_by = 'system'");
                sqlx::query(sqlx::AssertSqlSafe(sql))
                    .execute(&self.state.pool)
                    .await
                    .unwrap();
            }
        }

        async fn delivery_and_payment(&self, delivery: bool, payment: bool) {
            if delivery {
                self.create(
                    "shop_delivery_method",
                    json!({"name": "تحویل حضوری", "price_rial": 0, "position": 1,
                        "active": true}),
                )
                .await;
            }
            if payment {
                self.create(
                    "shop_settings",
                    json!({"key": "site", "on_delivery": true, "card": false,
                        "card_number": "", "card_holder": "", "after_note": ""}),
                )
                .await;
            }
        }

        async fn switch_off(&self) {
            self.switch(false).await;
        }

        async fn switch(&self, enabled: bool) {
            call(
                &self.app,
                &self.owner,
                "POST",
                "/v1/commands/modules.set_enabled",
                json!({"module": "shop", "enabled": enabled}),
            )
            .await;
        }
    }

    fn delivery(done: bool, href: &str) -> Value {
        json!({"key": "delivery", "done": done, "review": false, "href": href,
            "skippable": true})
    }

    fn first_product(done: bool) -> Value {
        json!({"key": "first_product", "done": done, "review": false,
            "href": "/shop/products/new", "skippable": true})
    }

    const SAMPLES: [&str; 2] = ["  category c1: گروه (نمونه)", "  product p1: کالا (نمونه)"];

    #[tokio::test]
    async fn the_delivery_step_leads_to_what_is_still_missing() {
        for (has_delivery, has_payment, done, href) in [
            (false, false, false, "/shop/delivery"),
            (true, false, false, "/shop/settings"),
            (false, true, false, "/shop/delivery"),
            (true, true, true, "/shop/delivery"),
        ] {
            let s = site().await;
            s.delivery_and_payment(has_delivery, has_payment).await;
            assert_eq!(s.step("delivery").await, Some(delivery(done, href)));
        }
    }

    #[tokio::test]
    async fn a_shop_that_is_on_counts_the_owners_own_product() {
        let s = site().await;
        assert_eq!(s.step("first_product").await, Some(first_product(false)));
        assert!(s.samples().await.is_empty());
        s.goods(false).await;
        assert_eq!(s.step("first_product").await, Some(first_product(true)));
        assert_eq!(s.samples().await, SAMPLES);
    }

    #[tokio::test]
    async fn a_packs_samples_are_not_the_owners_product() {
        let s = site().await;
        s.goods(true).await;
        assert_eq!(s.step("first_product").await, Some(first_product(false)));
        assert_eq!(s.samples().await, SAMPLES);
    }

    #[tokio::test]
    async fn a_shop_that_is_off_has_no_steps_and_still_lists_its_samples() {
        let s = site().await;
        s.delivery_and_payment(true, true).await;
        s.goods(false).await;
        s.switch_off().await;
        assert_eq!(s.step("delivery").await, None);
        assert_eq!(s.step("first_product").await, None);
        assert_eq!(s.samples().await, SAMPLES);
    }

    #[tokio::test]
    async fn a_shop_switched_on_later_says_its_steps_again() {
        let s = site().await;
        s.switch_off().await;
        assert_eq!(s.step("delivery").await, None);
        s.switch(true).await;
        assert_eq!(
            s.step("delivery").await,
            Some(delivery(false, "/shop/delivery"))
        );
        assert_eq!(s.step("first_product").await, Some(first_product(false)));
    }

    /// The order of the two among the other steps, which the owner sees.
    #[tokio::test]
    async fn the_two_steps_stand_where_they_did() {
        let s = site().await;
        let body = call(&s.app, &s.owner, "GET", "/v1/onboarding", json!({})).await;
        let keys: Vec<&str> = body["steps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["key"].as_str().unwrap())
            .collect();
        assert_eq!(
            keys,
            [
                "name",
                "contact",
                "logo",
                "privacy",
                "first_product",
                "delivery",
                "first_post"
            ]
        );
    }
}

/// Booking's records, which a pack fills too: listed with booking on or off.
#[cfg(feature = "appointments")]
#[tokio::test]
async fn bookings_samples_are_listed_locations_providers_then_services() {
    let s = site().await;
    let create = async |kind: &str, data: Value| {
        let uri = format!("/v1/entities/{kind}");
        let got = call(&s.app, &s.owner, "POST", &uri, json!({"data": data})).await;
        got["id"].as_str().unwrap().to_owned()
    };
    let loc = create(
        "location",
        json!({"name": "مطب (نمونه)", "timezone": "Asia/Tehran"}),
    )
    .await;
    create(
        "service",
        json!({"name": "ویزیت (نمونه)", "duration_min": 30, "location": loc}),
    )
    .await;
    create("provider", json!({"name": "دکتر (نمونه)", "location": loc})).await;
    for enabled in [true, false] {
        call(
            &s.app,
            &s.owner,
            "POST",
            "/v1/commands/modules.set_enabled",
            json!({"module": "appointments", "enabled": enabled}),
        )
        .await;
        let lines = karb_server::pack::sample_strings(&s.state).await.unwrap();
        let kinds: Vec<&str> = lines
            .iter()
            .filter_map(|l| l.split_whitespace().next())
            .filter(|k| ["location", "provider", "service"].contains(k))
            .collect();
        assert_eq!(kinds, ["location", "provider", "service"], "{lines:?}");
    }
}

/// A record a pack may fill is read whole by the delivery check, so none that
/// holds personal data may say so.
#[cfg(all(feature = "shop", feature = "appointments"))]
#[tokio::test]
async fn five_record_types_carry_sample_text_and_none_holds_personal_data() {
    let s = site().await;
    let listed = s.state.modules.list();
    let mut marked: Vec<&str> = (listed.as_array().unwrap().iter())
        .flat_map(|m| m["entities"].as_array().unwrap())
        .filter(|e| e["schema"]["x-sample-text"] == true)
        .map(|e| e["type"].as_str().unwrap())
        .collect();
    marked.sort_unstable();
    assert_eq!(
        marked,
        [
            "location",
            "provider",
            "service",
            "shop_category",
            "shop_product"
        ]
    );
    for type_ in marked {
        let def = s.state.modules.entity(type_).unwrap();
        assert!(!def.is_intake() && def.retention_days.is_none(), "{type_}");
    }
}

/// Each module's steps lead inside the dashboard, and no two share a key.
#[tokio::test]
async fn module_steps_stay_in_the_dashboard_and_keys_are_said_once() {
    let s = site().await;
    let mut keys = Vec::new();
    for (module, work) in s.state.modules.readiness() {
        for step in work.owner_steps().await.unwrap() {
            let (key, href) = (step.key, step.href);
            let inside = href.starts_with('/') && !href.starts_with("//");
            assert!(inside && !href.contains(':'), "{module}: {href}");
            assert!(!keys.contains(&key), "{module}: {key}");
            keys.push(key);
        }
    }
}

/// A module of the test's own, saying one step of each kind.
struct Says;

#[async_trait]
impl Readiness for Says {
    async fn missing(&self) -> anyhow::Result<Missing> {
        Ok(Missing::Nothing)
    }

    async fn owner_steps(&self) -> anyhow::Result<Vec<OwnerStep>> {
        Ok(vec![
            OwnerStep::open("says_open", "/open"),
            OwnerStep::seeded("says_seeded", "/seeded"),
            OwnerStep::done("says_done", "/done").skippable(),
        ])
    }
}

impl Module for Says {
    fn manifest(&self) -> &'static str {
        "id = \"says\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.0.1\""
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.readiness(|_db| Says);
    }
}

#[tokio::test]
async fn an_open_a_sample_and_a_done_step_are_told_apart_and_go_when_the_module_is_off() {
    let s = site_with(Some(Box::new(Says))).await;
    let row = |key: &str, done: bool, review: bool, skippable: bool| {
        let href = format!("/{}", &key[5..]);
        json!({"key": key, "done": done, "review": review, "href": href,
            "skippable": skippable})
    };
    for (key, done, review, skippable) in [
        ("says_open", false, false, false),
        ("says_seeded", false, true, false),
        ("says_done", true, false, true),
    ] {
        let want = Some(row(key, done, review, skippable));
        assert_eq!(s.step(key).await, want);
    }
    call(
        &s.app,
        &s.owner,
        "POST",
        "/v1/commands/modules.set_enabled",
        json!({"module": "says", "enabled": false}),
    )
    .await;
    assert_eq!(s.step("says_seeded").await, None);
}

#[cfg(not(feature = "shop"))]
mod without_the_shop {
    use super::*;

    /// A database that a build with the shop used before: its row says the
    /// shop is on, and its table holds a sample.
    #[tokio::test]
    async fn a_build_without_the_shop_answers_from_what_was_left() {
        let s = site().await;
        assert_eq!(s.step("delivery").await, None);
        assert_eq!(s.step("first_product").await, None);
        for sql in [
            "CREATE TABLE shop_shop_product (data TEXT, created_by TEXT, updated_by TEXT)",
            "INSERT INTO shop_shop_product VALUES ('{\"slug\":\"p1\",\"name\":\"(نمونه)\"}', 'u', 'u')",
            "INSERT OR REPLACE INTO site_modules (module, enabled, updated_at) VALUES ('shop', 1, '')",
        ] {
            sqlx::query(sql).execute(&s.state.pool).await.unwrap();
        }
        assert_eq!(s.step("delivery").await, None);
        // No module here says a step, whatever the old row of switches holds.
        assert_eq!(s.step("first_product").await, None);
        assert!(s.samples().await.is_empty());
    }
}
