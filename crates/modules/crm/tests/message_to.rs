//! A module that names a record gets, word for word, what the CRM's sender
//! answers for that record's number. The rows are those of
//! `docs/architecture/message-to-a-person.md`.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, Module, ModuleBuilder, SqliteConnection,
    Value, async_trait, json, sqlx,
};
use karb_module_crm::{Crm, direct};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// 12:30 and 02:30 in Tehran.
const DAY: &str = "2026-12-17T09:00:00Z";
const NIGHT: &str = "2026-12-16T23:00:00Z";
const LINE: &str = "لغو۱۱";
const PHONE: &str = "09120000000";

#[derive(Serialize, Deserialize, JsonSchema)]
struct Guest {
    name: String,
    #[schemars(extend("x-type" = "phone"))]
    phone: String,
}

impl Entity for Guest {
    const TYPE: &'static str = "guest";
    const LABEL: &'static str = "مهمان";
    const LABEL_PLURAL: &'static str = "مهمان‌ها";
    const TITLE_FIELD: &'static str = "name";
}

#[derive(Serialize, Deserialize, JsonSchema)]
struct Plain {
    name: String,
}

impl Entity for Plain {
    const TYPE: &'static str = "guest_plain";
    const LABEL: &'static str = "ساده";
    const LABEL_PLURAL: &'static str = "ساده‌ها";
    const TITLE_FIELD: &'static str = "name";
}

struct Guests;

impl Module for Guests {
    fn manifest(&self) -> &'static str {
        "id = \"guests\"\nversion = \"0.1.0\"\nlabel = \"مهمان\"\nkernel = \">=0.0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Guest>();
        m.entity::<Plain>();
        m.command_with(|db| Both { db });
        m.command_with(|db| Tell { db });
    }
}

type Rows = Vec<(String, String, String)>;

/// What a send left behind: the messages, and the CRM's count.
async fn left(conn: &mut SqliteConnection) -> Value {
    let queued: Rows = sqlx::query_as("SELECT channel, recipient, body FROM outbox ORDER BY rowid")
        .fetch_all(&mut *conn)
        .await
        .unwrap();
    let counted: Vec<(String, String)> =
        sqlx::query_as("SELECT decided_at, source FROM crm_outreach_direct ORDER BY id")
            .fetch_all(conn)
            .await
            .unwrap();
    json!({ "queued": queued, "counted": counted })
}

#[derive(Deserialize, JsonSchema)]
struct TellInput {
    id: String,
    body: String,
}

/// The old call and the new one, each on a transaction of its own that is
/// dropped, and the two checks.
struct Both {
    db: Db,
}

#[async_trait]
impl Command for Both {
    const NAME: &'static str = "guest.both";
    const DESCRIPTION: &'static str = "test";
    const PERMISSION: &'static str = "guest:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = TellInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: TellInput) -> Result<Value, CommandError> {
        // An outbox id is new each time: only that there is one is compared.
        let shape = |r: Result<String, &str>| match r {
            Ok(id) if !id.is_empty() => "queued".to_owned(),
            Ok(_) => "no id".to_owned(),
            Err(code) => code.to_owned(),
        };
        let row = self.db.get("guest", &i.id).await?.unwrap();
        let phone = row["data"]["phone"].as_str().unwrap();
        let mut tx = self.db.write(Self::NAME).await?;
        let sent = direct::send_sms(tx.conn(), ctx, "guests", phone, &i.body).await?;
        let old = json!([shape(sent), left(tx.conn()).await]);
        drop(tx);
        let mut tx = self.db.write(Self::NAME).await?;
        let sent = tx.message_to(ctx, "guest", &i.id, &i.body).await?;
        let new = json!([shape(sent), left(tx.conn()).await]);
        drop(tx);
        let mut read = self.db.read().await?;
        let now = ctx.clock.now();
        let old_check = direct::check_sms(read.conn(), now, phone, &i.body).await?;
        let new_check = self
            .db
            .may_message(read.conn(), now, "guest", &i.id, &i.body)
            .await?;
        assert_eq!(old_check, new_check);
        assert_eq!(new_check.is_ok(), new[0] == "queued");
        Ok(json!({ "old": old, "new": new }))
    }
}

/// The new call alone, to any type.
struct Tell {
    db: Db,
}

#[async_trait]
impl Command for Tell {
    const NAME: &'static str = "guest.tell";
    const DESCRIPTION: &'static str = "test";
    const PERMISSION: &'static str = "guest:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = TellInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: TellInput) -> Result<Value, CommandError> {
        let (type_, id) = i.id.split_once('/').unwrap();
        let mut tx = self.db.write(Self::NAME).await?;
        let sent = tx.message_to(ctx, type_, id, &i.body).await?;
        let mut read = self.db.read().await?;
        let may = self
            .db
            .may_message(read.conn(), ctx.clock.now(), type_, id, &i.body)
            .await?;
        assert_eq!(sent.clone().err(), may.err());
        Ok(json!(sent.err()))
    }
}

async fn site() -> Site {
    let s = Site::new(vec![Box::new(Guests), Box::new(Crm)]).await;
    settings(&s, json!({ "optout_line": LINE })).await;
    s
}

async fn settings(s: &Site, change: Value) {
    s.run("crm.outreach.settings_set", change).await.unwrap();
}

async fn guest(s: &Site, phone: &str) -> String {
    s.create("guest", json!({ "name": "مهمان", "phone": phone }))
        .await
        .unwrap()
}

async fn contact(s: &Site, business: &str, phone: &str, no: bool) {
    s.create(
        "crm_contact",
        json!({"business": business, "name": "مخاطب نمونه", "phone": phone,
               "how_obtained": "نمونه", "do_not_contact": no}),
    )
    .await
    .unwrap();
}

async fn business(s: &Site, name: &str) -> String {
    s.create("crm_business", json!({"name": name, "city": "شیراز"}))
        .await
        .unwrap()
}

/// Runs both and holds them equal; returns the answer and what was queued.
async fn both(s: &Site, id: &str, body: &str, now: &str) -> (String, Value) {
    let input = json!({ "id": id, "body": body });
    let out = s
        .run_at(s.owner(), "guest.both", input, now.parse().unwrap())
        .await
        .unwrap();
    assert_eq!(out["old"], out["new"], "{body}");
    (
        out["new"][0].as_str().unwrap().to_owned(),
        out["new"][1].clone(),
    )
}

/// The answer is this refusal, and nothing was queued or counted.
async fn refused(s: &Site, id: &str, body: &str, now: &str, code: &str) {
    let nothing = json!({ "queued": [], "counted": [] });
    assert_eq!(both(s, id, body, now).await, (code.to_owned(), nothing));
}

#[tokio::test]
async fn a_message_that_may_go_is_queued_and_counted_the_same() {
    let s = site().await;
    let id = guest(&s, PHONE).await;
    let (answer, left) = both(&s, &id, "سلام", DAY).await;
    assert_eq!(answer, "queued");
    assert_eq!(left["queued"].as_array().unwrap().len(), 1);
    assert_eq!(left["queued"][0][0], "sms");
    assert_eq!(left["queued"][0][2], format!("سلام\n{LINE}"));
    assert_eq!(left["counted"].as_array().unwrap().len(), 1);
    assert_eq!(left["counted"][0][1], "guests");
    // The line is added once.
    let ends = format!("سلام\n{LINE}");
    let (_, left) = both(&s, &id, &ends, DAY).await;
    assert_eq!(left["queued"][0][2], ends);
}

#[tokio::test]
async fn a_no_closes_the_same_people() {
    let s = site().await;
    // The number itself, in another spelling.
    let own = guest(&s, PHONE).await;
    // A colleague's no closes the business, and a business that shares a
    // number with it.
    let colleague = guest(&s, "09120000001").await;
    let twin = guest(&s, "09120000002").await;
    let free = guest(&s, "09120000009").await;
    let a = business(&s, "الف").await;
    contact(&s, &a, "+98 912 000 0000", true).await;
    contact(&s, &a, "09120000001", false).await;
    let b = business(&s, "ب").await;
    contact(&s, &b, "09120000001", false).await;
    contact(&s, &b, "09120000002", false).await;
    for id in [&own, &colleague, &twin] {
        refused(&s, id, "سلام", DAY, "do_not_contact").await;
    }
    assert_eq!(both(&s, &free, "سلام", DAY).await.0, "queued");
    // Two reasons: the first in the order of the rules is said.
    refused(&s, &own, "سلام", NIGHT, "do_not_contact").await;
}

#[tokio::test]
async fn the_settings_hold_the_same_messages_back() {
    let s = site().await;
    let id = guest(&s, PHONE).await;
    refused(&s, &id, "سلام", NIGHT, "quiet_hours").await;
    refused(&s, &id, &"ا".repeat(396), DAY, "body_too_long").await;
    let longest = "ا".repeat(400 - LINE.chars().count() - 1);
    assert_eq!(both(&s, &id, &longest, DAY).await.0, "queued");
    // The zone of the settings counts: midday in Tehran is 01:00 there.
    settings(&s, json!({ "timezone": "America/Los_Angeles" })).await;
    refused(&s, &id, "سلام", DAY, "quiet_hours").await;
    settings(&s, json!({ "timezone": "Asia/Tehran", "daily_cap": 2 })).await;
    // One message beside the drafts and one draft fill a day of two.
    sqlx::query("INSERT INTO crm_outreach_direct (decided_at, source) VALUES (?, 'x')")
        .bind("2026-12-17T08:00:00.000Z")
        .execute(s.pool())
        .await
        .unwrap();
    assert_eq!(both(&s, &id, "سلام", DAY).await.0, "queued");
    sqlx::query(
        "INSERT INTO crm_crm_outreach_draft (id, data, version, created_at, updated_at, search_key)
         VALUES ('d', json_object('state', 'sent', 'decided_at', ?1), 1, ?1, ?1, '')",
    )
    .bind("2026-12-17T08:00:00.000Z")
    .execute(s.pool())
    .await
    .unwrap();
    assert_eq!(both(&s, &id, "سلام", DAY).await.0, "cap_daily");
    let next_day = "2026-12-18T09:00:00Z";
    assert_eq!(both(&s, &id, "سلام", next_day).await.0, "queued");
}

#[tokio::test]
async fn no_line_and_no_mobile_are_refused_the_same() {
    let s = site().await;
    // A row from before numbers were checked: no form takes one today.
    let landline = guest(&s, "09120000003").await;
    sqlx::query(
        "UPDATE guests_guest SET data = json_set(data, '$.phone', '02112345678') WHERE id = ?",
    )
    .bind(&landline)
    .execute(s.pool())
    .await
    .unwrap();
    refused(&s, &landline, "سلام", DAY, "needs_mobile").await;
    let id = guest(&s, PHONE).await;
    settings(&s, json!({ "optout_line": "" })).await;
    refused(&s, &id, "سلام", DAY, "optout_missing").await;
}

#[tokio::test]
async fn the_rules_stand_while_the_crm_is_off() {
    let s = site().await;
    let id = guest(&s, PHONE).await;
    let no = guest(&s, "09120000001").await;
    let a = business(&s, "الف").await;
    contact(&s, &a, "09120000001", true).await;
    s.set_enabled("crm", false).await;
    assert_eq!(both(&s, &id, "سلام", DAY).await.0, "queued");
    refused(&s, &no, "سلام", DAY, "do_not_contact").await;
    refused(&s, &id, "سلام", NIGHT, "quiet_hours").await;
}

async fn tell(s: &Site, to: &str) -> Result<Value, CommandError> {
    let input = json!({ "id": to, "body": "سلام" });
    s.run_at(s.owner(), "guest.tell", input, DAY.parse().unwrap())
        .await
}

#[tokio::test]
async fn a_build_without_the_rules_sends_nothing_and_does_not_fail() {
    let s = Site::new(vec![Box::new(Guests)]).await;
    let id = guest(&s, PHONE).await;
    assert_eq!(tell(&s, &format!("guest/{id}")).await.unwrap(), "no_sender");
    assert!(s.outbox().await.is_empty());
}

#[tokio::test]
async fn only_a_record_of_ones_own_with_one_number() {
    let s = site().await;
    assert_eq!(tell(&s, "guest/nobody").await.unwrap(), "gone");
    let plain = s
        .create("guest_plain", json!({ "name": "ساده" }))
        .await
        .unwrap();
    for (to, says) in [
        (format!("guest_plain/{plain}"), "exactly one phone field"),
        ("crm_contact/x".to_owned(), "has no entity type"),
    ] {
        let e = format!("{:?}", tell(&s, &to).await.unwrap_err());
        assert!(e.contains(says), "{to}: {e}");
    }
    assert!(s.outbox().await.is_empty());
}
