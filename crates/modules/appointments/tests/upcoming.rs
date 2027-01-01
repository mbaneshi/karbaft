//! `appointment.upcoming`, whose list is read with the SQL in `src/sql`: real
//! bookings with the answers it always gave, and what a broken row does to it.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json, sqlx};
use karb_module_appointments::Appointments;

struct Clinic {
    site: Site,
    place: String,
    service: String,
    doctors: [String; 2],
}

/// One place without a zone of its own, a service and two doctors.
async fn clinic() -> Clinic {
    let site = Site::new(vec![Box::new(Appointments)]).await;
    let place = json!({"name": "مطب"});
    let place = site.create("location", place).await.unwrap();
    let service = json!({"name": "ویزیت", "duration_min": 30, "location": place});
    let service = site.create("service", service).await.unwrap();
    let a = json!({"name": "دکتر الف", "location": place});
    let b = json!({"name": "دکتر ب", "location": place});
    let doctors = [
        site.create("provider", a).await.unwrap(),
        site.create("provider", b).await.unwrap(),
    ];
    Clinic {
        site,
        place,
        service,
        doctors,
    }
}

impl Clinic {
    async fn book(&self, doctor: usize, start: &str, end: &str, status: &str) -> String {
        let row = json!({
            "service": self.service, "provider": self.doctors[doctor],
            "location": self.place, "location_mode": "in_person",
            "start_at": start, "end_at": end, "local_date": &start[..10],
            "status": status, "name": "نمونه", "mobile": "09120000000",
            "source": "staff", "hold_expires_at": "2099-01-01T00:00:00.000Z",
        });
        self.site.create("booking", row).await.unwrap()
    }

    /// The answer on 15 December 2026 at 20:00 UTC.
    async fn ask(&self, input: Value) -> Result<Value, CommandError> {
        let now = "2026-12-15T20:00:00Z".parse().unwrap();
        let owner = self.site.owner();
        self.site
            .run_at(owner, "appointment.upcoming", input, now)
            .await
    }

    async fn ids(&self, input: Value) -> Vec<String> {
        let out = self.ask(input).await.unwrap();
        let rows = out["bookings"].as_array().unwrap().iter();
        rows.map(|r| r["id"].as_str().unwrap().to_owned()).collect()
    }
}

/// The moment decides, in whatever zone's hours it was stored; equal starts
/// come by id; the limit counts what is shown.
#[tokio::test]
async fn the_list_goes_by_the_moment_and_carries_the_names() {
    let c = clinic().await;
    let at_19 = ("2026-12-15T19:00:00.000Z", "2026-12-15T19:30:00.000Z");
    let a = c.book(0, at_19.0, at_19.1, "attended").await;
    // The same moment, though its text says the 16th.
    let east = ("2026-12-16T01:00:00+06:00", "2026-12-16T01:30:00+06:00");
    let b = c.book(1, east.0, east.1, "cancelled").await;
    // Still ahead, though its text says noon of the 15th.
    let west = ("2026-12-15T12:00:00-11:00", "2026-12-15T12:30:00-11:00");
    let ahead = c.book(0, west.0, west.1, "pending_approval").await;
    let june = ("2026-06-01T08:00:00.000Z", "2026-06-01T08:30:00.000Z");
    let old = c.book(0, june.0, june.1, "booked").await;
    let held = ("2026-12-15T17:00:00.000Z", "2026-12-15T17:30:00.000Z");
    c.book(0, held.0, held.1, "held").await;

    let out = c.ask(json!({})).await.unwrap();
    assert_eq!(out["waiting"], 1);
    let row = &out["bookings"][0];
    assert_eq!(out["bookings"].as_array().unwrap().len(), 1);
    assert_eq!(row["id"], ahead.as_str());
    assert_eq!(row["service"], "ویزیت");
    assert_eq!(row["provider"], "دکتر الف");
    assert_eq!(row["mobile"], "09120000000");
    // The site's own zone, Tehran: 23:00 UTC is 02:30.
    assert_eq!(row["start_label"], "۰۲:۳۰");

    let mut same = vec![a, b];
    same.sort();
    assert_eq!(c.ids(json!({"past": true, "limit": 2})).await, same);
    same.push(old.clone());
    assert_eq!(c.ids(json!({"past": true})).await, same);
    let live = json!({"past": true, "live": true, "limit": 1});
    assert_eq!(c.ids(live).await, [old]);
}

/// A row whose data is not JSON: the database refuses such a booking, service
/// or doctor; a broken place makes the list an error where a booking it asks
/// about names it, never a list with a wrong hour, and nothing elsewhere.
#[tokio::test]
async fn a_broken_row_is_an_error_where_it_is_named_and_nothing_elsewhere() {
    let mut c = clinic().await;
    let past = ("2026-12-14T08:00:00.000Z", "2026-12-14T08:30:00.000Z");
    let coming = ("2026-12-17T08:00:00.000Z", "2026-12-17T08:30:00.000Z");
    let first = c.book(0, past.0, past.1, "attended").await;
    let second = json!({"name": "شعبهٔ دو"});
    c.place = c.site.create("location", second).await.unwrap();
    c.book(1, coming.0, coming.1, "booked").await;
    let broken = async |table: &str, id: &str| {
        let sql = format!("UPDATE appointments_{table} SET data = '{{' WHERE id = ?");
        let sql = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(id.to_owned());
        sql.execute(c.site.pool()).await
    };
    assert!(broken("booking", &first).await.is_err());
    assert!(broken("service", &c.service).await.is_err());
    assert!(broken("provider", &c.doctors[1]).await.is_err());
    broken("location", &c.place).await.unwrap();

    assert!(c.ask(json!({})).await.is_err());
    assert_eq!(c.ids(json!({"past": true})).await, [first]);
}

/// A service, a doctor and a place that are gone leave their part empty; so do
/// a place without a zone and a booking's own field that is not a text.
#[tokio::test]
async fn what_is_missing_reads_as_empty() {
    let c = clinic().await;
    let coming = ("2026-12-17T08:00:00.000Z", "2026-12-17T08:30:00.000Z");
    c.book(0, coming.0, coming.1, "booked").await;
    let change = async |sql: &'static str| {
        sqlx::query(sql).execute(c.site.pool()).await.unwrap();
        c.ask(json!({})).await.unwrap()["bookings"][0].clone()
    };
    let row =
        change("UPDATE appointments_location SET data = json_remove(data, '$.timezone')").await;
    assert_eq!(row["start_label"], "۱۱:۳۰");
    let row = change("DELETE FROM appointments_location").await;
    assert_eq!(row["start_label"], "۱۱:۳۰");
    let row = change("DELETE FROM appointments_provider").await;
    assert_eq!(
        (&row["provider"], &row["service"]),
        (&json!(""), &json!("ویزیت"))
    );
    let row = change("DELETE FROM appointments_service").await;
    assert_eq!(row["service"], "");
    let row = change("UPDATE appointments_booking SET data = json_set(data, '$.name', 7)").await;
    assert_eq!(
        (&row["name"], &row["status"]),
        (&json!(""), &json!("booked"))
    );
}

/// Each reads the bookings by an index. The way SQLite takes is its own
/// choice: this is where a new version of it would be noticed.
#[tokio::test]
async fn the_lists_and_the_count_go_by_an_index() {
    let site = Site::new(vec![Box::new(Appointments)]).await;
    let source = include_str!("../src/sql/upcoming.rs");
    for (name, index) in [
        ("AHEAD", "appointments_booking_end"),
        ("PAST", "appointments_booking_start"),
        ("WAITING", "appointments_booking_end"),
    ] {
        let sql = source.split_once(&format!("const {name}: &str = \""));
        let sql = sql.unwrap().1.split_once("\";").unwrap().0;
        let plan = sqlx::AssertSqlSafe(format!("EXPLAIN QUERY PLAN {sql}"));
        let plan = sqlx::query_as::<_, (i64, i64, i64, String)>(plan);
        let plan = plan.bind(0).bind(false).bind(50);
        let plan = plan.fetch_all(site.pool()).await.unwrap();
        let steps: Vec<String> = plan.into_iter().map(|step| step.3).collect();
        assert!(steps.iter().any(|s| s.contains(index)), "{name}: {steps:?}");
    }
}
