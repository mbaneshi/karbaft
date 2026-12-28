//! How often one view of the free hours asks the database: the same for one
//! doctor or twenty, and for two weeks or three months.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, Value, json};
use karb_module_appointments::Appointments;
use std::sync::atomic::{AtomicUsize, Ordering};
use tracing::{Event, Metadata, Subscriber, span};

static STATEMENTS: AtomicUsize = AtomicUsize::new(0);

/// Counts what the database layer logs, one event a statement.
struct Count;

impl Subscriber for Count {
    fn enabled(&self, m: &Metadata<'_>) -> bool {
        m.target() == "sqlx::query"
    }
    fn event(&self, _: &Event<'_>) {
        STATEMENTS.fetch_add(1, Ordering::SeqCst);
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
async fn view(s: &Site, input: &Value) -> usize {
    let visitor = Actor::visitor(vec!["appointment:visit".to_owned()]);
    let before = STATEMENTS.load(Ordering::SeqCst);
    s.run_at(&visitor, "appointment.find_slots", input.clone(), now())
        .await
        .unwrap();
    STATEMENTS.load(Ordering::SeqCst) - before
}

#[tokio::test]
async fn the_reads_do_not_grow_with_doctors_or_days() {
    tracing::subscriber::set_global_default(Count).unwrap();
    // Open: days and the hours of one. Closed: the whole horizon is looked at.
    for open in [true, false] {
        let mut seen = Vec::new();
        for (doctors, horizon) in [(1, 14), (5, 14), (20, 14), (5, 90), (20, 90)] {
            let (s, svc, first) = clinic(doctors, horizon, open).await;
            for who in ["any", first.as_str()] {
                // One doctor has no "any".
                if doctors == 1 && who == "any" {
                    continue;
                }
                let input = json!({"service": svc, "provider": who, "day": "2026-12-16"});
                view(&s, &input).await;
                seen.push((doctors, horizon, view(&s, &input).await));
            }
        }
        println!("open {open}: {seen:?}");
        let first = seen[0].2;
        assert!(first > 0 && seen.iter().all(|x| x.2 == first), "{seen:?}");
        assert!(first <= 25, "{seen:?}");
    }
}
