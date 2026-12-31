//! One building's month, from records to posted lines, payments, corrections
//! and a reminder.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{CommandError, Value, json, sqlx};
use karb_module_charges::Charges;
use sqlx::AssertSqlSafe;

/// 1405-10-01 is 2026-12-22; noon in Tehran.
fn noon() -> DateTime<Utc> {
    "2027-01-05T08:30:00Z".parse().unwrap()
}

struct Site {
    s: TestSite,
    building: String,
    /// Three units; the third has no lease.
    units: [String; 3],
    leases: [String; 2],
    tenants: [String; 2],
}

async fn site() -> Site {
    let s = TestSite::new(vec![Box::new(Charges)]).await;
    let building = s
        .create(
            "charges_building",
            json!({"title": "ساختمان نمونه", "note": "کارت به کارت"}),
        )
        .await
        .unwrap();
    let mut units = vec![];
    for label in ["۱", "۲", "۳"] {
        let data = json!({"label": label, "building": building, "active": true});
        units.push(s.create("charges_unit", data).await.unwrap());
    }
    let mut tenants = vec![];
    for (name, phone) in [("مستأجر الف", "09120000001"), ("مستأجر ب", "09120000002")]
    {
        let data = json!({"name": name, "phone": phone});
        tenants.push(s.create("charges_tenant", data).await.unwrap());
    }
    let mut leases = vec![];
    for i in 0..2 {
        let data = json!({"unit": units[i], "tenant": tenants[i], "from": "2026-01-01",
            "rent_rial": 100_000_000});
        leases.push(s.create("charges_lease", data).await.unwrap());
    }
    Site {
        s,
        building,
        units: units.try_into().unwrap(),
        leases: leases.try_into().unwrap(),
        tenants: tenants.try_into().unwrap(),
    }
}

impl Site {
    async fn run(&self, command: &str, input: Value) -> Result<Value, CommandError> {
        self.s.run_at(self.s.owner(), command, input, noon()).await
    }

    async fn post(&self, request: &str) -> Result<Value, CommandError> {
        let input = json!({"building": self.building, "month": "1405-10",
            "shared_total_rial": 1000, "request_id": request});
        self.run("charges.month.post", input).await
    }

    async fn view(&self) -> Value {
        let input = json!({"building": self.building, "month": "۱۴۰۵-۱۰"});
        self.run("charges.month.view", input).await.unwrap()
    }

    async fn pay(&self, lease: usize, rial: i64, request: &str) -> Result<Value, CommandError> {
        let input = json!({"lease": self.leases[lease], "amount_rial": rial,
            "paid_on": "2027-01-04", "method": "card", "tracking": "123456",
            "request_id": request});
        self.run("charges.payment.record", input).await
    }

    async fn text(&self, sql: &'static str) -> Vec<String> {
        sqlx::query_scalar(sql)
            .fetch_all(self.s.pool())
            .await
            .unwrap()
    }
}

/// The code of a refusal on a field.
fn code(out: Result<Value, CommandError>) -> String {
    // A record's own hook refuses from inside the write, which wraps it.
    let refusal = match &out {
        Err(CommandError::Other(e)) => e.downcast_ref::<CommandError>(),
        Err(e) => Some(e),
        Ok(_) => None,
    };
    match refusal {
        Some(CommandError::Invalid(e)) => e.codes.values().next().cloned().unwrap_or_default(),
        _ => panic!("not a refusal: {out:?}"),
    }
}

#[tokio::test]
async fn a_month_is_previewed_posted_once_and_paid() {
    let st = site().await;
    let input = json!({"building": st.building, "month": "1405-10", "shared_total_rial": 1000});
    let seen = st.run("charges.month.preview", input).await.unwrap();
    // 1000 over three units; the empty third unit's share is the owner's.
    assert_eq!(seen["billed_rial"], 200_000_667);
    assert_eq!(seen["owner_rial"], 333);
    assert_eq!(seen["posted"], false);
    assert_eq!(st.view().await["expected_rial"], 0);

    let first = st.post("request-0001").await.unwrap();
    let again = st.post("request-0001").await.unwrap();
    assert_eq!(again["run"], first["run"]);
    assert_eq!(again["again"], true);
    assert_eq!(code(st.post("request-0002").await), "posted");

    st.pay(0, 100_000_334, "pay-00000001").await.unwrap();
    let twice = st.pay(0, 100_000_334, "pay-00000001").await.unwrap();
    assert_eq!(twice["again"], true);
    assert_eq!(code(st.pay(0, 5, "pay-00000001").await), "reused");
    st.pay(1, 100, "pay-00000002").await.unwrap();

    let view = st.view().await;
    assert_eq!(view["expected_rial"], 200_000_667);
    assert_eq!(view["received_rial"], 100_000_434);
    assert_eq!(view["owed_rial"], 100_000_233);
    assert_eq!(view["owing"].as_array().unwrap().len(), 1);
    assert_eq!(view["owing"][0]["tenant_name"], "مستأجر ب");
}

#[tokio::test]
async fn who_held_the_unit_on_the_first_owes_the_whole_month() {
    let st = site().await;
    // A lease from the 2nd of the month is not charged for it.
    let data = json!({"unit": st.units[2], "tenant": st.tenants[0], "from": "2026-12-23",
        "rent_rial": 5});
    st.s.create("charges_lease", data).await.unwrap();
    let input = json!({"building": st.building, "month": "1405-10"});
    let seen = st.run("charges.month.preview", input).await.unwrap();
    assert_eq!(seen["billed_rial"], 200_000_000);
}

#[tokio::test]
async fn one_unit_has_one_lease_at_a_time() {
    let st = site().await;
    let data = json!({"unit": st.units[0], "tenant": st.tenants[1], "from": "2027-05-01",
        "rent_rial": 1});
    assert_eq!(
        code(st.s.create("charges_lease", data).await.map(Value::from)),
        "overlap"
    );
}

#[tokio::test]
async fn a_line_is_corrected_by_its_opposite_once_and_never_changed() {
    let st = site().await;
    st.post("request-0001").await.unwrap();
    let paid = st.pay(0, 700, "pay-00000001").await.unwrap()["line"].clone();
    let back = st
        .run(
            "charges.line.reverse",
            json!({"line": paid, "reason": "اشتباه"}),
        )
        .await
        .unwrap()["line"]
        .clone();
    assert_eq!(st.view().await["received_rial"], 0);
    let twice = json!({"line": paid, "reason": "دوباره"});
    assert_eq!(
        code(st.run("charges.line.reverse", twice).await),
        "reversed"
    );
    let undo = json!({"line": back, "reason": "برگشت"});
    assert_eq!(
        code(st.run("charges.line.reverse", undo).await),
        "is_reversal"
    );
    for sql in [
        "UPDATE charges_line SET amount_rial = 1",
        "DELETE FROM charges_line",
        "UPDATE charges_run SET month = '1405-11'",
        "DELETE FROM charges_run",
    ] {
        assert!(
            sqlx::query(sql).execute(st.s.pool()).await.is_err(),
            "{sql}"
        );
    }
}

#[tokio::test]
async fn money_is_written_by_a_person_and_never_with_a_card_number() {
    let st = site().await;
    let input = json!({"lease": st.leases[0], "amount_rial": 1, "paid_on": "2027-01-04",
        "method": "card", "tracking": "۶۰۳۷-۹۹۱۱-۲۲۳۳-۴۴۵۵", "request_id": "pay-00000009"});
    assert_eq!(
        code(st.run("charges.payment.record", input.clone()).await),
        "card_number"
    );
    for actor in [st.s.agent(), st.s.visitor()] {
        let out =
            st.s.run_at(&actor, "charges.payment.record", input.clone(), noon())
                .await;
        assert!(out.is_err());
    }
    assert!(st.text("SELECT kind FROM charges_line").await.is_empty());
}

#[tokio::test]
async fn a_reminder_is_sent_to_who_owes_once_a_week_and_not_at_night() {
    let st = site().await;
    let remind = |lease: usize| json!({"lease": st.leases[lease]});
    let send = "charges.reminder.send";
    assert_eq!(code(st.run(send, remind(0)).await), "nothing_owed");
    st.post("request-0001").await.unwrap();
    let night = "2027-01-05T18:00:00Z".parse().unwrap();
    let out = st.s.run_at(st.s.owner(), send, remind(0), night).await;
    assert_eq!(code(out), "night");
    // 21:30 in Tehran is 18:00 in Lisbon: the hours are the site's.
    st.s.set_zone(chrono_tz::Europe::Lisbon).await;
    let late = "2027-01-05T21:30:00Z".parse().unwrap();
    let out = st.s.run_at(st.s.owner(), send, remind(0), late).await;
    assert_eq!(code(out), "night");
    let out = st.s.run_at(&st.s.agent(), send, remind(0), noon()).await;
    assert!(matches!(out, Err(CommandError::NeedsApproval)), "{out:?}");

    // A sign-in name may hold a space.
    let mut desk = st.s.owner().clone();
    desk.username = "دفتر فروش".into();
    let out = st.s.run_at(&desk, send, remind(0), noon()).await;
    out.unwrap();
    assert_eq!(code(st.run(send, remind(0)).await), "too_soon");
    let sent = st.text("SELECT body FROM outbox").await;
    assert_eq!(sent.len(), 1);
    assert!(
        sent[0].contains("ساختمان نمونه") && sent[0].contains("۱۰٬۰۰۰٬۰۳۳"),
        "{sent:?}"
    );
    assert!(!sent[0].contains("مستأجر"), "{sent:?}");
    // One row for one message, the sender by sign-in name.
    let kept = st
        .text("SELECT by_user || ' ' || lease_id FROM charges_reminder")
        .await;
    assert_eq!(kept, [format!("دفتر فروش {}", st.leases[0])]);
    assert!(
        st.view()
            .await
            .to_string()
            .contains("\"reminded_at\":\"2027-")
    );

    // Due again a week later, and counted from that row.
    let week = noon() + chrono::Duration::days(7) - chrono::Duration::minutes(1);
    let out = st.s.run_at(st.s.owner(), send, remind(0), week).await;
    assert_eq!(code(out), "too_soon");
    let due = noon() + chrono::Duration::days(7) + chrono::Duration::minutes(1);
    let out = st.s.run_at(st.s.owner(), send, remind(0), due).await;
    out.unwrap();
    assert_eq!(st.text("SELECT body FROM outbox").await.len(), 2);
    let rows = st.text("SELECT at FROM charges_reminder").await;
    assert_eq!(rows.len(), 2);
}

#[tokio::test]
async fn a_name_and_number_are_erased_and_never_logged() {
    let st = site().await;
    st.post("request-0001").await.unwrap();
    let input = json!({"tenant": st.tenants[0]});
    st.run("charges.tenant.erase", input).await.unwrap();
    let row = st.s.get("charges_tenant", &st.tenants[0]).await.unwrap();
    assert!(row["data"]["phone"].is_null());
    assert_ne!(row["data"]["name"], "مستأجر الف");
    // The money stays.
    assert_eq!(st.view().await["owed_rial"], 200_000_667);
    let log = st
        .text("SELECT coalesce(before,'') || coalesce(after,'') FROM event_log")
        .await
        .join(" ");
    for private in ["مستأجر الف", "مستأجر ب", "9120000001", "9120000002"] {
        assert!(!log.contains(private), "{private} is logged");
    }
}

#[tokio::test]
async fn two_years_after_the_lease_ends_a_settled_tenant_is_blanked() {
    let st = site().await;
    st.post("request-0001").await.unwrap();
    st.pay(0, 100_000_334, "pay-00000001").await.unwrap();
    for lease in &st.leases {
        let row = st.s.get("charges_lease", lease).await.unwrap();
        let mut data = row["data"].clone();
        data["until"] = json!("2027-02-01");
        let input = json!({"id": lease, "version": row["version"], "data": data});
        st.run("charges_lease.update", input).await.unwrap();
    }
    let later = "2029-03-01T00:00:00Z".parse().unwrap();
    let out =
        st.s.run_at(st.s.owner(), "charges.retention", json!({}), later)
            .await
            .unwrap();
    // The one who still owes keeps their name.
    assert_eq!(out["erased"], 1);
    let kept = st.s.get("charges_tenant", &st.tenants[1]).await.unwrap();
    assert_eq!(kept["data"]["name"], "مستأجر ب");
}

#[tokio::test]
async fn what_has_money_stays_and_a_module_switched_off_does_nothing() {
    let st = site().await;
    st.post("request-0001").await.unwrap();
    let row = st.s.get("charges_lease", &st.leases[0]).await.unwrap();
    let input = json!({"id": st.leases[0], "version": row["version"]});
    assert!(st.run("charges_lease.delete", input).await.is_err());
    st.s.set_enabled("charges", false).await;
    assert!(matches!(
        st.pay(0, 1, "pay-00000001").await,
        Err(CommandError::ModuleDisabled)
    ));
}

#[tokio::test]
async fn a_building_is_set_up_at_once_and_a_refused_row_saves_nothing() {
    let site = TestSite::new(vec![Box::new(Charges)]).await;
    let building = site
        .create("charges_building", json!({"title": "ساختمان"}))
        .await
        .unwrap();
    let made = site
        .run(
            "charges.setup.units",
            json!({"building": building, "from": 1, "to": 25}),
        )
        .await
        .unwrap();
    assert_eq!(made["added"], 25);
    let again = site
        .run(
            "charges.setup.units",
            json!({"building": building, "from": 1, "to": 26}),
        )
        .await
        .unwrap();
    assert_eq!(again["added"], 1);

    let count = |table: &'static str| {
        let pool = site.pool().clone();
        async move {
            let sql = format!("SELECT COUNT(*) FROM {table}");
            sqlx::query_scalar::<_, i64>(AssertSqlSafe(sql))
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    let row = |unit: &str| {
        json!({"unit": unit, "name": "مستأجر ساختگی", "phone": "۰۹۱۲۰۰۰۰۰۰۰",
               "rent_rial": 1000, "from": "2026-01-01"})
    };
    let refused = site
        .run(
            "charges.setup.leases",
            json!({"building": building, "rows": [row("۱"), row("99")]}),
        )
        .await
        .unwrap_err();
    assert!(
        format!("{refused:?}").contains("/rows/1/unit"),
        "{refused:?}"
    );
    assert_eq!(count("charges_charges_tenant").await, 0);
    let twice = site
        .run(
            "charges.setup.leases",
            json!({"building": building, "rows": [row("2"), row("2")]}),
        )
        .await
        .unwrap_err();
    assert!(format!("{twice:?}").contains("/rows/1/from"), "{twice:?}");
    assert_eq!(count("charges_charges_lease").await, 0);

    let out = site
        .run(
            "charges.setup.leases",
            json!({"building": building, "rows": [row("۱"), row("2")]}),
        )
        .await
        .unwrap();
    assert_eq!(out["added"], 2);
    assert_eq!(count("charges_charges_lease").await, 2);
}

impl Site {
    /// The record's update with some fields changed.
    async fn change(&self, type_: &str, id: &str, with: Value) -> Result<Value, CommandError> {
        let row = self.s.get(type_, id).await.unwrap();
        let mut data = row["data"].clone();
        for (k, v) in with.as_object().unwrap() {
            data[k] = v.clone();
        }
        let input = json!({"id": id, "data": data, "version": row["version"]});
        self.run(&format!("{type_}.update"), input).await
    }
}

#[tokio::test]
async fn a_unit_in_a_posted_month_stays_in_its_building() {
    let st = site().await;
    let other =
        st.s.create("charges_building", json!({"title": "ساختمان دوم"}))
            .await
            .unwrap();
    st.post("request-0001").await.unwrap();
    // A let unit has money lines; the empty one is only in the month's run.
    for unit in [&st.units[0], &st.units[2]] {
        let out = st
            .change("charges_unit", unit, json!({"building": other}))
            .await;
        assert_eq!(code(out), "has_money");
    }
    st.change("charges_unit", &st.units[0], json!({"area": 80.0}))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_lease_with_money_lines_keeps_its_tenant_and_unit() {
    let st = site().await;
    st.change(
        "charges_lease",
        &st.leases[0],
        json!({"tenant": st.tenants[1]}),
    )
    .await
    .unwrap();
    st.change(
        "charges_lease",
        &st.leases[0],
        json!({"tenant": st.tenants[0]}),
    )
    .await
    .unwrap();
    st.post("request-0001").await.unwrap();
    for with in [
        json!({"tenant": st.tenants[1]}),
        json!({"unit": st.units[2]}),
    ] {
        let out = st.change("charges_lease", &st.leases[0], with).await;
        assert_eq!(code(out), "fixed");
    }
    // It can still be ended, and its rent changed for the months to come.
    let with = json!({"until": "2027-03-01", "rent_rial": 5});
    st.change("charges_lease", &st.leases[0], with)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_day_is_written_in_full() {
    let st = site().await;
    for (key, bad) in [("from", "2027-2-01"), ("until", "2026-9-1")] {
        let mut data = json!({"unit": st.units[2], "tenant": st.tenants[0],
            "from": "2026-01-01", "rent_rial": 5});
        data[key] = json!(bad);
        let out = st.s.create("charges_lease", data).await.map(Value::from);
        assert_eq!(code(out), "date", "{bad}");
    }
    let input = json!({"lease": st.leases[0], "amount_rial": 1, "paid_on": "2027-1-4",
        "method": "cash", "request_id": "pay-00000001"});
    assert_eq!(code(st.run("charges.payment.record", input).await), "date");
}

#[tokio::test]
async fn an_amount_or_expense_sent_twice_is_written_once() {
    let st = site().await;
    let charge = json!({"lease": st.leases[0], "month": "1405-10", "amount_rial": 7,
        "title": "کلید", "request_id": "charge-000001"});
    let first = st.run("charges.charge.add", charge.clone()).await.unwrap();
    let again = st.run("charges.charge.add", charge).await.unwrap();
    assert_eq!(again["line"], first["line"]);
    let expense = json!({"building": st.building, "category": "lift", "title": "تعمیر",
        "amount_rial": 9, "spent_on": "2027-01-02", "request_id": "expense-00001"});
    let first = st
        .run("charges.expense.add", expense.clone())
        .await
        .unwrap();
    let again = st.run("charges.expense.add", expense).await.unwrap();
    assert_eq!(again["expense"], first["expense"]);
    let account = st
        .run("charges.unit.account", json!({"unit": st.units[0]}))
        .await
        .unwrap();
    assert_eq!(account["balance_rial"], 7);
}

#[tokio::test]
async fn erasing_a_tenant_blanks_what_was_typed_on_their_lines() {
    let st = site().await;
    let charge = json!({"lease": st.leases[0], "month": "1405-10", "amount_rial": 7,
        "title": "کلید برای مستأجر الف", "request_id": "charge-000001"});
    let line = st.run("charges.charge.add", charge).await.unwrap()["line"].clone();
    st.run(
        "charges.line.reverse",
        json!({"line": line, "reason": "مستأجر الف پس داد"}),
    )
    .await
    .unwrap();
    st.run("charges.tenant.erase", json!({"tenant": st.tenants[0]}))
        .await
        .unwrap();
    let typed = st
        .text("SELECT title || tracking FROM charges_line")
        .await
        .join(" ");
    assert!(!typed.contains("الف"), "{typed}");
    // The amounts stay, and nothing else about a line may change.
    let sum = st
        .text("SELECT CAST(SUM(amount_rial) AS TEXT) FROM charges_line")
        .await;
    assert_eq!(sum, ["0"]);
    assert!(
        sqlx::query("UPDATE charges_line SET title = 'x'")
            .execute(st.s.pool())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_tenant_who_never_had_a_lease_is_due_two_years_after_the_record() {
    let st = site().await;
    let id =
        st.s.create("charges_tenant", json!({"name": "مستأجر پ"}))
            .await
            .unwrap();
    // The record's age counts from the real clock, which wrote it.
    let later = Utc::now() + chrono::Duration::days(2 * 366 + 1);
    st.s.run_at(st.s.owner(), "charges.retention", json!({}), later)
        .await
        .unwrap();
    let row = st.s.get("charges_tenant", &id).await.unwrap();
    assert_ne!(row["data"]["name"], "مستأجر پ");
}

#[tokio::test]
async fn a_lease_has_a_start_date_on_every_road() {
    let st = site().await;
    for from in [json!(""), Value::Null] {
        let data = json!({"unit": st.units[2], "tenant": st.tenants[0], "from": from,
            "rent_rial": 5});
        let out = st.s.create("charges_lease", data).await.map(Value::from);
        assert!(out.is_err(), "{out:?}");
    }
    let out = st
        .change("charges_lease", &st.leases[0], json!({"from": ""}))
        .await;
    assert_eq!(code(out), "date");
    let input = json!({"building": st.building, "rows": [{"unit": "۳",
        "name": "مستأجر ساختگی", "rent_rial": 1, "from": ""}]});
    assert_eq!(code(st.run("charges.setup.leases", input).await), "date");
}

/// Rent and charges are whole rials in Jalali months: on a site whose
/// currency is not rial every command that takes or computes an amount is
/// closed (ADR 0609, M3b). One table through all nine, so a tenth added
/// later without the guard shows up here as a missing row.
#[tokio::test]
async fn the_building_ledger_is_closed_on_a_site_that_is_not_rial() {
    let st = site().await;
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('currency', '{"code":"EUR"}', 1)"#,
    )
    .execute(st.s.pool())
    .await
    .unwrap();
    let (b, l) = (&st.building, &st.leases[0]);
    let table = [
        (
            "charges.month.preview",
            json!({"building": b, "month": "1405-10"}),
        ),
        (
            "charges.month.post",
            json!({"building": b, "month": "1405-10", "request_id": "r1"}),
        ),
        ("charges.setup.leases", json!({"building": b, "rows": []})),
        ("charges.reminder.send", json!({"lease": l})),
        (
            "charges.charge.add",
            json!({"lease": l, "month": "1405-10", "amount_rial": 1000,
                "title": "x", "request_id": "r2"}),
        ),
        (
            "charges.payment.record",
            json!({"lease": l, "amount_rial": 1000, "paid_on": "2027-01-05",
                "method": "cash", "tracking": "", "request_id": "r3"}),
        ),
        ("charges.line.reverse", json!({"line": 1, "reason": "x"})),
        (
            "charges.expense.add",
            json!({"building": b, "category": "x", "title": "x", "amount_rial": 1000,
                "spent_on": "2027-01-05", "request_id": "r4"}),
        ),
        (
            "charges.expense.reverse",
            json!({"expense": 1, "reason": "x"}),
        ),
    ];
    assert_eq!(table.len(), 9);
    for (name, input) in table {
        let err = st.s.run(name, input).await.unwrap_err();
        assert!(
            format!("{err:?}").contains("currency_closed"),
            "{name}: {err:?}"
        );
    }
}

/// What a new lease leaves: its row and its events, the title the unit's
/// label whatever was sent.
#[tokio::test]
async fn a_new_lease_carries_its_units_label() {
    let st = site().await;
    let data = json!({"unit": st.units[2], "tenant": st.tenants[0], "from": "2026-01-01",
        "rent_rial": 1, "title": "typed"});
    let id = st.s.create("charges_lease", data).await.unwrap();
    let (pool, key) = (st.s.pool(), &id);
    let row = |sql: &'static str| async move {
        sqlx::query_scalar::<_, String>(sql)
            .bind(key)
            .fetch_all(pool)
            .await
            .unwrap()
    };
    let kept = row("SELECT data FROM charges_charges_lease WHERE id = ?").await;
    let want = format!(
        "{{\"deposit_rial\":0,\"from\":\"2026-01-01\",\"pay_day\":0,\"rent_rial\":1,\
         \"tenant\":\"{}\",\"title\":\"۳\",\"unit\":\"{}\",\"until\":null}}",
        st.tenants[0], st.units[2]
    );
    assert_eq!(kept, [want]);
    let rest =
        row("SELECT version || '|' || search_key FROM charges_charges_lease WHERE id = ?").await;
    // The key folds digits.
    assert_eq!(rest, ["1|3"]);
    let log = row(
        "SELECT event || '|' || coalesce(changed, '') || '|' || coalesce(after, '')
         FROM event_log WHERE entity_id = ? ORDER BY seq",
    )
    .await;
    let after = format!(
        "{{\"deposit_rial\":0,\"from\":\"2026-01-01\",\"pay_day\":0,\"rent_rial\":1,\
         \"tenant\":\"{}\",\"unit\":\"{}\",\"until\":null}}",
        st.tenants[0], st.units[2]
    );
    let changed =
        "[\"deposit_rial\",\"from\",\"pay_day\",\"rent_rial\",\"tenant\",\"title\",\"unit\"]";
    assert_eq!(log, [format!("charges_lease.created|{changed}|{after}")]);
}

/// F's law for timed jobs: one bad row does not stop the others.
#[tokio::test]
async fn a_tenant_whose_record_is_refused_leaves_the_others_to_be_blanked() {
    let st = site().await;
    let mut ids = vec![];
    for name in ["مستأجر پ", "مستأجر ت"] {
        let data = json!({ "name": name });
        ids.push(st.s.create("charges_tenant", data).await.unwrap());
    }
    ids.sort();
    // The first in the round no longer passes its form.
    let spoil = "UPDATE charges_charges_tenant SET data = json_set(data, '$.until', 5)
                 WHERE id = ?";
    sqlx::query(spoil)
        .bind(&ids[0])
        .execute(st.s.pool())
        .await
        .unwrap();
    // The fixture's two have leases with no end, so they are never due.
    let later = Utc::now() + chrono::Duration::days(2 * 366 + 1);
    let run = || {
        st.s.run_at(st.s.owner(), "charges.retention", json!({}), later)
    };
    let name = async |id: &str| {
        let row = st.s.get("charges_tenant", id).await.unwrap();
        row["data"]["name"].clone()
    };
    let before = name(&ids[0]).await;
    assert_eq!(run().await.unwrap(), json!({"erased": 1, "left_out": 1}));
    assert_eq!(name(&ids[0]).await, before);
    assert_ne!(name(&ids[1]).await, "مستأجر ت");
    // Only the bad one is left: the job says it failed.
    assert!(run().await.is_err());
}
