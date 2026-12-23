//! One building's month, from records to posted lines, payments, corrections
//! and a reminder.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{CommandError, Value, json, sqlx};
use karb_module_charges::Charges;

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
    let out = st.s.run_at(&st.s.agent(), send, remind(0), noon()).await;
    assert!(matches!(out, Err(CommandError::NeedsApproval)), "{out:?}");

    st.run(send, remind(0)).await.unwrap();
    assert_eq!(code(st.run(send, remind(0)).await), "too_soon");
    let sent = st.text("SELECT body FROM outbox").await;
    assert_eq!(sent.len(), 1);
    assert!(
        sent[0].contains("ساختمان نمونه") && sent[0].contains("۱۰٬۰۰۰٬۰۳۳"),
        "{sent:?}"
    );
    assert!(!sent[0].contains("مستأجر"), "{sent:?}");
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
