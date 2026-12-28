//! `appointment.hours.set` on a booted dental site: the owner says "Saturday
//! to Wednesday, 16 to 20" and the public booking page offers only those
//! times. Bookings made before are kept and counted.

// The dental pack also lists `leads`.
#[cfg(all(feature = "appointments", feature = "leads"))]
mod hours {
    use axum::{Router, body::Body, extract::ConnectInfo, http::Request, http::header};
    use http_body_util::BodyExt;
    use karb_core::{
        auth::{Actor, ActorKind},
        capability::Capabilities,
        config::{Config, EndUsersConfig},
        ctx::Ctx,
        module::Module,
        site::SiteModule,
    };
    use karb_server::{app::AppState, app::build_state, pack};
    use serde_json::{Value, json};
    use std::collections::BTreeSet;
    use std::net::SocketAddr;
    use std::path::Path;
    use tower::ServiceExt;

    struct Site {
        app: Router,
        state: AppState,
        _dir: tempfile::TempDir,
    }

    fn owner() -> Ctx {
        Ctx::system(Actor {
            sub: "owner".into(),
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind: ActorKind::Human,
        })
    }

    async fn site() -> Site {
        let dir = tempfile::tempdir().unwrap();
        let config = Config {
            end_users: Some(EndUsersConfig::default()),
            ..Config::minimal(dir.path())
        };
        let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
        modules.extend(karb_modules::all());
        let state = build_state(config, modules, Capabilities::default())
            .await
            .unwrap();
        let dental = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/dental");
        let dental = pack::from_path(&dental).unwrap();
        pack::apply(&state, &dental, &pack::PackVars::default(), false)
            .await
            .unwrap();
        let app = karb_server::public::public_router().with_state(state.clone());
        Site {
            app,
            state,
            _dir: dir,
        }
    }

    async fn run(s: &Site, command: &str, input: Value) -> Value {
        s.state
            .commands
            .run(&owner(), command, input)
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"))
    }

    async fn text(res: axum::response::Response) -> String {
        let body = res.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(body.to_vec()).unwrap()
    }

    async fn get(s: &Site, uri: &str) -> String {
        let req = Request::get(uri).body(Body::empty()).unwrap();
        text(s.app.clone().oneshot(req).await.unwrap()).await
    }

    /// The values of the enabled buttons named `name`, with their text.
    fn buttons(html: &str, name: &str) -> Vec<(String, String)> {
        html.split(&format!(r#"<button name="{name}" value=""#))
            .skip(1)
            .filter_map(|part| {
                let (value, rest) = part.split_once('"')?;
                let (attrs, rest) = rest.split_once('>')?;
                let label = rest.split_once("</button>")?.0;
                (!attrs.contains("disabled")).then(|| (value.to_owned(), label.to_owned()))
            })
            .collect()
    }

    /// Every time a visitor is offered, on every doctor's every listed day,
    /// for the first service, and the weekdays those days fall on.
    async fn offered(s: &Site) -> (BTreeSet<String>, BTreeSet<String>) {
        use chrono::Datelike as _;
        let page = get(s, "/nobat").await;
        let (service, _) = buttons(&page, "s").remove(0);
        let page = get(s, &format!("/nobat?s={service}")).await;
        let doctors = buttons(&page, "p");
        assert!(!doctors.is_empty());
        let mut times = BTreeSet::new();
        let mut days = BTreeSet::new();
        for (doctor, _) in doctors {
            let page = get(s, &format!("/nobat?s={service}&p={doctor}")).await;
            // Today is left out: the hour of the run decides what is left of it.
            for (day, _) in buttons(&page, "d").into_iter().skip(1) {
                let page = get(s, &format!("/nobat?s={service}&p={doctor}&d={day}")).await;
                let slots = buttons(&page, "token");
                if slots.is_empty() {
                    continue;
                }
                let date: chrono::NaiveDate = day.parse().unwrap();
                days.insert(date.weekday().to_string());
                times.extend(slots.into_iter().map(|(_, label)| {
                    label
                        .chars()
                        .filter(|c| c.is_numeric() || *c == ':')
                        .collect()
                }));
            }
        }
        (times, days)
    }

    /// Books the first time offered, as a visitor does.
    async fn book_first(s: &Site) {
        let page = get(s, "/nobat").await;
        let (service, _) = buttons(&page, "s").remove(0);
        let page = get(s, &format!("/nobat?s={service}&p=any")).await;
        let (day, _) = buttons(&page, "d").remove(1);
        let page = get(s, &format!("/nobat?s={service}&p=any&d={day}")).await;
        let (token, _) = buttons(&page, "token").remove(0);
        let block = page
            .split(r#"action="/b/nobat/"#)
            .nth(1)
            .and_then(|r| r.split_once('/'))
            .expect("the booking form")
            .0;
        let body = format!(
            "token={}&name=test&mobile=09120000000",
            token.replace('=', "%3D")
        );
        let peer: SocketAddr = "203.0.113.7:40000".parse().unwrap();
        let req = Request::post(format!("/b/nobat/{block}/hold"))
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .extension(ConnectInfo(peer))
            .body(Body::from(body))
            .unwrap();
        let res = s.app.clone().oneshot(req).await.unwrap();
        let status = res.status();
        assert_eq!(status.as_u16(), 303, "{}", text(res).await);
    }

    async fn bookings(s: &Site) -> Vec<String> {
        sqlx::query_scalar("SELECT data FROM appointments_booking")
            .fetch_all(&s.state.pool)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn a_visitor_is_offered_only_the_hours_the_owner_set() {
        let s = site().await;
        let (before, _) = offered(&s).await;
        assert!(
            before.contains("۰۹:۰۰"),
            "the pack's sample hours: {before:?}"
        );
        book_first(&s).await;
        let kept = bookings(&s).await;
        assert_eq!(kept.len(), 1);

        let input = json!({"days": ["sat", "sun", "mon", "tue", "wed"],
                           "ranges": [{"start": "16:00", "end": "20:00"}]});
        // Asking first says what would happen and writes nothing.
        let mut check = input.clone();
        check["check_only"] = json!(true);
        let out = run(&s, "appointment.hours.set", check).await;
        assert_eq!(out["saved"], false);
        assert_eq!(out["bookings_outside"], 1, "{out}");
        assert_eq!(out["changed"].as_array().unwrap().len(), 2, "{out}");
        assert!(offered(&s).await.0.contains("۰۹:۰۰"), "nothing was written");

        let out = run(&s, "appointment.hours.set", input).await;
        assert_eq!(out["saved"], true);
        assert_eq!(out["bookings_outside"], 1, "{out}");
        let (times, days) = offered(&s).await;
        assert!(!times.is_empty());
        for t in &times {
            assert!(
                ("۱۶:۰۰".to_owned().."۲۰:۰۰".to_owned()).contains(t),
                "{t} is outside 16:00 to 20:00"
            );
        }
        assert!(times.contains("۱۶:۰۰"), "{times:?}");
        assert!(!days.contains("Thu") && !days.contains("Fri"), "{days:?}");
        // The booking made before is kept as it was.
        assert_eq!(bookings(&s).await, kept);

        let out = run(&s, "appointment.hours.get", json!({})).await;
        assert_eq!(out["same"], true);
        assert_eq!(out["providers"][0]["days"].as_array().unwrap().len(), 5);
    }

    #[tokio::test]
    async fn two_ranges_and_one_doctor_alone() {
        let s = site().await;
        let hours = run(&s, "appointment.hours.get", json!({})).await;
        let first = hours["providers"][0]["id"].as_str().unwrap().to_owned();
        let other = hours["providers"][1]["days"].clone();
        let out = run(
            &s,
            "appointment.hours.set",
            json!({"provider": first, "days": ["sat", "mon"],
                   "ranges": [{"start": "16:00", "end": "20:00"},
                              {"start": "09:00", "end": "13:00"}]}),
        )
        .await;
        assert_eq!(out["providers"], 1);
        let hours = run(&s, "appointment.hours.get", json!({})).await;
        assert_eq!(hours["same"], false);
        assert_eq!(
            hours["providers"][0]["days"][0]["ranges"],
            json!([{"start": "09:00", "end": "13:00"}, {"start": "16:00", "end": "20:00"}])
        );
        assert_eq!(hours["providers"][1]["days"], other, "the other doctor");

        // Setting for all names the doctor whose own hours would go.
        let out = run(
            &s,
            "appointment.hours.set",
            json!({"days": ["sat"], "ranges": [{"start": "09:00", "end": "13:00"}],
                   "check_only": true}),
        )
        .await;
        assert_eq!(out["changed"].as_array().unwrap().len(), 2, "{out}");

        for ranges in [
            json!([]),
            json!([{"start": "13:00", "end": "09:00"}]),
            json!([{"start": "09:03", "end": "13:00"}]),
            json!([{"start": "09:00", "end": "13:00"}, {"start": "12:00", "end": "16:00"}]),
        ] {
            let r = s
                .state
                .commands
                .run(
                    &owner(),
                    "appointment.hours.set",
                    json!({"days": ["sat"], "ranges": ranges}),
                )
                .await;
            assert!(r.is_err(), "{ranges}");
        }
        assert_eq!(
            run(&s, "appointment.hours.get", json!({})).await["providers"][1]["days"],
            other
        );
    }

    /// What would otherwise surprise the owner: a day the settings keep
    /// closed, a doctor switched off, and a one-off opening.
    #[tokio::test]
    async fn closed_days_inactive_doctors_and_openings_are_not_silent() {
        let s = site().await;
        let friday =
            json!({"days": ["sat", "fri"], "ranges": [{"start": "16:00", "end": "20:00"}]});
        let mut check = friday.clone();
        check["check_only"] = json!(true);
        let out = run(&s, "appointment.hours.set", check).await;
        assert_eq!(out["closed_days"], json!(["fri"]));
        let r = s
            .state
            .commands
            .run(&owner(), "appointment.hours.set", friday)
            .await;
        assert!(format!("{r:?}").contains("closed"), "{r:?}");

        let (id, version, data): (String, i64, String) =
            sqlx::query_as("SELECT id, version, data FROM appointments_provider LIMIT 1")
                .fetch_one(&s.state.pool)
                .await
                .unwrap();
        let mut data: Value = serde_json::from_str(&data).unwrap();
        data["active"] = json!(false);
        run(
            &s,
            "provider.update",
            json!({"id": id, "version": version, "data": data}),
        )
        .await;
        // A switched-off doctor is left exactly as they are (nothing new
        // becomes bookable when they return), is counted so the card can say
        // so, and their closed days hold nobody else back.
        let rules_of = || async {
            sqlx::query_scalar::<_, String>(
                "SELECT data FROM appointments_availability_rule
                 WHERE json_extract(data, '$.provider') = ? ORDER BY id",
            )
            .bind(&id)
            .fetch_all(&s.state.pool)
            .await
            .unwrap()
        };
        let before = rules_of().await;
        let (version, data): (i64, String) =
            sqlx::query_as("SELECT version, data FROM appointments_provider WHERE id = ?")
                .bind(&id)
                .fetch_one(&s.state.pool)
                .await
                .unwrap();
        let mut data: Value = serde_json::from_str(&data).unwrap();
        data["closed_weekdays"] = json!(["sat"]);
        run(
            &s,
            "provider.update",
            json!({"id": id, "version": version, "data": data}),
        )
        .await;
        let out = run(
            &s,
            "appointment.hours.set",
            json!({"days": ["sat"], "ranges": [{"start": "09:00", "end": "13:00"},
                                               {"start": "13:00", "end": "17:00"}]}),
        )
        .await;
        assert_eq!(out["providers"], 1, "{out}");
        assert_eq!(out["saved"], true);
        assert_eq!(rules_of().await, before);
        assert_eq!(
            run(&s, "appointment.hours.get", json!({})).await["inactive_with_hours"],
            1
        );

        assert_eq!(
            run(&s, "appointment.hours.get", json!({})).await["extra_openings"],
            0
        );
        let (location,): (String,) = sqlx::query_as("SELECT id FROM appointments_location")
            .fetch_one(&s.state.pool)
            .await
            .unwrap();
        run(
            &s,
            "availability_override.create",
            json!({"data": {"location": location, "from": "2099-01-01", "until": "2099-01-02",
                            "kind": "open", "start": "08:00", "end": "09:00"}}),
        )
        .await;
        assert_eq!(
            run(&s, "appointment.hours.get", json!({})).await["extra_openings"],
            1
        );
    }
}
