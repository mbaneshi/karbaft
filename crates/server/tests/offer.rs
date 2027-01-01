//! The offer of a deal (module crm): a draft answers to no address; a person
//! makes it ready; the client reads the frozen text and presses the one
//! button, which puts the call on the day's list; a date or a withdrawal
//! closes it; it goes with its deal. Names, price and words are invented.
#![cfg(feature = "leads")]

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, create_user},
    config::Config,
    ctx::Ctx,
    module::Module,
};
use karb_server::app::{AppState, build_app_with};
use karb_site::SiteModule;
use serde_json::{Value, json};
use tower::ServiceExt;

/// Nobody could mistake it for a real price.
const PRICE_RIAL: i64 = 12_345_670;

struct T {
    app: Router,
    state: AppState,
    admin: String,
    _dir: tempfile::TempDir,
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

impl T {
    async fn new() -> T {
        let dir = tempfile::tempdir().unwrap();
        let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        modules.extend(karb_modules::all());
        let (app, state) = build_app_with(Config::minimal(dir.path()), modules, Default::default())
            .await
            .unwrap();
        // The first pass only starts the bookmarks: an event from before it is
        // never followed, and on a slow machine a press can overtake it.
        let job = Ctx::system(Actor::job(&["subscription:system"]));
        let scan = state.commands.run(&job, "subscription.scan", json!({}));
        scan.await.unwrap();
        // A run-time password: no secret literal in the source.
        let password = format!("{:x}{:x}", rand::random::<u64>(), rand::random::<u64>());
        create_user(&state.pool, "admin", &password, "admin")
            .await
            .unwrap();
        let req = Request::post("/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({"username": "admin", "password": password}).to_string(),
            ))
            .unwrap();
        let (status, headers, _) = send(&app, req).await;
        assert!(status.is_success(), "login: {status}");
        let admin = headers[header::SET_COOKIE]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned();
        T {
            app,
            state,
            admin,
            _dir: dir,
        }
    }

    async fn api(&self, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
        let req = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::COOKIE, &self.admin)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let (status, _, text) = send(&self.app, req).await;
        (status, serde_json::from_str(&text).unwrap_or(Value::Null))
    }

    async fn run(&self, command: &str, input: Value) -> Value {
        let (status, out) = self
            .api("POST", &format!("/v1/commands/{command}"), input)
            .await;
        assert!(status.is_success(), "{command}: {status} {out}");
        out
    }

    async fn create(&self, ty: &str, data: Value) -> String {
        let (status, out) = self
            .api(
                "POST",
                &format!("/v1/entities/{ty}"),
                json!({ "data": data }),
            )
            .await;
        assert!(status.is_success(), "create {ty}: {status} {out}");
        out["id"].as_str().unwrap().to_owned()
    }

    async fn get(&self, uri: &str) -> (StatusCode, HeaderMap, String) {
        send(&self.app, Request::get(uri).body(Body::empty()).unwrap()).await
    }

    async fn press(&self, path: &str) -> StatusCode {
        let req = Request::post(path)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header("sec-fetch-site", "same-origin")
            .body(Body::from("website=&from=search"))
            .unwrap();
        let (status, _, _) = send(&self.app, req).await;
        // What the server's ten-second job does, then the jobs it scheduled.
        let job = Ctx::system(Actor::job(&["subscription:system"]));
        self.state
            .commands
            .run(&job, "subscription.scan", json!({}))
            .await
            .unwrap();
        while self.state.jobs.run_due().await.unwrap() > 0 {}
        // The site's own runner works beside this one: a job it has taken is
        // waited for, or the test looks before its work is done.
        for _ in 0..400 {
            let taken: i64 =
                sqlx::query_scalar("SELECT COUNT(*) FROM job_once WHERE status = 'running'")
                    .fetch_one(&self.state.pool)
                    .await
                    .unwrap();
            if taken == 0 {
                return status;
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        panic!("a run-once job never ended");
    }

    /// A business, its deal and a draft offer for it.
    async fn draft(&self) -> (String, String, i64) {
        let business = self
            .create(
                "crm_business",
                json!({"name": "آرایشگاه نمونهٔ خیالی", "category": "salon", "phone": "07100000000",
                       "website": "https://sample.example"}),
            )
            .await;
        let deal = self
            .create(
                "crm_opportunity",
                json!({"business": business, "title": "سایت نمونه", "stage": "responded",
                       "demo_url": "https://sample.example/preview"}),
            )
            .await;
        // A look at their front page, of today: the finding the page may say.
        self.create(
            "crm_site_audit",
            json!({"business": business, "status": "ok", "site": "sample.example",
                   "https": true, "mobile": false, "booking": true, "contact": true, "score": 70,
                   "checked_at": chrono::Utc::now().to_rfc3339()}),
        )
        .await;
        let out = self
            .run(
                "crm.offer.save",
                json!({"opportunity": deal, "what_we_do": "یک سایت خیالی می‌سازیم",
                       "included": "صفحهٔ نمونه\nفرم نمونه", "not_included": "عکاسی",
                       "price_rial": PRICE_RIAL, "payment_terms": "نقدی", "valid_days": 14}),
            )
            .await;
        (business, deal, out["id"].as_i64().unwrap())
    }

    async fn deal(&self, id: &str) -> Value {
        let (_, row) = self
            .api(
                "GET",
                &format!("/v1/entities/crm_opportunity/{id}"),
                Value::Null,
            )
            .await;
        row["data"].clone()
    }

    async fn offers(&self, deal: &str) -> Vec<Value> {
        self.run("crm.offer.list", json!({ "opportunity": deal }))
            .await["offers"]
            .as_array()
            .unwrap()
            .clone()
    }
}

#[tokio::test]
async fn a_draft_has_no_address_and_its_preview_is_for_the_signed_in_person() {
    let t = T::new().await;
    let (_, deal, id) = t.draft().await;
    assert_eq!(t.offers(&deal).await[0]["path"], Value::Null);

    let (status, _, _) = t.get(&format!("/v1/offers/{id}/preview")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let req = Request::get(format!("/v1/offers/{id}/preview"))
        .header(header::COOKIE, &t.admin)
        .body(Body::empty())
        .unwrap();
    let (status, headers, html) = send(&t.app, req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    assert!(html.contains("پیش‌نمایش") && html.contains("disabled"));
    assert!(html.contains("یک سایت خیالی می‌سازیم"));
}

#[tokio::test]
async fn a_ready_offer_keeps_its_text_and_one_press_puts_the_call_on_the_day() {
    let t = T::new().await;
    let (business, deal, id) = t.draft().await;
    let path = t.run("crm.offer.ready", json!({ "id": id })).await["path"]
        .as_str()
        .unwrap()
        .to_owned();
    let token = path.strip_prefix("/proposal/").unwrap();
    assert_eq!(token.len(), 32);

    // The deal and the business change; the client reads what was frozen.
    let (status, _) = t
        .api(
            "PUT",
            &format!("/v1/entities/crm_business/{business}"),
            json!({"data": {"name": "نام دیگر", "category": "salon",
                                  "website": "https://sample.example"}, "version": 1}),
        )
        .await;
    assert!(status.is_success());

    let (status, headers, html) = t.get(&path).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(headers[header::REFERRER_POLICY], "no-referrer");
    assert_eq!(headers["x-robots-tag"], "noindex");
    assert!(html.contains("آرایشگاه نمونهٔ خیالی") && !html.contains("نام دیگر"));
    assert!(
        html.contains("۱٬۲۳۴٬۵۶۷") || html.contains("۱,۲۳۴,۵۶۷"),
        "{html}"
    );
    assert_eq!(html.matches("تومان").count(), 1, "the unit is said once");
    assert!(html.contains("صفحهٔ اول سایت شما برای نمایش روی گوشی تنظیم نشده است"));
    assert!(!html.contains("07100000000") && !html.contains("۰۷۱۰۰۰۰۰۰۰۰"));
    assert!(html.contains("rel=\"noopener noreferrer\""));
    let (_, _, sitemap) = t.get("/sitemap.xml").await;
    assert!(!sitemap.contains("proposal"));

    assert_eq!(
        t.deal(&deal).await["next_action"].as_str().unwrap_or(""),
        ""
    );
    assert_eq!(t.press(&path).await, StatusCode::SEE_OTHER);
    let pressed = t.deal(&deal).await;
    assert_eq!(pressed["next_action"], "پاسخ پیشنهاد: تماس بگیرید");
    assert_eq!(pressed["stage"], "responded");
    let at = t.offers(&deal).await[0]["interested_at"].clone();
    assert!(at.is_string() && pressed["next_follow_up"] == at);

    // A second press records nothing new.
    assert_eq!(t.press(&path).await, StatusCode::SEE_OTHER);
    assert_eq!(t.offers(&deal).await[0]["interested_at"], at);
    let (_, _, html) = t.get(&path).await;
    assert!(html.contains("دریافت شد") && !html.contains("<button type=\"submit\">موافقم"));

    // The log holds neither the address nor the offer's words.
    let (logged,): (i64,) = sqlx::query_as(
        "SELECT count(*) FROM event_log
         WHERE COALESCE(before, '') || COALESCE(after, '') LIKE '%' || ? || '%'",
    )
    .bind(token)
    .fetch_one(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(logged, 0);
}

#[tokio::test]
async fn a_date_or_a_withdrawal_closes_the_address_and_a_dead_press_records_nothing() {
    let t = T::new().await;
    let (_, deal, id) = t.draft().await;
    let path = t.run("crm.offer.ready", json!({ "id": id })).await["path"]
        .as_str()
        .unwrap()
        .to_owned();
    sqlx::query("UPDATE crm_offer SET valid_until = '2000-01-01' WHERE id = ?")
        .bind(id)
        .execute(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(t.get(&path).await.0, StatusCode::NOT_FOUND);
    assert_eq!(t.offers(&deal).await[0]["state"], "expired");
    t.press(&path).await;
    assert_eq!(t.offers(&deal).await[0]["interested_at"], Value::Null);
    assert_eq!(
        t.deal(&deal).await["next_action"].as_str().unwrap_or(""),
        ""
    );

    sqlx::query("UPDATE crm_offer SET valid_until = '2999-01-01' WHERE id = ?")
        .bind(id)
        .execute(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(t.get(&path).await.0, StatusCode::OK);
    t.run("crm.offer.withdraw", json!({ "id": id })).await;
    assert_eq!(t.get(&path).await.0, StatusCode::NOT_FOUND);
    assert_eq!(t.offers(&deal).await[0]["path"], Value::Null);
}

#[tokio::test]
async fn the_picture_is_one_of_this_sites_own_or_none() {
    let t = T::new().await;
    let (_, deal, id) = t.draft().await;
    let save = |picture: &str| {
        json!({"opportunity": deal, "what_we_do": "x", "included": "y",
               "price_rial": PRICE_RIAL, "valid_days": 14, "picture": picture})
    };
    for bad in [
        "https://elsewhere.example/a.png",
        "//elsewhere.example/a.png",
        "/media/a?x=1",
    ] {
        let (status, _) = t
            .api("POST", "/v1/commands/crm.offer.save", save(bad))
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    }
    let path = format!("/v1/offers/{id}/preview");
    let preview = async || {
        let req = Request::get(&path)
            .header(header::COOKIE, &t.admin)
            .body(Body::empty())
            .unwrap();
        send(&t.app, req).await.2
    };
    assert!(
        !preview().await.contains("class=\"offer-phone\""),
        "no empty frame"
    );
    t.run("crm.offer.save", save("/media/abc123")).await;
    let html = preview().await;
    assert!(html.contains("class=\"offer-phone\"") && html.contains("/media/abc123?w=640"));
}

#[tokio::test]
async fn an_offer_takes_at_most_sixty_days_and_goes_with_its_deal() {
    let t = T::new().await;
    let (_, deal, id) = t.draft().await;
    for days in [0, 61] {
        let (status, _) = t
            .api(
                "POST",
                "/v1/commands/crm.offer.save",
                json!({"opportunity": deal, "what_we_do": "x", "included": "y",
                       "price_rial": PRICE_RIAL, "valid_days": days}),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{days} days");
    }
    let path = t.run("crm.offer.ready", json!({ "id": id })).await["path"]
        .as_str()
        .unwrap()
        .to_owned();
    let (status, out) = t
        .api(
            "DELETE",
            &format!("/v1/entities/crm_opportunity/{deal}?version=1"),
            Value::Null,
        )
        .await;
    assert!(status.is_success(), "delete: {status} {out}");
    assert_eq!(t.get(&path).await.0, StatusCode::NOT_FOUND);
    let (left,): (i64,) = sqlx::query_as("SELECT count(*) FROM crm_offer")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

#[tokio::test]
async fn an_offer_closes_when_its_deal_is_no_longer_one_to_offer_to() {
    let t = T::new().await;
    for (field, value) in [("stage", "lost"), ("do_not_contact", "")] {
        let (business, deal, id) = t.draft().await;
        let path = t.run("crm.offer.ready", json!({ "id": id })).await["path"]
            .as_str()
            .unwrap()
            .to_owned();
        assert_eq!(t.get(&path).await.0, StatusCode::OK);
        let (table, row, sql) = if field == "stage" {
            ("crm_crm_opportunity", &deal, "json_set(data, '$.stage', ?)")
        } else {
            (
                "crm_crm_business",
                &business,
                "json_set(data, '$.do_not_contact', json('true'), '$.note', ?)",
            )
        };
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE {table} SET data = {sql} WHERE id = ?"
        )))
        .bind(value)
        .bind(row)
        .execute(&t.state.pool)
        .await
        .unwrap();
        assert_eq!(t.get(&path).await.0, StatusCode::NOT_FOUND, "{field}");
        t.press(&path).await;
        let offer = &t.offers(&deal).await[0];
        assert_eq!(offer["state"], "blocked", "{field}");
        assert_eq!(offer["path"], Value::Null);
        assert_eq!(offer["interested_at"], Value::Null);
        assert_eq!(
            t.deal(&deal).await["next_action"].as_str().unwrap_or(""),
            ""
        );
    }
}

#[tokio::test]
async fn an_offer_closes_when_another_business_with_its_number_says_no() {
    let t = T::new().await;
    let (_, deal, id) = t.draft().await;
    let path = t.run("crm.offer.ready", json!({ "id": id })).await["path"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(t.get(&path).await.0, StatusCode::OK);
    // The same number, written another way, on a second record.
    t.create(
        "crm_business",
        json!({"name": "شعبهٔ دوم خیالی", "category": "salon", "phone": "+98 71 0000 0000",
               "do_not_contact": true}),
    )
    .await;
    assert_eq!(t.get(&path).await.0, StatusCode::NOT_FOUND);
    assert_eq!(t.offers(&deal).await[0]["state"], "blocked");
}

#[tokio::test]
async fn one_row_per_offer_counts_presses_and_never_holds_the_address() {
    let t = T::new().await;
    let (_, _, id) = t.draft().await;
    let path = t.run("crm.offer.ready", json!({ "id": id })).await["path"]
        .as_str()
        .unwrap()
        .to_owned();
    t.press("/proposal/0123456789abcdef0123456789abcdef").await;
    t.press(&path).await;
    t.press(&path).await;
    t.press(&path).await;
    let rows: Vec<(String,)> = sqlx::query_as("SELECT data FROM crm_crm_offer_reply")
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1, "{rows:?}");
    let row: Value = serde_json::from_str(&rows[0].0).unwrap();
    assert_eq!(row["offer"], id);
    assert_eq!(row["presses"], 3);
    assert!(!rows[0].0.contains("proposal"), "{}", rows[0].0);
    let causes: Vec<Option<String>> =
        sqlx::query_scalar("SELECT cause FROM event_log WHERE event = 'crm_offer_reply.created'")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
    // Sent through a marked link, and saying nothing of it: only the listed say.
    assert!(
        !causes.is_empty() && causes.iter().all(Option::is_none),
        "{causes:?}"
    );
}

#[tokio::test]
async fn the_step_the_call_replaces_stays_in_the_deals_history() {
    let t = T::new().await;
    let (_, deal, id) = t.draft().await;
    sqlx::query(
        "UPDATE crm_crm_opportunity
         SET data = json_set(data, '$.next_action', 'بازدید نمونه',
                             '$.next_follow_up', '2999-01-01T05:30:00Z')
         WHERE id = ?",
    )
    .bind(&deal)
    .execute(&t.state.pool)
    .await
    .unwrap();
    let path = t.run("crm.offer.ready", json!({ "id": id })).await["path"]
        .as_str()
        .unwrap()
        .to_owned();
    t.press(&path).await;
    assert_eq!(
        t.deal(&deal).await["next_action"],
        "پاسخ پیشنهاد: تماس بگیرید"
    );
    let (note,): (String,) = sqlx::query_as(
        "SELECT json_extract(data, '$.summary') FROM crm_crm_activity
         WHERE json_extract(data, '$.opportunity') = ?",
    )
    .bind(&deal)
    .fetch_one(&t.state.pool)
    .await
    .unwrap();
    assert!(
        note.contains("بازدید نمونه") && note.contains("تاریخ"),
        "{note}"
    );
}

#[tokio::test]
async fn a_second_ready_offer_closes_the_first() {
    let t = T::new().await;
    let (_, deal, id) = t.draft().await;
    let first = t.run("crm.offer.ready", json!({ "id": id })).await["path"]
        .as_str()
        .unwrap()
        .to_owned();
    let again = t
        .run(
            "crm.offer.save",
            json!({"opportunity": deal, "what_we_do": "x", "included": "y",
                   "price_rial": PRICE_RIAL, "valid_days": 14}),
        )
        .await["id"]
        .clone();
    assert_eq!(
        t.get(&first).await.0,
        StatusCode::OK,
        "a draft closes nothing"
    );
    let second = t.run("crm.offer.ready", json!({ "id": again })).await["path"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(t.get(&first).await.0, StatusCode::NOT_FOUND);
    assert_eq!(t.get(&second).await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_person_records_that_they_sent_the_link_and_a_second_time_is_asked() {
    let t = T::new().await;
    let (_, deal, id) = t.draft().await;
    let follow_up = (chrono::Utc::now() + chrono::Duration::days(3)).to_rfc3339();
    let input =
        |again: bool| json!({"id": id, "way": "bale", "follow_up": follow_up, "again": again});
    // Nothing to have sent while it is a draft.
    assert_eq!(
        t.run("crm.offer.sent", input(false)).await["refused"],
        "not_open"
    );

    let path = t.run("crm.offer.ready", json!({ "id": id })).await["path"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(t.run("crm.offer.sent", input(false)).await["refused"].is_null());
    let offer = &t.offers(&deal).await[0];
    assert_eq!(offer["sent_by"], "admin");
    assert!(offer["sent_at"].is_string());
    let after = t.deal(&deal).await;
    assert_eq!(after["stage"], "proposal");
    assert_eq!(after["next_step"], "follow_up");

    assert_eq!(
        t.run("crm.offer.sent", input(false)).await["refused"],
        "already_sent"
    );
    assert!(t.run("crm.offer.sent", input(true)).await["refused"].is_null());

    // The same record as a first contact, without the address.
    let notes: Vec<String> = sqlx::query_scalar(
        "SELECT data FROM crm_crm_activity WHERE json_extract(data, '$.kind') = 'message'",
    )
    .fetch_all(&t.state.pool)
    .await
    .unwrap();
    assert_eq!(notes.len(), 2);
    let token = path.rsplit('/').next().unwrap();
    assert!(notes.iter().all(|n| !n.contains(token)));

    // The desk reads whether it can still be sent, and who sent it.
    let states = t.run("crm.offer.states", json!({})).await;
    assert_eq!(states["offers"][0]["state"], "ready");
    assert_eq!(states["offers"][0]["sent_by"], "admin");
    t.run("crm.offer.withdraw", json!({ "id": id })).await;
    let states = t.run("crm.offer.states", json!({})).await;
    assert_eq!(states["offers"][0]["state"], "withdrawn");
    assert_eq!(states["offers"][0]["sent_by"], "admin");
    assert_eq!(
        t.run("crm.offer.sent", input(true)).await["refused"],
        "not_open"
    );
}

/// A demo link that was already sent to somebody: the address and the stored
/// tag are what they were, whatever code serves them.
#[tokio::test]
async fn a_demo_link_given_out_before_still_opens() {
    let t = T::new().await;
    let (_, deal, id) = t.draft().await;
    sqlx::query("UPDATE crm_crm_opportunity SET data = json_set(data, '$.demo_tag', '0a1b2c3d4e5f') WHERE id = ?")
        .bind(&deal)
        .execute(&t.state.pool)
        .await
        .unwrap();
    let opened = async || {
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM crm_crm_activity WHERE json_extract(data, '$.kind') = 'link_opened'",
        )
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
    };
    let private = |h: &HeaderMap| {
        assert_eq!(h[header::CACHE_CONTROL], "no-store");
        assert_eq!(h[header::REFERRER_POLICY], "no-referrer");
        assert_eq!(h["x-robots-tag"], "noindex");
    };

    // a messenger fetching it for its preview card is sent on and not noted
    let req = Request::get("/d/0a1b2c3d4e5f")
        .header(header::USER_AGENT, "TelegramBot (like TwitterBot)")
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = send(&t.app, req).await;
    assert_eq!(status, StatusCode::FOUND);
    assert_eq!(headers[header::LOCATION], "https://sample.example/preview");
    private(&headers);
    assert_eq!(opened().await, 0);

    // a person is sent on and noted
    let (status, headers, _) = t.get("/d/0a1b2c3d4e5f?next=https://else.example").await;
    assert_eq!(status, StatusCode::FOUND);
    assert_eq!(headers[header::LOCATION], "https://sample.example/preview");
    assert_eq!(opened().await, 1);

    for junk in ["/d/0a1b2c3d4e5F", "/d/0a1b", "/d/ffffffffffff"] {
        let (status, headers, _) = t.get(junk).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{junk}");
        private(&headers);
    }

    // the preview of a draft keeps the same headers
    let req = Request::get(format!("/v1/offers/{id}/preview"))
        .header(header::COOKIE, &t.admin)
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = send(&t.app, req).await;
    assert_eq!(status, StatusCode::OK);
    private(&headers);
}
