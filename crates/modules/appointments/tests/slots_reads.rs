//! How often one view of the free hours asks the database: the same for one
//! doctor or twenty, and for two weeks or three months.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, Value, json};
use karb_module_appointments::Appointments;
use std::sync::Mutex;
use tracing::field::{Field, Visit};
use tracing::{Event, Metadata, Subscriber, span};

static STATEMENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Keeps what the database layer logs, one event a statement.
struct Statements;

/// The text of one: its summary, or the whole when it is longer.
struct Text(String);

impl Visit for Text {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        let text = format!("{value:?}").replace("\\n", " ");
        let text = text.trim_matches(['"', '\\', ' ']);
        if ["summary", "db.statement"].contains(&field.name()) && text.len() > self.0.len() {
            self.0 = text.to_owned();
        }
    }
}

impl Subscriber for Statements {
    fn enabled(&self, m: &Metadata<'_>) -> bool {
        m.target() == "sqlx::query"
    }
    fn event(&self, e: &Event<'_>) {
        let mut text = Text(String::new());
        e.record(&mut text);
        // The pool opens another connection when the last one is not back yet,
        // which happens on a busy machine: not a question of the view.
        if !text.0.starts_with("PRAGMA journal_mode") {
            STATEMENTS.lock().unwrap().push(text.0);
        }
    }
    fn new_span(&self, _: &span::Attributes<'_>) -> span::Id {
        span::Id::from_u64(1)
    }
    fn record(&self, _: &span::Id, _: &span::Record<'_>) {}
    fn record_follows_from(&self, _: &span::Id, _: &span::Id) {}
    fn enter(&self, _: &span::Id) {}
    fn exit(&self, _: &span::Id) {}
}

fn now() -> DateTime<Utc> {
    "2026-12-12T08:00:00Z".parse().unwrap()
}

/// A clinic with `doctors`, two shared rooms and hours six days a week.
/// With `open` false nobody has hours, so the whole horizon is looked through.
async fn clinic(doctors: u32, horizon: u32, open: bool) -> (Site, String, String) {
    let s = Site::new(vec![Box::new(Appointments)]).await;
    let make = async |t: &str, d: Value| s.create(t, d).await.unwrap();
    let loc = make("location", json!({"name": "L", "timezone": "Asia/Tehran"})).await;
    let svc = make(
        "service",
        json!({"name": "S", "duration_min": 30, "location": loc, "horizon_days": horizon}),
    )
    .await;
    let pool = make("resource_pool", json!({"name": "R", "location": loc})).await;
    make(
        "service_requirement",
        json!({"service": svc, "pool": pool, "quantity": 1}),
    )
    .await;
    let mut calendars = Vec::new();
    for label in ["U1", "U2"] {
        let unit = make("resource_unit", json!({"pool": pool, "label": label})).await;
        calendars.push(("unit", unit));
    }
    let mut first = String::new();
    for n in 0..doctors {
        let p = make(
            "provider",
            json!({"name": format!("P{n}"), "location": loc}),
        )
        .await;
        make("provider_service", json!({"provider": p, "service": svc})).await;
        if first.is_empty() {
            first = p.clone();
        }
        calendars.push(("provider", p));
    }
    for (field, id) in calendars.iter().filter(|_| open) {
        for wd in ["sat", "sun", "mon", "tue", "wed", "thu"] {
            let mut rule = json!({"weekday": wd, "start": "09:00", "end": "17:00"});
            rule[*field] = json!(id);
            make("availability_rule", rule).await;
        }
    }
    (s, svc, first)
}

/// Statements of one `appointment.find_slots`.
async fn view(s: &Site, input: &Value) -> Vec<String> {
    let visitor = Actor::visitor(vec!["appointment:visit".to_owned()]);
    let before = STATEMENTS.lock().unwrap().len();
    s.run_at(&visitor, "appointment.find_slots", input.clone(), now())
        .await
        .unwrap();
    STATEMENTS.lock().unwrap()[before..].to_vec()
}

#[tokio::test]
async fn the_reads_do_not_grow_with_doctors_or_days() {
    tracing::subscriber::set_global_default(Statements).unwrap();
    // Open: days and the hours of one. Closed: the whole horizon is looked at.
    for open in [true, false] {
        let mut seen = Vec::new();
        let mut usual = Vec::new();
        for (doctors, horizon) in [(1, 14), (5, 14), (20, 14), (5, 90), (20, 90)] {
            let (s, svc, first) = clinic(doctors, horizon, open).await;
            for who in ["any", first.as_str()] {
                // One doctor has no "any".
                if doctors == 1 && who == "any" {
                    continue;
                }
                let input = json!({"service": svc, "provider": who, "day": "2026-12-16"});
                view(&s, &input).await;
                let asked = view(&s, &input).await;
                seen.push((doctors, horizon, asked.len()));
                if usual.is_empty() {
                    usual = asked;
                } else if usual.len() != asked.len() {
                    println!("usual: {usual:#?}\n{doctors} doctors, {horizon} days: {asked:#?}");
                }
            }
        }
        println!("open {open}: {seen:?}");
        let first = seen[0].2;
        assert!(first > 0 && seen.iter().all(|x| x.2 == first), "{seen:?}");
        assert!(first <= 25, "{seen:?}");
    }
}
