//! The public, no-JavaScript booking flow: the `booking` block walks a
//! visitor through service → doctor → day → time with plain GET forms, then
//! `POST /b/{slug}/{block}/hold` books it, or holds it and sends a code by
//! SMS (with per-phone, site-wide and wrong-code limits). The done page is
//! shareable, so it shows no name or mobile.

use karb_core::{config::Config, module::Module};
use karb_server::{app::build_app_with, pack};
use karb_site::SiteModule;
use serde_json::json;

/// A pack may not seed a booking block that this build cannot serve, the
/// same check as `form` → leads. The module list is chosen here, so the
/// check is exercised in every feature build.
#[tokio::test]
async fn pack_with_booking_block_refused_without_appointments_module() {
    let dir = tempfile::tempdir().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let (_app, state) = build_app_with(
        Config::minimal(dir.path()),
        modules,
        karb_core::capability::Capabilities::default(),
    )
    .await
    .unwrap();
    let mut p = pack::by_name("professional").unwrap().unwrap();
    p.posts.clear();
    p.plans.clear();
    // This build has no modules at all; the booking block is what is refused.
    p.modules = None;
    p.pages = vec![
        serde_json::from_value(json!({"slug": "book", "title": "نوبت", "published": true,
            "doc": {"sections": [{"blocks": [{"id": "bk", "type": "booking", "props": {}}]}]}}))
        .unwrap(),
    ];
    for dry_run in [true, false] {
        let err = pack::apply(&state, &p, &karb_server::pack::PackVars::default(), dry_run)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("booking"), "{err}");
        assert!(err.contains("appointments"), "{err}");
    }
    let (_, version) = state.settings.get("theme").await.unwrap();
    assert_eq!(version, 0, "nothing written");
}
#[cfg(feature = "appointments")]
mod booking_common;

#[cfg(feature = "appointments")]
mod flow {
    use crate::booking_common::*;
    use axum::http::StatusCode;
    use serde_json::json;

    #[tokio::test]
    async fn page_without_query_lists_services() {
        let t = setup(Setup::default()).await;
        let (s, _, html) = get(&t, "/book").await;
        assert_eq!(s, StatusCode::OK);
        let main = main_of(&html);
        assert!(main.contains("ویزیت دندان"), "{main}");
        assert!(
            main.contains(&format!(r#"<button name="s" value="{}""#, t.svc)),
            "{main}"
        );
        assert!(main.contains(r#"id="bk""#));
        assert!(!main.contains("<script"));
    }

    #[tokio::test]
    async fn choosing_service_lists_doctors_and_any() {
        let t = setup(Setup::default()).await;
        let (_, _, html) = get(&t, &format!("/book?s={}", t.svc)).await;
        let main = main_of(&html);
        assert!(
            main.contains("دکتر الف") && main.contains("دکتر ب"),
            "{main}"
        );
        assert!(main.contains(r#"<button name="p" value="any""#), "{main}");
        assert!(
            main.contains(&format!(r#"<button name="p" value="{}""#, t.p1)),
            "{main}"
        );
        // The service choice is carried on.
        assert!(
            main.contains(&format!(r#"name="s" value="{}""#, t.svc)),
            "{main}"
        );
        assert!(!main.contains("<script"));
    }

    #[tokio::test]
    async fn choosing_day_lists_times_as_buttons() {
        let t = setup(Setup::default()).await;
        // Without a day: the days, Friday 2026-12-18 not free.
        let (_, _, html) = get(&t, &format!("/book?s={}&p={}", t.svc, t.p1)).await;
        let main = main_of(&html);
        assert!(main.contains("چهارشنبه ۲۵ آذر"), "{main}");
        assert!(
            main.contains(r#"<button name="d" value="2026-12-16""#),
            "{main}"
        );
        assert!(
            main.contains(r#"<button name="d" value="2026-12-18" disabled"#),
            "{main}"
        );
        let html = day_page(&t).await;
        let main = main_of(&html);
        // 09:00 to 11:30, every 30 minutes.
        assert_eq!(tokens(main).len(), 6, "{main}");
        assert_eq!(main.matches(r#"<button name="token""#).count(), 6);
        assert!(main.contains("۰۹:۰۰") && main.contains("۱۱:۳۰"), "{main}");
        assert!(main.contains(r#"action="/b/book/bk/hold""#), "{main}");
        assert!(main.contains(r#"name="website""#), "honeypot");
        assert!(!main.contains("<script"));
    }

    #[tokio::test]
    async fn fixed_service_block_skips_step_one() {
        let t = setup(Setup {
            fixed: true,
            ..Setup::default()
        })
        .await;
        let (_, _, html) = get(&t, "/book").await;
        let main = main_of(&html);
        assert!(!main.contains(r#"<button name="s""#), "{main}");
        assert!(main.contains("دکتر الف"), "{main}");
        assert!(main.contains(r#"<button name="p" value="any""#), "{main}");
        // A visitor-chosen service cannot override the fixed one.
        let (_, _, html) = get(&t, "/book?s=other").await;
        assert!(main_of(&html).contains("دکتر الف"));
    }

    /// The word a link carried rides the page to the booking's first log
    /// line; an id, which could mark one person, is not such a word.
    #[tokio::test]
    async fn a_booking_says_where_it_came_from() {
        let id = "0192f3a1-7c4e-7b21-9d3a-5f6e7a8b9c0d";
        for (link, stored) in [
            ("search".to_owned(), "from:search"),
            (format!("post.{id}"), "from:unknown"),
            (format!("notice.{id}"), "from:unknown"),
        ] {
            let mut t = setup(Setup::default()).await;
            t.app = t.app.clone().layer(axum::middleware::from_fn_with_state(
                karb_core::came_from::word as karb_visits::carried::Knows,
                karb_visits::carried::keep,
            ));
            let (_, _, html) = get(&t, &format!("/book?from={link}")).await;
            let hidden = format!(r#"<input type="hidden" name="from" value="{link}">"#);
            assert_eq!(main_of(&html).contains(&hidden), link == "search", "{html}");
            let html = day_page(&t).await;
            let token = tokens(main_of(&html))[0].clone();
            let (s, _, body) = hold(&t, &token, MOBILE, &[("from", &link)]).await;
            assert_eq!(s, StatusCode::SEE_OTHER, "{body}");
            let causes: Vec<String> =
                sqlx::query_scalar("SELECT cause FROM event_log WHERE event = 'booking.created'")
                    .fetch_all(&t.state.pool)
                    .await
                    .unwrap();
            assert_eq!(causes, [stored]);
        }
    }

    #[tokio::test]
    async fn booking_without_sms_shows_tracking_code() {
        let t = setup(Setup::default()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (s, to, body) = hold(&t, &token, MOBILE, &[]).await;
        assert_eq!(s, StatusCode::SEE_OTHER, "{body}");
        let to = to.unwrap();
        assert!(to.starts_with("/b/book/bk/done/"), "{to}");
        let rows = booking_rows(&t).await;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["status"], "booked");
        assert_eq!(rows[0]["source"], "web");
        let code = rows[0]["tracking_code"].as_str().unwrap().to_owned();
        let (s, _, html) = get(&t, &to).await;
        assert_eq!(s, StatusCode::OK);
        let main = main_of(&html);
        assert!(main.contains(&code), "{main}");
        assert!(main.contains("ویزیت دندان"), "{main}");
        assert!(main.contains("چهارشنبه ۲۵ آذر"), "{main}");
        assert!(main.contains("۰۹:۰۰"), "{main}");
        assert!(main.contains("رزرو شد"), "{main}");
        // Shareable URL: no personal data.
        assert!(!html.contains(NAME) && !html.contains(MOBILE), "{main}");
        assert!(!main.contains("<script"));
        // An unknown booking is not found.
        let (s, _, _) = get(&t, "/b/book/bk/done/nope").await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }

    /// While the database has no turn to give (#608), a hold answers 503 with
    /// the form again, filled in, and one sentence; nothing is held; the same
    /// send works once the turn is free.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_hold_while_the_database_is_busy_keeps_the_typed_name_and_says_so() {
        let t = setup(Setup::default()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        karb_core::db::tune_write_queue(
            &t.state.pool,
            std::time::Duration::from_millis(200),
            false,
        );
        let held = karb_core::db::begin_write(&t.state.pool).await.unwrap();
        let (s, _, body) = hold(&t, &token, MOBILE, &[]).await;
        assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE, "{body}");
        assert!(body.contains("سایت الان کمی شلوغ است"), "{body}");
        assert!(body.contains(NAME), "the typed name is still there: {body}");
        held.commit().await.unwrap();
        assert!(booking_rows(&t).await.is_empty(), "nothing held");
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (s, _, body) = hold(&t, &token, MOBILE, &[]).await;
        assert_eq!(s, StatusCode::SEE_OTHER, "{body}");
        assert_eq!(booking_rows(&t).await.len(), 1);
    }

    /// The same at the code step: the code page again with the sentence and
    /// 503, the booking untouched; the right code works once the turn is free.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_confirm_while_the_database_is_busy_shows_the_code_page_with_a_sentence() {
        let t = setup(Setup {
            settings: json!({"sms_code": true}),
            ..Setup::default()
        })
        .await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (s, to, _) = hold(&t, &token, MOBILE, &[]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        let booking = to.unwrap().rsplit('/').next().unwrap().to_owned();
        let code = t.sms.last_code();
        karb_core::db::tune_write_queue(
            &t.state.pool,
            std::time::Duration::from_millis(200),
            false,
        );
        let held = karb_core::db::begin_write(&t.state.pool).await.unwrap();
        let (s, _, html) = post(
            &t,
            "/b/book/bk/confirm",
            &[("booking", &booking), ("code", &code)],
        )
        .await;
        assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE, "{html}");
        assert!(main_of(&html).contains("سایت الان کمی شلوغ است"), "{html}");
        assert!(main_of(&html).contains(r#"name="code""#), "{html}");
        held.commit().await.unwrap();
        let rows = booking_rows(&t).await;
        assert_ne!(rows[0]["status"], "booked", "not confirmed yet");
        let (s, _, html) = post(
            &t,
            "/b/book/bk/confirm",
            &[("booking", &booking), ("code", &code)],
        )
        .await;
        assert_eq!(s, StatusCode::SEE_OTHER, "{html}");
    }

    #[tokio::test]
    async fn the_ticket_prints_the_booking_without_personal_data() {
        let t = setup(Setup::default()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (_, to, body) = hold(&t, &token, MOBILE, &[]).await;
        let done = to.expect(&body);
        let code = booking_rows(&t).await[0]["tracking_code"]
            .as_str()
            .unwrap()
            .to_owned();
        // The confirmation page links to the ticket.
        let (_, _, page) = get(&t, &done).await;
        let ticket = done.replace("/done/", "/ticket/");
        assert!(page.contains(&format!("href=\"{ticket}\"")), "{page}");
        let (s, _, html) = get(&t, &ticket).await;
        assert_eq!(s, StatusCode::OK);
        let main = main_of(&html);
        assert!(main.contains(&code), "{main}");
        assert!(main.contains("دکتر الف"), "{main}");
        assert!(main.contains("ویزیت دندان"), "{main}");
        assert!(main.contains("چهارشنبه ۲۵ آذر"), "{main}");
        assert!(main.contains("۰۹:۰۰"), "{main}");
        assert!(html.contains("@media print"), "a print layout");
        // Shareable like the done page: no name, no mobile, no script.
        assert!(!html.contains(NAME) && !html.contains(MOBILE), "{main}");
        assert!(!main.contains("<script"));
        // Unknown bookings are not found, like the done page.
        let (s, _, _) = get(&t, "/b/book/bk/ticket/nope").await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_failed_names_read_is_the_error_page_not_a_blank_field() {
        let t = setup(Setup::default()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (_, to, body) = hold(&t, &token, MOBILE, &[]).await;
        let done = to.expect(&body);
        let ticket = done.replace("/done/", "/ticket/");
        let (s, _, _) = get(&t, &ticket).await;
        assert_eq!(s, StatusCode::OK);
        sqlx::query("ALTER TABLE appointments_location RENAME TO gone")
            .execute(&t.state.pool)
            .await
            .unwrap();
        for url in [&ticket, &done] {
            let (s, _, html) = get(&t, url).await;
            assert_eq!(s, StatusCode::INTERNAL_SERVER_ERROR, "{url}: {html}");
            assert!(!html.contains("ویزیت دندان"), "{url}: {html}");
        }
    }

    #[tokio::test]
    async fn taken_slot_shows_taken_page_with_choices_kept() {
        let t = setup(Setup::default()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (s, _, _) = hold(&t, &token, MOBILE, &[]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        let (s, _, html) = hold(&t, &token, "09127654321", &[]).await;
        assert_eq!(s, StatusCode::CONFLICT);
        assert!(html.contains("این زمان همین حالا گرفته شد"), "{html}");
        let back = format!("/book?s={}&amp;p={}&amp;d={WED}#bk", t.svc, t.p1);
        assert!(html.contains(&back), "{html}");
        assert!(!main_of(&html).contains("<script"));
        // A forged token is "taken" too: the time cannot be booked.
        let (s, _, html) = hold(&t, "forged", "09127654321", &[]).await;
        assert_eq!(s, StatusCode::CONFLICT);
        assert!(html.contains("این زمان همین حالا گرفته شد"));
        assert_eq!(booking_rows(&t).await.len(), 1);
    }

    #[tokio::test]
    async fn honeypot_pretends_success_and_writes_nothing() {
        let t = setup(Setup::default()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (s, to, _) = hold(&t, &token, MOBILE, &[("website", "http://spam")]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        assert!(to.is_some());
        // `website` appears twice; the first (empty) one is not the honeypot
        // a bot fills, so send it alone too.
        let (s, _, _) = post(
            &t,
            "/b/book/bk/hold",
            &[
                ("website", "http://spam"),
                ("token", &token),
                ("name", NAME),
                ("mobile", MOBILE),
            ],
        )
        .await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        assert!(booking_rows(&t).await.is_empty());
    }

    #[tokio::test]
    async fn block_with_no_free_days_shows_the_empty_note() {
        // Every weekday closed.
        let t = setup(Setup {
            settings: json!({"closed_weekdays": ["sat", "sun", "mon", "tue", "wed", "thu", "fri"]}),
            ..Setup::default()
        })
        .await;
        let (s, _, html) = get(&t, &format!("/book?s={}&p={}", t.svc, t.p1)).await;
        assert_eq!(s, StatusCode::OK);
        let main = main_of(&html);
        assert!(main.contains("فعلاً نوبت آزادی نیست"), "{main}");
        assert!(!main.contains(r#"<button name="d""#), "{main}");
        // No doctor offers the service.
        let t = setup(Setup {
            link: false,
            ..Setup::default()
        })
        .await;
        let (s, _, html) = get(&t, &format!("/book?s={}", t.svc)).await;
        assert_eq!(s, StatusCode::OK);
        assert!(main_of(&html).contains("فعلاً نوبت آزادی نیست"));
    }

    #[tokio::test]
    async fn bad_mobile_and_missing_answer_rerender_with_errors() {
        let t = setup(Setup {
            service: json!({"questions": [{"key": "insurance", "label": "بیمه دارید؟", "required": true}]}),
            ..Setup::default()
        })
        .await;
        let html = day_page(&t).await;
        let main = main_of(&html);
        assert!(main.contains("بیمه دارید؟"), "{main}");
        assert!(main.contains(r#"name="q_0""#), "{main}");
        let token = tokens(main)[0].clone();
        let (s, _, html) = hold(&t, &token, "02112345678", &[("q_0", "بله")]).await;
        assert_eq!(s, StatusCode::OK);
        let main = main_of(&html);
        assert!(main.contains("شمارهٔ موبایل درست نیست."), "{main}");
        assert!(main.contains(&format!(r#"value="{NAME}""#)), "{main}");
        assert!(main.contains(r#"aria-invalid="true""#), "{main}");
        assert_eq!(tokens(main).len(), 6, "the times are still offered");
        // A required answer left blank.
        let (s, _, html) = hold(&t, &token, MOBILE, &[("q_0", " ")]).await;
        assert_eq!(s, StatusCode::OK);
        assert!(main_of(&html).contains("این خانه لازم است."), "{html}");
        assert!(booking_rows(&t).await.is_empty());
        // Answered: booked, the answer kept under its key.
        let (s, _, _) = hold(&t, &token, MOBILE, &[("q_0", "بله")]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        assert_eq!(booking_rows(&t).await[0]["answers"]["insurance"], "بله");
    }

    #[tokio::test]
    async fn visitor_supplied_cancel_base_is_ignored() {
        let t = setup(Setup::default()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (s, to, _) = hold(
            &t,
            &token,
            MOBILE,
            &[("cancel_base", "https://evil.example")],
        )
        .await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        assert!(to.unwrap().starts_with("/b/book/bk/done/"));
        // Nothing the visitor sent as `cancel_base` is stored or queued.
        let rows: Vec<String> = sqlx::query_scalar(
            "SELECT data FROM appointments_booking UNION ALL SELECT body FROM outbox",
        )
        .fetch_all(&t.state.pool)
        .await
        .unwrap();
        assert!(rows.iter().all(|r| !r.contains("evil.example")), "{rows:?}");
        // Structurally: every `cancel_base` that is sent is the config's, which
        // a module reads as the site's address.
        let hold = include_str!("../src/booking.rs");
        let confirm = include_str!("../../modules/appointments/src/code_page.rs");
        for (src, own) in [(hold, ": state.config.base_url"), (confirm, ": base}")] {
            let uses: Vec<&str> = src.split("\"cancel_base\"").skip(1).collect();
            assert_eq!(uses.len(), 1, "hold and confirm");
            assert!(uses[0].starts_with(own), "{:.60}", uses[0]);
        }
        assert!(confirm.contains("let base = read.site().await?.address"));
    }

    #[tokio::test]
    async fn sms_code_on_goes_to_the_code_page_and_counts_wrong_codes() {
        let t = setup(Setup {
            settings: json!({"sms_code": true}),
            ..Setup::default()
        })
        .await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (s, to, _) = hold(&t, &token, MOBILE, &[]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        let to = to.unwrap();
        assert!(to.starts_with("/b/book/bk/code/"), "{to}");
        let booking = to.rsplit('/').next().unwrap().to_owned();
        let (s, _, html) = get(&t, &to).await;
        assert_eq!(s, StatusCode::OK);
        let main = main_of(&html);
        assert!(main.contains(r#"action="/b/book/bk/confirm""#), "{main}");
        assert!(main.contains(r#"name="code""#), "{main}");
        assert!(!main.contains("<script") && !main.contains(MOBILE));
        let (s, _, html) = post(
            &t,
            "/b/book/bk/confirm",
            &[("booking", &booking), ("code", "000000x")],
        )
        .await;
        assert_eq!(s, StatusCode::OK);
        assert!(main_of(&html).contains("کد درست نیست"), "{html}");
        assert!(main_of(&html).contains("۴ بار"), "{html}");
    }

    #[tokio::test]
    async fn confirm_after_booking_goes_to_done() {
        // A second confirm (double submit) finds the booking already booked.
        let t = setup(Setup::default()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (_, to, _) = hold(&t, &token, MOBILE, &[]).await;
        let to = to.unwrap();
        let booking = to.rsplit('/').next().unwrap().to_owned();
        let (s, again, _) = post(
            &t,
            "/b/book/bk/confirm",
            &[("booking", &booking), ("code", "123456")],
        )
        .await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        assert_eq!(again.as_deref(), Some(to.as_str()));
        // An unknown hold is not a success.
        let (s, _, _) = post(
            &t,
            "/b/book/bk/confirm",
            &[("booking", "nope"), ("code", "123456")],
        )
        .await;
        assert_ne!(s, StatusCode::SEE_OTHER);
    }

    #[tokio::test]
    async fn hold_posts_are_rate_limited_per_address() {
        let t = setup(Setup::default()).await;
        // A generous budget of its own: 30 per 10 minutes per address.
        for _ in 0..30 {
            let (s, _, _) = hold(&t, "forged", MOBILE, &[]).await;
            assert_eq!(s, StatusCode::CONFLICT);
        }
        let (s, _, _) = hold(&t, "forged", MOBILE, &[]).await;
        assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
        let (s, _, _) = post(&t, "/b/book/bk/confirm", &[("booking", "x"), ("code", "1")]).await;
        assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test]
    async fn booking_budget_is_separate_from_lead_forms() {
        let t = setup(Setup::default()).await;
        // The lead-form budget of this address is spent…
        let ip = "203.0.113.7";
        while t.state.intake_limiter.allow(ip, now()) {}
        // …and booking still works.
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (s, _, _) = hold(&t, &token, MOBILE, &[]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        // Booking POSTs never spend the lead-form budget.
        let t = setup(Setup::default()).await;
        for _ in 0..10 {
            hold(&t, "forged", MOBILE, &[]).await;
        }
        assert!(
            t.state.intake_limiter.is_empty(),
            "no lead-form hits recorded"
        );
    }

    #[tokio::test]
    async fn expired_from_code_page_keeps_choices() {
        let mut t = setup(Setup {
            settings: json!({"sms_code": true}),
            ..Setup::default()
        })
        .await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (_, to, _) = hold(&t, &token, MOBILE, &[]).await;
        let to = to.unwrap();
        let booking = to.rsplit('/').next().unwrap().to_owned();
        let back = format!("/book?s={}&amp;p={}&amp;d={WED}#bk", t.svc, t.p1);
        // The hold lapses after 10 minutes.
        advance(&mut t, 11);
        let (s, _, html) = get(&t, &to).await;
        assert_eq!(s, StatusCode::GONE);
        assert!(html.contains(&back), "{html}");
        let (s, _, html) = post(
            &t,
            "/b/book/bk/confirm",
            &[("booking", &booking), ("code", "123456")],
        )
        .await;
        assert_eq!(s, StatusCode::GONE);
        assert!(html.contains(&back), "{html}");
    }

    #[tokio::test]
    async fn tampered_service_param_never_500s() {
        let t = setup(Setup {
            service: json!({"questions": [{"key": "insurance", "label": "بیمه دارید؟", "required": true}]}),
            ..Setup::default()
        })
        .await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let send = |s: &'static str, answer: &'static str| {
            let token = token.clone();
            let t = &t;
            async move {
                post(
                    t,
                    "/b/book/bk/hold",
                    &[
                        ("token", &token),
                        ("name", NAME),
                        ("mobile", MOBILE),
                        ("s", s),
                        ("p", &t.p1),
                        ("d", WED),
                        ("q_0", answer),
                    ],
                )
                .await
            }
        };
        // A wrong or missing `s`: the token's service decides the questions.
        for s in ["nope", ""] {
            let (status, _, html) = send(s, "").await;
            assert_eq!(status, StatusCode::OK, "s={s}: {html}");
            assert!(main_of(&html).contains("این خانه لازم است."), "s={s}");
        }
        // Without `p`/`d` too: re-rendered (no 500), nothing booked.
        let (status, _, _) = post(
            &t,
            "/b/book/bk/hold",
            &[
                ("token", &token),
                ("name", NAME),
                ("mobile", MOBILE),
                ("s", "nope"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(booking_rows(&t).await.is_empty());
        // A forged token with a stale form is "cannot be booked", never 500.
        let (status, _, _) = post(
            &t,
            "/b/book/bk/hold",
            &[
                ("token", "!!"),
                ("name", NAME),
                ("mobile", MOBILE),
                ("s", "nope"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        let (status, to, _) = send("nope", "بله").await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert!(to.unwrap().starts_with("/b/book/bk/done/"));
        assert_eq!(booking_rows(&t).await[0]["answers"]["insurance"], "بله");
    }

    #[tokio::test]
    async fn unknown_block_is_closed() {
        let t = setup(Setup::default()).await;
        let (s, _, _) = hold(&t, "x", MOBILE, &[]).await;
        assert_eq!(s, StatusCode::CONFLICT);
        let (s, _, _) = post(&t, "/b/book/nope/hold", &[("token", "x")]).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
        let (s, _, _) = post(&t, "/b/missing/bk/hold", &[("token", "x")]).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
    }

    fn sms_on() -> Setup {
        Setup {
            settings: json!({"sms_code": true}),
            ..Setup::default()
        }
    }

    fn booking_of(to: &str) -> String {
        to.rsplit('/').next().unwrap().to_owned()
    }

    #[tokio::test]
    async fn enter_in_the_details_form_books_nothing() {
        let t = setup(Setup::default()).await;
        let html = day_page(&t).await;
        let main = main_of(&html);
        let form = &main[main.find(r#"<form class="lead""#).expect("details form")..];
        let first = &form[form.find("<button").unwrap()..];
        let first = &first[..first.find('>').unwrap()];
        // Implicit submission uses the first submit button: a disabled one
        // blocks it, so Enter never books the earliest time.
        assert!(first.contains("disabled"), "{first}");
        assert!(!first.contains(r#"name="token""#), "{first}");
        assert!(!tokens(main).is_empty(), "times still listed");
        // The guard button carries `hidden`, but the theme's `button` rule sets
        // display; the stylesheet must restore display:none or patients see it.
        assert!(first.contains("hidden"), "{first}");
        assert!(
            html.contains(".btn[hidden], button[hidden] { display: none; }"),
            "theme hides [hidden] buttons"
        );
    }

    #[tokio::test]
    async fn code_page_shows_the_held_time() {
        let t = setup(sms_on()).await;
        let html = day_page(&t).await;
        let all = tokens(main_of(&html));
        let (_, to, _) = hold(&t, &all[2], MOBILE, &[]).await;
        let (s, _, html) = get(&t, &to.unwrap()).await;
        assert_eq!(s, StatusCode::OK);
        let main = main_of(&html);
        assert!(main.contains("ویزیت دندان"), "{main}");
        assert!(main.contains("چهارشنبه ۲۵ آذر"), "{main}");
        assert!(main.contains("۱۰:۰۰"), "{main}");
        assert!(!main.contains(NAME) && !main.contains(MOBILE));
    }

    #[tokio::test]
    async fn without_an_sms_provider_code_services_are_closed() {
        let t = setup(Setup {
            no_sms: true,
            ..sms_on()
        })
        .await;
        let closed = "نوبت‌دهی آنلاین فعلاً در دسترس نیست؛ لطفاً تماس بگیرید";
        let (_, _, html) = get(&t, "/book").await;
        assert!(main_of(&html).contains(closed), "{html}");
        let html = day_page(&t).await;
        let main = main_of(&html);
        assert!(main.contains(closed), "{main}");
        assert!(
            !main.contains("<form class=\"lead\""),
            "no form that fails at the end"
        );
        assert!(tokens(main).is_empty());

        // With the code off, booking works without SMS.
        let t = setup(Setup {
            no_sms: true,
            ..Setup::default()
        })
        .await;
        let html = day_page(&t).await;
        assert!(!main_of(&html).contains(closed));
        assert!(!tokens(main_of(&html)).is_empty());
    }

    #[tokio::test]
    async fn later_days_page_within_the_horizon() {
        let t = setup(Setup::default()).await;
        // Closed from today through 2027-01-01 (day 20); Saturday
        // 2027-01-02 (day 21) is free.
        let loc: String = sqlx::query_scalar("SELECT id FROM appointments_location")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
        create(
            &t.state,
            "availability_override",
            json!({"location": loc, "from": "2026-12-12", "until": "2027-01-01", "kind": "closed"}),
        )
        .await;
        let (_, _, html) = get(&t, &format!("/book?s={}&p={}", t.svc, t.p1)).await;
        let main = main_of(&html);
        assert!(!main.contains("فعلاً نوبت آزادی نیست"), "not empty: {main}");
        assert!(!main.contains("روزهای قبل"));
        let at = main.find("روزهای بعد").expect("a link to later days");
        let href = &main[..at];
        let href = &href[href.rfind("href=\"").unwrap() + 6..];
        let href = href[..href.find('"').unwrap()].replace("&amp;", "&");
        assert!(href.contains("w=1"), "{href}");
        let (s, _, html) = get(&t, &href).await;
        assert_eq!(s, StatusCode::OK);
        let main = main_of(&html);
        let day = main.find(r#"value="2027-01-02""#).expect("day 21 listed");
        let tag = &main[day..];
        let tag = &tag[..tag.find('>').unwrap()];
        assert!(!tag.contains("disabled"), "day 21 is free: {tag}");
        assert!(main.contains("روزهای قبل"));
        // Picking it lists its times.
        let (_, _, html) = get(&t, &format!("/book?s={}&p={}&d=2027-01-02", t.svc, t.p1)).await;
        assert!(!tokens(main_of(&html)).is_empty());
    }

    #[tokio::test]
    async fn hold_sends_one_code_sms_then_confirm_books() {
        let t = setup(sms_on()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (s, to, _) = hold(&t, &token, MOBILE, &[("k", "key-1")]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        let to = to.unwrap();
        assert!(to.starts_with("/b/book/bk/code/"), "{to}");
        assert_eq!(t.sms.count(), 1);
        assert_eq!(t.sms.sent.lock().unwrap()[0].0, MOBILE);
        // A double submit (same key) replays the hold and sends nothing.
        let (s, again, _) = hold(&t, &token, MOBILE, &[("k", "key-1")]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        assert_eq!(again.as_deref(), Some(to.as_str()));
        assert_eq!(t.sms.count(), 1, "a replay never re-sends the code");
        let booking = booking_of(&to);
        let code = t.sms.last_code();
        let (s, done, _) = post(
            &t,
            "/b/book/bk/confirm",
            &[("booking", &booking), ("code", &code)],
        )
        .await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        assert_eq!(done.unwrap(), format!("/b/book/bk/done/{booking}"));
        let rows = booking_rows(&t).await;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["status"], "booked");
        // The patient's message has the site's own cancel link.
        let queued: Vec<String> = sqlx::query_scalar("SELECT body FROM outbox")
            .fetch_all(&t.state.pool)
            .await
            .unwrap();
        let base = t.state.config.base_url.as_str().trim_end_matches('/');
        let link = format!("{base}/b/cancel/");
        assert!(queued.iter().any(|body| body.contains(&link)), "{queued:?}");
    }

    #[tokio::test]
    async fn code_sms_text_is_fixed() {
        let t = setup(sms_on()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        hold(&t, &token, MOBILE, &[]).await;
        let code = t.sms.last_code();
        let site = t.state.live.site().name.clone();
        let text = t.sms.sent.lock().unwrap()[0].1.clone();
        assert_eq!(text, format!("کد تأیید نوبت شما در {site}: {code}"));
    }

    #[tokio::test]
    async fn phone_limit_shared_with_sign_in() {
        let t = setup(sms_on()).await;
        // Five sign-in codes spend this phone's hourly budget (the resend
        // gap is cleared by dropping the live code).
        for i in 0..5 {
            sqlx::query("DELETE FROM end_user_code")
                .execute(&t.state.pool)
                .await
                .unwrap();
            let (s, _, _) = post_from(
                &t,
                &format!("198.51.100.{}", 10 + i),
                "/u/sign-in",
                &[("phone", MOBILE)],
            )
            .await;
            assert_eq!(s, StatusCode::OK, "sign-in code {i}");
        }
        assert_eq!(t.sms.count(), 5);
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        // The same phone, typed in Persian digits: refused, nothing written.
        let (s, _, _) = hold(&t, &token, "۰۹۱۲۱۲۳۴۵۶۷", &[]).await;
        assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(t.sms.count(), 5);
        assert!(booking_rows(&t).await.is_empty());
        // Another phone still gets its code.
        let (s, _, _) = hold(&t, &token, "09351234567", &[]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        assert_eq!(t.sms.count(), 6);
    }

    #[tokio::test]
    async fn site_hourly_cap_refuses_hold_before_writing() {
        let t = setup(Setup {
            codes_per_hour: Some(1),
            ..sms_on()
        })
        .await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        // One code already went out this hour from this site's bookings.
        t.state.booking_limits.codes_site.record("site", now());
        let (s, _, _) = hold(&t, &token, MOBILE, &[]).await;
        assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
        assert!(booking_rows(&t).await.is_empty());
        assert_eq!(t.sms.count(), 0);
    }

    #[tokio::test]
    async fn one_address_gets_at_most_five_codes_an_hour() {
        let t = setup(sms_on()).await;
        let html = day_page(&t).await;
        let mut all = tokens(main_of(&html));
        let (_, _, thu) = get(&t, &format!("/book?s={}&p={}&d=2026-12-17", t.svc, t.p1)).await;
        all.extend(tokens(main_of(&thu)));
        assert!(all.len() >= 7, "{} slots", all.len());
        let mobiles = [
            "09121111111",
            "09122222222",
            "09123333333",
            "09124444444",
            "09125555555",
            "09126666666",
        ];
        let mut refused = 0;
        for (token, mobile) in all.iter().zip(mobiles) {
            let (s, _, _) = hold(&t, token, mobile, &[]).await;
            if s == StatusCode::TOO_MANY_REQUESTS {
                refused += 1;
            }
        }
        assert_eq!(t.sms.count(), 5, "five codes for one address");
        assert_eq!(refused, 1);
        assert_eq!(booking_rows(&t).await.len(), 5, "the sixth wrote nothing");
        // Another address still gets its code.
        let fields = [
            ("token", all[6].as_str()),
            ("name", NAME),
            ("mobile", "09127777777"),
            ("website", ""),
        ];
        let (s, to, _) = post_from(&t, "198.51.100.20", "/b/book/bk/hold", &fields).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        assert!(to.unwrap().starts_with("/b/book/bk/code/"));
        assert_eq!(t.sms.count(), 6);
    }

    #[tokio::test]
    async fn failed_sms_expires_the_hold_and_frees_the_slot() {
        let t = setup(sms_on()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        t.sms.set_down(true);
        let (s, _, html) = hold(&t, &token, MOBILE, &[]).await;
        assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
        assert!(
            main_of(&html).contains("ارسال پیامک ناموفق بود؛ چند دقیقه بعد دوباره امتحان کنید"),
            "{html}"
        );
        let rows = booking_rows(&t).await;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["status"], "expired");
        let codes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appointments_hold_code")
            .fetch_one(&t.state.pool)
            .await
            .unwrap();
        assert_eq!(codes, 0, "the unsent code is dropped");
        // The time is free again: another visitor can take it.
        t.sms.set_down(false);
        let html = day_page(&t).await;
        assert!(tokens(main_of(&html)).contains(&token), "slot listed again");
        let (s, to, _) = hold(&t, &token, "09351234567", &[]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        assert!(to.unwrap().starts_with("/b/book/bk/code/"));
        assert_eq!(t.sms.count(), 1);
    }

    #[tokio::test]
    async fn wrong_codes_from_one_address_are_limited() {
        let t = setup(sms_on()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (_, to, _) = hold(&t, &token, MOBILE, &[]).await;
        let booking = booking_of(&to.unwrap());
        let right = t.sms.last_code();
        let bad = format!("{:06}", (right.parse::<u32>().unwrap() + 1) % 1_000_000);
        let ip = "203.0.113.7";
        // 19 wrong codes already came from this address (20 per 15 minutes).
        for _ in 0..19 {
            let all = t.state.modules.addresses();
            let (_, at) = all.iter().find(|(m, _)| *m == "appointments").unwrap();
            let key = karb_core::limits::opaque(ip);
            assert!(at.limits().take(&[("wrong_codes", &key)], now()).is_ok());
        }
        // The 20th is a real one: answered, and counted.
        let (s, _, html) = post(
            &t,
            "/b/book/bk/confirm",
            &[("booking", &booking), ("code", &bad)],
        )
        .await;
        assert_eq!(s, StatusCode::OK);
        assert!(main_of(&html).contains("کد درست نیست"));
        // Now even the right code is refused from this address, unrun.
        let (s, _, _) = post(
            &t,
            "/b/book/bk/confirm",
            &[("booking", &booking), ("code", &right)],
        )
        .await;
        assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(booking_rows(&t).await[0]["status"], "held");
        // Another address is unaffected.
        let (s, _, _) = post_from(
            &t,
            "198.51.100.9",
            "/b/book/bk/confirm",
            &[("booking", &booking), ("code", &right)],
        )
        .await;
        assert_eq!(s, StatusCode::SEE_OTHER);
    }

    /// One use of the count is left and three are sent at once: two are told to
    /// wait. A right code, an unknown booking and a second press give it back.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn wrong_codes_at_once_do_not_pass_the_limit_and_others_do_not_count() {
        let t = setup(sms_on()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (_, to, _) = hold(&t, &token, MOBILE, &[]).await;
        let booking = booking_of(&to.unwrap());
        let right = t.sms.last_code();
        let bad = format!("{:06}", (right.parse::<u32>().unwrap() + 1) % 1_000_000);
        let all = t.state.modules.addresses();
        let (_, at) = all.iter().find(|(m, _)| *m == "appointments").unwrap();
        let key = karb_core::limits::opaque("203.0.113.7");
        let ask = [("wrong_codes", key.as_str())];
        for _ in 0..19 {
            assert!(at.limits().take(&ask, now()).is_ok());
        }
        let room = || at.limits().take(&ask, now()).map(|u| u.give_back()).is_ok();
        let send = |id: &str, code: &str| {
            let sent = [("booking", id.to_owned()), ("code", code.to_owned())];
            let t = &t;
            async move {
                let sent: Vec<_> = sent.iter().map(|(k, v)| (*k, v.as_str())).collect();
                post(t, "/b/book/bk/confirm", &sent).await.0
            }
        };
        assert_eq!(send("nope", &bad).await, StatusCode::NOT_FOUND);
        assert!(room(), "an unknown booking does not count");
        let three = (0..3).map(|_| send(&booking, &bad));
        let three = futures_util::future::join_all(three).await;
        let told = |s| three.iter().filter(|got| **got == s).count();
        assert_eq!(told(StatusCode::OK), 1, "{three:?}");
        assert_eq!(told(StatusCode::TOO_MANY_REQUESTS), 2, "{three:?}");
        assert!(!room());

        // Another address confirms, and presses twice.
        let key = karb_core::limits::opaque("198.51.100.9");
        for _ in 0..2 {
            let sent = [("booking", booking.as_str()), ("code", right.as_str())];
            let (s, to, _) = post_from(&t, "198.51.100.9", "/b/book/bk/confirm", &sent).await;
            assert_eq!(s, StatusCode::SEE_OTHER);
            assert_eq!(to.unwrap(), format!("/b/book/bk/done/{booking}"));
        }
        let ask = [("wrong_codes", key.as_str())];
        for n in 0..20 {
            assert!(at.limits().take(&ask, now()).is_ok(), "{n} counted");
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn concurrent_holds_cannot_overshoot_the_phone_limit() {
        let t = setup(sms_on()).await;
        let html = day_page(&t).await;
        let all = tokens(main_of(&html));
        // Three of this phone's five codes an hour are spent: two are left.
        for _ in 0..3 {
            t.state.end_users.codes_by_phone.record(MOBILE, now());
        }
        let holds = all.iter().take(6).map(|token| hold(&t, token, MOBILE, &[]));
        let results = futures_util::future::join_all(holds).await;
        let refused = results
            .iter()
            .filter(|(s, _, _)| *s == StatusCode::TOO_MANY_REQUESTS)
            .count();
        assert!(t.sms.count() <= 2, "sent {} codes", t.sms.count());
        assert!(refused >= 4, "{refused} refused");
    }

    #[tokio::test]
    async fn no_code_hold_does_not_spend_the_phone_budget() {
        // Code off: holds (booked outright, or refused) reserve and refund.
        let t = setup(Setup::default()).await;
        let html = day_page(&t).await;
        for token in tokens(main_of(&html)).iter().take(6) {
            hold(&t, token, MOBILE, &[]).await;
        }
        hold(&t, "forged", MOBILE, &[]).await;
        assert_eq!(t.sms.count(), 0);
        assert!(t.state.end_users.codes_by_phone.is_empty());
        assert!(t.state.booking_limits.codes_site.is_empty());
        assert!(t.state.booking_limits.codes_by_ip.is_empty());

        // Code on: an idempotent replay sends nothing and spends nothing.
        let t = setup(sms_on()).await;
        let html = day_page(&t).await;
        let token = tokens(main_of(&html))[0].clone();
        hold(&t, &token, MOBILE, &[("k", "key-1")]).await;
        hold(&t, &token, MOBILE, &[("k", "key-1")]).await;
        assert_eq!(t.sms.count(), 1);
        // One hit spent: four more fit the phone's five an hour.
        let l = &t.state.end_users.codes_by_phone;
        for _ in 0..3 {
            l.record(MOBILE, now());
        }
        assert!(l.retry_after(MOBILE, now()).is_none(), "only one spent");
        l.record(MOBILE, now());
        assert!(l.retry_after(MOBILE, now()).is_some());
    }
}

/// A caller who goes away while the code is on its way.
#[cfg(feature = "appointments")]
mod caller_gone {
    use crate::booking_common::*;
    use serde_json::json;
    use std::sync::atomic::Ordering;
    use std::time::Duration;

    #[tokio::test]
    async fn a_held_time_still_gets_its_code() {
        let t = setup(Setup {
            settings: json!({"sms_code": true}),
            ..Setup::default()
        })
        .await;
        let token = tokens(&day_page(&t).await)[0].clone();
        t.sms.slow.store(true, Ordering::SeqCst);
        {
            let call = hold(&t, &token, MOBILE, &[]);
            let sending = async {
                while !t.sms.asked.load(Ordering::SeqCst) {
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            };
            tokio::select! {
                _ = call => panic!("answered before the message was taken"),
                () = sending => {}
            }
        }
        assert_eq!(booking_rows(&t).await[0]["status"], "held");
        t.sms.slow.store(false, Ordering::SeqCst);
        for _ in 0..200 {
            if t.sms.count() == 1 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(t.sms.count(), 1, "the time is held and no code was sent");
    }
}

/// Task 13: the patient's cancel link, `/b/cancel/{token}`.
#[cfg(feature = "appointments")]
mod cancel_link {
    use crate::booking_common::*;
    use axum::http::StatusCode;

    /// Books Wednesday 09:00 (SMS code off) and returns the link's path.
    async fn booked_link(t: &T) -> String {
        let html = day_page(t).await;
        let token = tokens(main_of(&html))[0].clone();
        let (s, _, _) = hold(t, &token, MOBILE, &[]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        let bodies: Vec<String> =
            sqlx::query_scalar("SELECT body FROM outbox WHERE channel = 'sms' AND recipient = ?")
                .bind(MOBILE)
                .fetch_all(&t.state.pool)
                .await
                .unwrap();
        let body = bodies.first().expect("the confirmation SMS");
        let token = body
            .split("/b/cancel/")
            .nth(1)
            .expect("a cancel link")
            .trim();
        format!("/b/cancel/{token}")
    }

    /// At the limit whoever pressed "cancel" learns that nothing happened, and
    /// whom to call where the site says a number.
    #[tokio::test]
    async fn at_the_limit_the_page_says_that_nothing_changed() {
        let t = setup(Setup::default()).await;
        let path = booked_link(&t).await;
        let at_limit = async || {
            loop {
                let (s, _, html) = post(&t, "/b/cancel/made-up", &[]).await;
                if s == StatusCode::TOO_MANY_REQUESTS {
                    return html;
                }
            }
        };
        let html = at_limit().await;
        let same = "این بار چیزی در نوبت شما تغییر نکرد.";
        assert!(main_of(&html).contains(same), "{html}");
        assert!(!main_of(&html).contains("tel:"), "no number is written");
        let (s, _, _) = post(&t, &path, &[]).await;
        assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(booking_rows(&t).await[0]["status"], "booked");

        let contact =
            serde_json::json!({"id": "c1", "type": "contact", "props": {"phone": "02112345678"}});
        let page = serde_json::json!({"slug": "contact", "title": "تماس", "published": true,
                          "doc": {"sections": [{"blocks": [contact]}]}});
        create(&t.state, "page", page).await;
        let html = at_limit().await;
        assert!(
            main_of(&html).contains(r#"<a href="tel:02112345678"#),
            "{html}"
        );
    }

    #[tokio::test]
    async fn cancel_page_has_no_script_and_no_name() {
        let t = setup(Setup::default()).await;
        let path = booked_link(&t).await;
        let (s, _, html) = get(&t, &path).await;
        assert_eq!(s, StatusCode::OK);
        let main = main_of(&html);
        // No script in the page's own content (the site chrome is shared).
        assert!(!main.contains("<script"), "{main}");
        assert!(!main.contains(NAME) && !main.contains(MOBILE), "{main}");
        assert!(
            main.contains("ویزیت دندان") && main.contains("۰۹:۰۰"),
            "{main}"
        );
        assert!(
            main.contains(&format!(r#"<form method="post" action="{path}""#)),
            "{main}"
        );
        assert!(main.contains("لغو نوبت"), "{main}");
        // Looking never cancels.
        assert_eq!(booking_rows(&t).await[0]["status"], "booked");

        // The send leads to the result (the founder, 31 December 2026), which
        // a reload shows again without sending anything.
        let (s, to, _) = post(&t, &path, &[]).await;
        assert_eq!(s, StatusCode::SEE_OTHER);
        let to = to.expect("where the result is");
        assert!(to.starts_with(&format!("{path}?sent=")), "{to}");
        assert_eq!(booking_rows(&t).await[0]["status"], "cancelled");
        for _ in 0..2 {
            let (s, _, html) = get(&t, &to).await;
            assert_eq!(s, StatusCode::OK);
            let main = main_of(&html);
            assert!(main.contains("نوبت لغو شد"), "{html}");
            assert!(main.contains("ویزیت دندان") && !main.contains("<form"));
        }
        // Sent twice, it finds the link used.
        let (s, _, html) = post(&t, &path, &[]).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
        assert!(main_of(&html).contains("این پیوند معتبر نیست"), "{html}");

        // The link works once.
        let (s, _, html) = get(&t, &path).await;
        assert_eq!(s, StatusCode::NOT_FOUND);
        assert!(main_of(&html).contains("این پیوند معتبر نیست"), "{html}");
    }

    #[tokio::test]
    async fn malformed_link_is_not_found() {
        let t = setup(Setup::default()).await;
        for path in ["/b/cancel/abc", "/b/cancel/%3Cscript%3E"] {
            let (s, _, html) = get(&t, path).await;
            assert_eq!(s, StatusCode::NOT_FOUND, "{path}");
            assert!(main_of(&html).contains("این پیوند معتبر نیست"));
            let (s, _, _) = post(&t, path, &[]).await;
            assert_eq!(s, StatusCode::NOT_FOUND, "{path}");
        }
    }

    #[tokio::test]
    async fn inside_the_window_the_page_shows_no_button() {
        let mut t = setup(Setup::default()).await;
        let path = booked_link(&t).await;
        // A number typed on a Persian keyboard.
        sqlx::query("UPDATE appointments_location SET data = json_set(data, '$.phone', ?)")
            .bind("۰۷۱-۳۲۲۲ ۲۲۲۲")
            .execute(&t.state.pool)
            .await
            .unwrap();
        // Tuesday 11:00 Tehran: 22 hours before, inside the 24-hour window.
        advance(&mut t, 3 * 24 * 60 - 30);
        let (s, _, html) = get(&t, &path).await;
        assert_eq!(s, StatusCode::OK);
        let main = main_of(&html);
        assert!(!main.contains(r#"<form method="post""#), "{main}");
        assert!(main.contains("تماس بگیرید"), "{main}");
        // Dialled in Latin digits, read as typed.
        assert!(main.contains(r#"href="tel:07132222222""#), "{main}");
        assert!(main.contains(">۰۷۱-۳۲۲۲ ۲۲۲۲</bdi>"), "{main}");
        let (_, _, _) = post(&t, &path, &[]).await;
        assert_eq!(booking_rows(&t).await[0]["status"], "booked");
    }
}

/// The module's switch: no new booking while it is off, and an appointment
/// already booked is still shown.
#[cfg(feature = "appointments")]
mod switched_off {
    use crate::booking_common::*;
    use axum::http::StatusCode;
    use serde_json::json;

    async fn switch(t: &T, enabled: bool) {
        let input = json!({"module": "appointments", "enabled": enabled});
        t.state
            .commands
            .run(&owner(), "modules.set_enabled", input)
            .await
            .unwrap();
    }

    /// "switched off: no new booking": the block, hold, code and confirm steps.
    #[tokio::test]
    async fn no_new_booking() {
        let t = setup(Setup {
            settings: json!({"sms_code": true}),
            ..Setup::default()
        })
        .await;
        let token = tokens(&day_page(&t).await)[0].clone();
        let (_, code, _) = hold(&t, &token, MOBILE, &[]).await;
        let code = code.expect("the code page");
        let before = get(&t, &code).await;
        assert_eq!(before.0, StatusCode::OK);

        switch(&t, false).await;
        let (_, _, html) = get(&t, &format!("/book?s={}", t.svc)).await;
        assert!(!main_of(&html).contains(r#"<button name="p""#), "{html}");
        let closed = post(&t, "/b/book/bk/confirm", &[]).await;
        assert_eq!(closed.0, StatusCode::NOT_FOUND);
        assert_eq!(hold(&t, &token, MOBILE, &[]).await, closed);
        assert_eq!(get(&t, &code).await, closed);
        assert_eq!(booking_rows(&t).await.len(), 1);

        switch(&t, true).await;
        assert_eq!(get(&t, &code).await, before);
    }

    /// What the brief, the cards, the first steps and `karb pack` ask by name
    /// is what the module's own functions say, with booking on or off.
    #[tokio::test]
    async fn what_the_program_asks_by_name_is_the_modules_own_answer() {
        use karb_module_appointments as booking;
        let t = setup(Setup::default()).await;
        let token = tokens(&day_page(&t).await)[0].clone();
        hold(&t, &token, MOBILE, &[]).await;
        let row = "SELECT id, json_extract(data, '$.local_date') FROM appointments_booking";
        let (id, day): (String, String) =
            sqlx::query_as(row).fetch_one(&t.state.pool).await.unwrap();
        sqlx::query(
            "UPDATE appointments_booking SET data = json_set(data, '$.status', 'pending_approval')",
        )
        .execute(&t.state.pool)
        .await
        .unwrap();
        for on in [true, false] {
            switch(&t, on).await;
            let state = &t.state;
            let ask = |name: &'static str, narrow| async move {
                let got = state.modules.ask(&state.pool, name, narrow).await;
                got.unwrap().expect("booking is in the build")
            };
            let read = t.state.modules.read(booking::ID, &t.state.pool).await;
            let mut read = read.unwrap();

            let (any, seeded, providers) = booking::hours_as_seeded(&mut read).await.unwrap();
            assert!(any && providers);
            assert_eq!(
                booking::has_any_hours(&mut read.records()).await.unwrap(),
                any
            );
            assert_eq!(
                ask("appointments.seeded", json!({})).await["hours"],
                json!({"any": any, "as_seeded": seeded, "providers": providers})
            );

            let hours = booking::provider_hours(&mut read.records()).await.unwrap();
            assert!(!hours.is_empty());
            let hours: Vec<serde_json::Value> = hours
                .into_iter()
                .map(|(d, a, b)| json!({"weekday": d, "start": a, "end": b}))
                .collect();
            assert_eq!(
                ask("appointments.written_hours", json!({})).await["ranges"],
                json!(hours)
            );

            assert_eq!(
                ask("appointments.contact", json!({"booking": id})).await["contact"],
                json!({"mobile": MOBILE, "local_date": day})
            );
            assert_eq!(
                ask("appointments.contact", json!({"booking": "x"})).await["contact"],
                serde_json::Value::Null
            );

            let mut records = read.records();
            let waiting = booking::pending_approvals(&mut records, &day);
            let (_, data) = waiting.await.unwrap().remove(0);
            let body = booking::approval_text(&mut read, &data).await.unwrap();
            assert_eq!(
                ask("appointments.to_approve", json!({"day": day})).await["bookings"],
                json!([{"id": id, "start_at": data["start_at"], "mobile": MOBILE, "body": body}])
            );
        }
    }

    /// An owner's page called `b` and the steps of a booking under `/b/…` are
    /// both reached, booking on or off.
    #[tokio::test]
    async fn a_page_called_b_stands_beside_the_steps_of_a_booking() {
        let t = setup(Setup::default()).await;
        let token = tokens(&day_page(&t).await)[0].clone();
        let (_, done, _) = hold(&t, &token, MOBILE, &[]).await;
        let done = done.expect("the done page");
        let text =
            serde_json::json!({"id": "t", "type": "text", "props": {"markdown": "own words"}});
        let page = serde_json::json!({"slug": "b", "title": "B", "published": true,
                                      "doc": {"sections": [{"blocks": [text]}]}});
        create(&t.state, "page", page).await;
        for on in [true, false] {
            switch(&t, on).await;
            let (s, _, html) = get(&t, "/b").await;
            assert_eq!(s, StatusCode::OK);
            assert!(main_of(&html).contains("own words"), "{html}");
            let (s, _, html) = get(&t, &done).await;
            assert_eq!(s, StatusCode::OK);
            assert!(!main_of(&html).contains("own words"), "{html}");
        }
    }

    /// A page with the block is made for one visitor: nobody keeps it, on, off
    /// or with a refused form; a page without one says nothing of the kind.
    #[tokio::test]
    async fn nobody_keeps_a_page_with_the_block() {
        let t = setup(Setup::default()).await;
        let kept = async |uri: &str| {
            let asked = axum::http::Request::get(uri).body(axum::body::Body::empty());
            let res = tower::ServiceExt::oneshot(t.app.clone(), asked.unwrap()).await;
            let res = res.unwrap();
            assert_eq!(res.status(), StatusCode::OK, "{uri}");
            let said = res.headers().get("cache-control").cloned();
            said.map(|v| v.to_str().unwrap().to_owned())
        };
        let text = serde_json::json!({"id": "t", "type": "text", "props": {"markdown": "x"}});
        let page = serde_json::json!({"slug": "plain", "title": "x", "published": true,
                                      "doc": {"sections": [{"blocks": [text]}]}});
        create(&t.state, "page", page).await;
        let no_store = Some("no-store".to_owned());
        for on in [true, false] {
            switch(&t, on).await;
            assert_eq!(kept("/book").await, no_store);
            assert_eq!(kept("/plain").await, None);
        }
    }

    /// A read that fails leaves the block's own closed sentence and the rest of
    /// the page.
    #[tokio::test]
    async fn a_failed_question_closes_the_block_alone() {
        let t = setup(Setup::default()).await;
        sqlx::query("DROP TABLE appointments_availability_override")
            .execute(&t.state.pool)
            .await
            .unwrap();
        let (s, _, html) = get(&t, &format!("/book?s={}&p={}", t.svc, t.p1)).await;
        assert_eq!(s, StatusCode::OK);
        let main = main_of(&html);
        assert!(
            main.contains(r#"id="bk""#) && !main.contains("<form"),
            "{main}"
        );
    }

    /// "switched off: a held appointment is still shown": the done page and
    /// the ticket. The cancel link answers closed.
    #[tokio::test]
    async fn a_held_appointment_is_still_shown() {
        let t = setup(Setup::default()).await;
        let token = tokens(&day_page(&t).await)[0].clone();
        let (_, done, _) = hold(&t, &token, MOBILE, &[]).await;
        let done = done.expect("the done page");
        let pages = [done.clone(), done.replace("/done/", "/ticket/")];
        let mut before = vec![];
        for uri in &pages {
            let page = get(&t, uri).await;
            assert_eq!(page.0, StatusCode::OK, "{uri}");
            before.push(page);
        }

        switch(&t, false).await;
        for (uri, was) in pages.iter().zip(&before) {
            assert_eq!(&get(&t, uri).await, was, "{uri}");
        }
        let closed = post(&t, "/b/book/bk/confirm", &[]).await;
        assert_eq!(get(&t, "/b/cancel/made-up").await, closed);
        assert_eq!(post(&t, "/b/cancel/made-up", &[]).await, closed);
    }
}

/// The provider question and the staff word come from booking settings, so
/// a restaurant asks «کدام سالن؟» (#364's wording gap); defaults otherwise.
#[cfg(feature = "appointments")]
mod wording {
    use crate::booking_common::*;
    use axum::http::StatusCode;
    use serde_json::json;

    #[tokio::test]
    async fn the_provider_question_is_the_sites_own() {
        let t = setup(Setup::default()).await;
        let (s, _, html) = get(&t, &format!("/book?s={}", t.svc)).await;
        assert_eq!(s, StatusCode::OK);
        assert!(html.contains("<p>نوبت با چه کسی باشد؟</p>"), "{html}");

        let t = setup(Setup {
            settings: json!({"provider_label": "سالن", "provider_question": "کدام سالن؟"}),
            ..Setup::default()
        })
        .await;
        let (_, _, html) = get(&t, &format!("/book?s={}", t.svc)).await;
        assert!(html.contains("<p>کدام سالن؟</p>"), "{html}");
        assert!(!html.contains("نوبت با چه کسی باشد؟"), "{html}");
        let out = t
            .state
            .commands
            .run(&owner(), "appointment.day", json!({"date": "2026-12-16"}))
            .await
            .unwrap();
        assert_eq!(out["provider_label"], "سالن");
        let out = t
            .state
            .commands
            .run(&owner(), "appointment.find_slots", json!({}))
            .await
            .unwrap();
        assert_eq!(out["provider_label"], "سالن");
        assert_eq!(out["provider_question"], "کدام سالن؟");
    }
}
