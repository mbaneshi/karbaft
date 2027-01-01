//! H0-7: kernel invariant tests over the full application registry
//! (`REVIEW_ROUND_2.md` §A.3, amended; baseline §2).
//!
//! - **K1 / F3** complete atomic audit: every registered mutating command,
//!   with a failure injected after its write (at each event it appends, and
//!   at each outbox row it enqueues), leaves no row, no event and no outbox
//!   change behind; on success, business state never changes without an event.
//! - **K2** infrastructure writes (sessions, link codes, outbox delivery,
//!   heartbeat, analytics) never change business state.
//! - **K3 / F4** commands never call providers: every command runs against
//!   recording fake providers; effects go through the outbox.
//!
//! Commands are enumerated from `Commands::list()`, so a new command is
//! covered automatically, or fails here until it has a fixture.

use async_trait::async_trait;
use karb_core::clock::to_db;
use karb_core::{
    auth::{self, Actor, ActorKind},
    capability::{
        AiProvider, AiRequest, AiResponse, Capabilities, CapabilityError, Delivery, FakeAi,
        FakeMessenger, FakePayments, FakeSms, Inquiry, MessengerProvider, PaymentError,
        PaymentProvider, PaymentStart, Report, SmsProvider, Update, Verified,
    },
    config::Config,
    ctx::Ctx,
    module::Module,
    notify, outbox,
};
use karb_server::app::{AppState, build_state};
use karb_site::SiteModule;
use karb_site::changeset::Op;
use karb_visits::analytics::Visit;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{AssertSqlSafe, SqlitePool};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Tables an infrastructure path may write without an event (K2): their
/// rows are operational state, never business state. `chat_link` is not
/// here: linking and unlinking append `user.chat_linked`/`user.chat_unlinked`,
/// so an unaudited write to it must still fail.
const INFRASTRUCTURE: &[&str] = &[
    "sessions",
    "notify_link_codes",
    "chat_link_code",
    "outbox",
    // Provider events the route accepted: operational state; what a handler does with one is
    // audited by the handler's own command (F2b, F2c).
    "inbound_event",
    "job_state",
    "job_once",
    "subscription_bookmark",
    "agent_message",
    "bot_turn",
    "ai_invocation",
    "heartbeat",
    // What the control room's poller saw (`fleet.report.keep`): declared unlogged.
    "fleet_host_report",
    "fleet_site_day",
    "pageview_daily",
    "visit_session",
    "visit_daily",
    "visit_daily_page",
    "visit_daily_source",
    "visit_daily_dim",
    "visit_daily_place",
    "visit_daily_click",
    "visit_daily_flow",
];

/// The audit trail itself (append-only).
const AUDIT_TRAIL: &[&str] = &["event_log", "revisions", "audit"];

/// Business data with no event of its own: it is written only inside its
/// owner's command, in the same transaction as the owner's event. A page's
/// versions are written under `page.*`, the theme's under `settings.update`
/// (stage 7, #725). They are deliberately in neither list above, so K1
/// treats them as business tables: a write to them without an event, or one
/// a failed command leaves behind, still fails here.
const UNDER_OWNER_EVENT: &[&str] = &["document", "document_version", "document_pin"];

/// Pure reads: they write nothing, so K1 holds for them trivially and the
/// fault injection has nothing to bite on. K3 still runs them.
/// `appointment.find_slots`: free times only, no personal data, no event.
/// `appointment.day`, `appointment.upcoming`: the schedule, read-only.
/// `crm.outreach.check`: whether a draft would be approved, on a read snapshot.
/// `lead.followup.check`: whether a lead still waits for a follow-up; a yes or
/// no, nothing about the person, no event.
/// `job.list`: the state of each job, read-only.
/// `engine.workflow.list`: the site's workflows and their switches, read-only.
/// `document.history`, `document.get`: a document's versions, read-only.
/// `crm.stage_history`, `crm.payments`: the recorded changes and payments.
/// `crm.first_contact.prepare`: a prepared message for a person, read-only.
/// `shop_order.waiting`: three counts, read-only.
/// `crm.contact.closed`: who must not be contacted, read-only.
const READS: &[&str] = &[
    "crm.notice.clients",
    "crm.notice.preview",
    "crm.notice.result",
    #[cfg(feature = "content")]
    "content.publication.list",
    #[cfg(feature = "content")]
    "content.plan.week",
    "appointment.find_slots",
    "appointment.day",
    "appointment.upcoming",
    "appointment.hours.get",
    "crm.outreach.check",
    #[cfg(feature = "leads")]
    "lead.followup.check",
    "job.list",
    "engine.workflow.list",
    "document.history",
    "document.get",
    // The caller's own access keys, read-only (a build with the `mcp` feature).
    #[cfg(feature = "mcp")]
    "mcp.key.list",
    "crm.stage_history",
    "crm.payments",
    "crm.first_contact.prepare",
    "shop_order.waiting",
    "crm.offer.preview",
    "crm.offer.list",
    "crm.offer.states",
    "crm.contact.closed",
    #[cfg(feature = "charges")]
    "charges.month.preview",
    #[cfg(feature = "charges")]
    "charges.month.view",
    #[cfg(feature = "charges")]
    "charges.unit.account",
    #[cfg(feature = "charges")]
    "charges.expense.list",
    #[cfg(feature = "charges")]
    "charges.leases.ending",
    // Conversations: the list and one thread, read-only.
    #[cfg(feature = "channels")]
    "channels.threads",
    #[cfg(feature = "channels")]
    "channels.thread",
    // Colleagues: the list writes nothing, and the server's place for ending
    // a switched-off user's turns does nothing until the engine offers it.
    "users.list",
    "colleagues.end_turns",
];

/// Commands allowed to call a provider, and the one call each may make.
/// `wallet.topup_request`: the gateway handshake is interactive (the payer
/// is redirected now, so it cannot wait for the outbox). The call happens
/// only after the intent and its event commit, which the recorder checks,
/// and a failure is recorded by a later audited transaction (K7).
/// `outbox.send` and `payment.reconcile` (#702) are the kernel's delivery
/// and reconcile jobs as commands: calling the provider is what they are for,
/// and each call follows a committed outbox row or intent.
const PROVIDER_CALL_ALLOWED: &[(&str, &str)] = &[
    ("wallet.topup_request", "payments.request committed=1"),
    ("outbox.send", "messenger.send"),
    ("payment.reconcile", "payments.inquire"),
    ("payment.reconcile", "payments.verify"),
];

/// Passes that, by design, count a failed write as "left for the next pass"
/// and succeed: K1 still requires the database exactly as before.
/// `payment.reconcile` (#702): a credit that cannot be written leaves the
/// intent open (`retry`), as the reconcile loop always did.
const LEFT_FOR_NEXT_PASS: &[&str] = &["payment.reconcile"];

/// Commands that keep files of the site (`db.files()`), each with its reason.
/// Bytes lie outside the transaction, so a file is kept in one of its own and
/// taken back when the command fails, which leaves its row as a mark until the
/// sweep. After a failure such a command may leave those marks, `deleted`, and
/// the files' own events; no other file, and of other tables only the wallet's
/// record of what went up, which is counted (F, 31 December).
const KEEPS_FILES: &[(&str, &str)] = &[(
    "studio_composition.export",
    "draws every page of a carousel and keeps each as a file",
)];

/// The events of metering an upload. When one can't be written the files
/// service lets the file stand and says so in the log of the server: it was so
/// before any command could keep a file. The command then does not fail.
const METERING: &[&str] = &["job_once.cancelled", "wallet.capture"];

/// Infrastructure runs as commands: they change only infrastructure tables
/// and write no event (K2), so K1's fault injection has nothing to bite on.
/// `outbox.send`: one outbox delivery pass (#702), as the `outbox.send` job
/// runs it; K2 for delivery itself is `k2_outbox_delivery_never_changes_business_state`.
/// `outbox.delivery`: asks what became of the sent ones, and writes only that.
/// `inbound.process`: marks an accepted provider event done or failed (F2c).
/// `fleet.report.keep`: keeps what a host's agent answered, in unlogged tables.
const INFRA_RUNS: &[&str] = &[
    "outbox.send",
    "outbox.delivery",
    "inbound.process",
    "fleet.report.keep",
];

/// Jobs of the control room. Without its parts they have nothing to do, so
/// there is no write and no cause here to check; only jobs may run them. In a
/// control room they are held to it in `fleet.rs`, `fleet_demos.rs` and
/// `fleet_jobs.rs` (`follower_writes_are_audited_with_their_cause`).
const NEEDS_A_ROOM: &[&str] = &["fleet.demo.check", "fleet.follow", "fleet.poll"];

// ---------------------------------------------------------------- fakes

/// Every provider call, in order.
#[derive(Default)]
struct Calls(Mutex<Vec<String>>);

impl Calls {
    fn push(&self, c: String) {
        self.0.lock().unwrap().push(c);
    }
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

struct RecSms(Arc<Calls>, FakeSms);

#[async_trait]
impl SmsProvider for RecSms {
    fn id(&self) -> &'static str {
        "recording-sms"
    }
    async fn send(&self, to: &str, text: &str) -> Result<String, CapabilityError> {
        self.0.push("sms.send".into());
        self.1.send(to, text).await
    }
}

struct RecMessenger {
    calls: Arc<Calls>,
    inner: FakeMessenger,
    /// When set, `send` fails terminally (an invalid recipient).
    reject: AtomicBool,
}

#[async_trait]
impl MessengerProvider for RecMessenger {
    fn id(&self) -> &str {
        "recording-messenger"
    }
    async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError> {
        self.calls.push("messenger.send".into());
        if self.reject.load(Ordering::SeqCst) {
            return Err(CapabilityError::InvalidRecipient);
        }
        self.inner.send(chat_id, text).await
    }
    async fn updates(&self, offset: i64) -> Result<Vec<Update>, CapabilityError> {
        self.calls.push("messenger.updates".into());
        self.inner.updates(offset).await
    }
}

struct RecAi(Arc<Calls>, FakeAi);

#[async_trait]
impl AiProvider for RecAi {
    fn id(&self) -> &str {
        "recording-ai"
    }
    async fn complete(&self, req: &AiRequest) -> Result<AiResponse, CapabilityError> {
        self.0.push("ai.complete".into());
        self.1.complete(req).await
    }
}

struct RecPayments {
    calls: Arc<Calls>,
    inner: FakePayments,
    /// Read from a separate connection: sees only committed rows.
    pool: OnceLock<SqlitePool>,
}

#[async_trait]
impl PaymentProvider for RecPayments {
    fn id(&self) -> &'static str {
        "recording-payments"
    }
    async fn request(
        &self,
        amount_rial: i64,
        callback_url: &url::Url,
        reference: &str,
    ) -> Result<PaymentStart, PaymentError> {
        let committed: i64 = match self.pool.get() {
            Some(pool) => sqlx::query_scalar("SELECT COUNT(*) FROM payment_intent WHERE ref = ?")
                .bind(reference)
                .fetch_one(pool)
                .await
                .unwrap(),
            None => -1,
        };
        self.calls
            .push(format!("payments.request committed={committed}"));
        self.inner
            .request(amount_rial, callback_url, reference)
            .await
    }
    async fn verify(&self, track_id: &str) -> Result<Verified, PaymentError> {
        self.calls.push("payments.verify".into());
        self.inner.verify(track_id).await
    }
    async fn inquire(&self, track_id: &str) -> Result<Inquiry, PaymentError> {
        self.calls.push("payments.inquire".into());
        self.inner.inquire(track_id).await
    }
}

// ---------------------------------------------------------------- probe Karb

/// A module that uses every module-side write path (setup DDL with a side
/// table and a trigger, `on_updated`/`on_deleted` hooks, and a `Db`
/// command), so K1 covers module code, not only the kernel's commands.
mod probe {
    use karb_core::sdk::{
        Audit, Autonomy, Command, CommandError, Ctx, Db, Entity, Module, ModuleBuilder,
        SqliteConnection, Value, anyhow, async_trait, json,
    };
    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, JsonSchema)]
    pub struct Note {
        pub title: String,
    }

    impl Entity for Note {
        const TYPE: &'static str = "probe_note";
        const LABEL: &'static str = "یادداشت";
        const LABEL_PLURAL: &'static str = "یادداشت‌ها";
        const TITLE_FIELD: &'static str = "title";

        async fn on_updated(
            tx: &mut SqliteConnection,
            _ctx: &Ctx,
            id: &str,
            _data: &Value,
        ) -> anyhow::Result<()> {
            sqlx::query("INSERT INTO k1probe_touch (note) VALUES (?)")
                .bind(id)
                .execute(&mut *tx)
                .await?;
            Ok(())
        }

        async fn on_deleted(tx: &mut SqliteConnection, _ctx: &Ctx, id: &str) -> anyhow::Result<()> {
            sqlx::query("INSERT INTO k1probe_touch (note) VALUES (?)")
                .bind(id)
                .execute(&mut *tx)
                .await?;
            Ok(())
        }
    }

    pub const SETUP: &str = "
        CREATE TABLE IF NOT EXISTS k1probe_touch (note TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS k1probe_pin (note TEXT PRIMARY KEY);
        CREATE TRIGGER IF NOT EXISTS k1probe_note_ai AFTER INSERT ON k1probe_probe_note BEGIN
          INSERT INTO k1probe_touch (note) VALUES (new.id);
        END;";

    #[derive(Deserialize, JsonSchema)]
    pub struct PinIn {
        pub note: String,
    }

    /// Pins a note (side table) and logs a follow-up note, atomically.
    pub struct Pin {
        pub db: Db,
    }

    #[async_trait]
    impl Command for Pin {
        const NAME: &'static str = "probe.pin";
        const DESCRIPTION: &'static str = "Pin a note and log a follow-up.";
        const PERMISSION: &'static str = "probe_note:write";
        const AUTONOMY: Autonomy = Autonomy::Ask;
        type Input = PinIn;
        type Output = Value;

        async fn execute(&self, ctx: &Ctx, input: PinIn) -> Result<Value, CommandError> {
            let mut tx = self.db.write(Self::NAME).await?;
            sqlx::query("INSERT INTO k1probe_pin (note) VALUES (?)")
                .bind(&input.note)
                .execute(tx.conn())
                .await
                .map_err(anyhow::Error::from)?;
            tx.audit(
                ctx,
                Audit {
                    entity_type: "probe_note",
                    entity_id: &input.note,
                    event: "probe_note.pinned",
                    changed: &["pinned"],
                },
            )
            .await?;
            let (id, _) = tx
                .create(ctx, "probe_note", json!({"title": "پیگیری"}))
                .await?;
            tx.commit().await?;
            Ok(json!({ "id": id }))
        }
    }

    pub struct Probe;

    impl Module for Probe {
        fn manifest(&self) -> &'static str {
            "id = \"k1probe\"\nversion = \"0.1.0\"\nlabel = \"probe\"\nkernel = \">=0.1\"\n"
        }
        fn register(&self, m: &mut ModuleBuilder) {
            m.entity::<Note>();
            m.setup(SETUP);
            m.command_with(|db| Pin { db });
        }
    }
}

// ---------------------------------------------------------------- world

struct World {
    state: AppState,
    caps: Capabilities,
    calls: Arc<Calls>,
    messenger: Arc<RecMessenger>,
    payments: Arc<RecPayments>,
    owner: Ctx,
    _dir: tempfile::TempDir,
}

fn owner() -> Actor {
    // Hand-built (no Argon2 per world); commands check permissions only.
    Actor {
        sub: "owner-1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    }
}

/// A small engine folder with one workflow, `k1`, so `engine.workflow.set`
/// and `engine.run.start` have something to switch on and to start. Only
/// the commands read it: these tests never start the engine's tick.
fn engine_folder(data_dir: &std::path::Path) {
    let dir = data_dir.join("engine");
    for (name, text) in [
        ("budgets.toml", ""),
        ("routing.toml", "[classes.chat]\nhub = [\"p1\"]\n"),
        ("nodes.toml", "this_node = \"hub\"\n[roles]\n"),
        ("policy.toml", "[tiers]\n\"job.list\" = \"R0\"\n"),
        (
            "agents/clerk.toml",
            "role = \"clerk\"\nmodel_class = \"chat\"\ntools = [\"job.list\"]\nmax_turns = 1\n\
             per_run_usd = 0.1\nnode = \"hub\"\nreads_untrusted = false\nreads_sensitive = false\n",
        ),
        (
            "workflows/k1.toml",
            "name = \"k1\"\nrole = \"clerk\"\npack = \"k1\"\n\
             [[steps]]\nkind = \"command\"\ncommand = \"job.list\"\n",
        ),
    ] {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

/// The database a fresh boot leaves, made once per process. Booting on a copy
/// of it skips creating every module's tables again, which was most of the
/// time of the checks below.
async fn template_db() -> &'static std::path::Path {
    static TEMPLATE: tokio::sync::OnceCell<tempfile::TempDir> = tokio::sync::OnceCell::const_new();
    let dir = TEMPLATE
        .get_or_init(|| async {
            let dir = tempfile::tempdir().unwrap();
            let site = tempfile::tempdir().unwrap();
            engine_folder(site.path());
            let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
            modules.extend(karb_modules::all());
            modules.push(Box::new(probe::Probe));
            let state = build_state(
                Config::minimal(site.path()),
                modules,
                Capabilities::default(),
            )
            .await
            .unwrap();
            sqlx::query("VACUUM INTO ?")
                .bind(dir.path().join("karb.db").to_str().unwrap())
                .execute(&state.pool)
                .await
                .unwrap();
            state.pool.close().await;
            dir
        })
        .await;
    dir.path()
}

/// A fresh site with every module, recording providers, the owner's Bale
/// chat linked (so lead writes enqueue a message) and the fault switches
/// installed but off.
async fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    engine_folder(dir.path());
    std::fs::copy(
        template_db().await.join("karb.db"),
        dir.path().join("karb.db"),
    )
    .unwrap();
    let calls = Arc::new(Calls::default());
    let messenger = Arc::new(RecMessenger {
        calls: calls.clone(),
        inner: FakeMessenger::default(),
        reject: AtomicBool::new(false),
    });
    let payments = Arc::new(RecPayments {
        calls: calls.clone(),
        inner: FakePayments::default(),
        pool: OnceLock::new(),
    });
    let caps = Capabilities::default()
        .with_sms(Arc::new(RecSms(calls.clone(), FakeSms::default())))
        .with_messenger(messenger.clone())
        .with_ai(Arc::new(RecAi(calls.clone(), FakeAi::default())))
        .with_payments(payments.clone());
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    modules.push(Box::new(probe::Probe));
    let state = build_state(Config::minimal(dir.path()), modules, caps.clone())
        .await
        .unwrap();
    payments.pool.set(state.pool.clone()).unwrap();
    let owner = Ctx::system(owner());
    state
        .commands
        .run(
            &owner,
            "settings.update",
            json!({"group": "notify", "version": 0, "value": {"bale_chat_id": "777"}}),
        )
        .await
        .unwrap();
    install_faults(&state.pool).await;
    calls.take();
    World {
        state,
        caps,
        calls,
        messenger,
        payments,
        owner,
        _dir: dir,
    }
}

/// `k1_fault` arms a failure at the n-th row inserted into `event_log` or
/// `outbox` (counted from arming): an AFTER trigger raises, so the write it
/// follows has already happened when the command sees the error.
async fn install_faults(pool: &SqlitePool) {
    sqlx::query(
        "CREATE TABLE k1_fault (target TEXT PRIMARY KEY, fail_at INTEGER NOT NULL,
                                seen INTEGER NOT NULL, only TEXT)",
    )
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO k1_fault (target, fail_at, seen) VALUES ('event_log', 0, 0), ('outbox', 0, 0)",
    )
    .execute(pool)
    .await
    .unwrap();
    let one = "AND NEW.event = COALESCE((SELECT only FROM k1_fault WHERE target = 'event_log'),
                                        NEW.event)";
    for (t, one) in [("event_log", one), ("outbox", "")] {
        sqlx::query(AssertSqlSafe(format!(
            "CREATE TRIGGER k1_fault_{t} AFTER INSERT ON {t}
             WHEN (SELECT fail_at FROM k1_fault WHERE target = '{t}') > 0 {one}
             BEGIN
               UPDATE k1_fault SET seen = seen + 1 WHERE target = '{t}';
               SELECT RAISE(ABORT, 'k1: injected failure')
                 WHERE (SELECT seen >= fail_at FROM k1_fault WHERE target = '{t}');
             END"
        )))
        .execute(pool)
        .await
        .unwrap();
    }
}

async fn arm(pool: &SqlitePool, target: &str, at: usize) {
    sqlx::query("UPDATE k1_fault SET fail_at = ?, seen = 0 WHERE target = ?")
        .bind(at as i64)
        .bind(target)
        .execute(pool)
        .await
        .unwrap();
}

type Snapshot = BTreeMap<String, Vec<String>>;

/// Every row of every table (sorted), as SQL literals.
async fn snapshot(pool: &SqlitePool) -> Snapshot {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table'
         AND name NOT LIKE 'sqlite_%' AND name <> 'k1_fault' ORDER BY name",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    let mut out = Snapshot::new();
    for t in tables {
        let cols: Vec<String> =
            sqlx::query_scalar("SELECT name FROM pragma_table_info(?) ORDER BY cid")
                .bind(&t)
                .fetch_all(pool)
                .await
                .unwrap();
        let expr = cols
            .iter()
            .map(|c| format!("quote(\"{c}\")"))
            .collect::<Vec<_>>()
            .join(" || '|' || ");
        let mut rows: Vec<String> =
            sqlx::query_scalar(AssertSqlSafe(format!("SELECT {expr} FROM \"{t}\"")))
                .fetch_all(pool)
                .await
                .unwrap();
        rows.sort();
        out.insert(t, rows);
    }
    out
}

fn changed_tables(a: &Snapshot, b: &Snapshot) -> BTreeSet<String> {
    a.keys()
        .chain(b.keys())
        .filter(|t| a.get(*t) != b.get(*t))
        .cloned()
        .collect()
}

fn rows_added(a: &Snapshot, b: &Snapshot, table: &str) -> usize {
    let n = |s: &Snapshot| s.get(table).map_or(0, Vec::len);
    n(b).saturating_sub(n(a))
}

fn is_business(table: &str) -> bool {
    !INFRASTRUCTURE.contains(&table) && !AUDIT_TRAIL.contains(&table)
}

// ---------------------------------------------------------------- fixtures

/// Valid entity data for `type_`; `n` varies the unique fields.
fn sample(type_: &str, n: u32) -> Value {
    match type_ {
        "page" => json!({"slug": format!("k1-page-{n}"), "title": format!("صفحه {n}"),
            "published": true, "doc": {"sections": [{"blocks": [
                {"id": "hero", "type": "hero", "props": {"title": format!("تیتر {n}")}}]}]}}),
        "post" => json!({"slug": format!("k1-post-{n}"), "title": format!("نوشته {n}"),
            "body": "متن", "published": false, "published_at": null}),
        "faq_item" => json!({"question": format!("پرسش {n}"), "answer": "پاسخ",
            "position": n, "published": true}),
        // `k1-tool` is made by `tool_parents` (x-ref target).
        "tool" => json!({"title": format!("نردبان {n}")}),
        "loan" => json!({"tool": "k1-tool", "who": format!("همسایه {n}"),
            "from": "2026-12-10", "until": "2026-12-12"}),
        "tool_request" => json!({"name": format!("مریم {n}"), "phone": "09121234567",
            "what": "نردبان"}),
        "lead" => json!({"name": format!("مریم {n}"), "phone": "09121234567",
            "message": "سلام", "page": "home"}),
        // `k1-biz` and `k1-opp` are made by `crm_parents` (x-ref targets).
        "crm_business" => {
            json!({"name": format!("کلینیک {n}"), "source_ref": format!("osm:node/{n}")})
        }
        "crm_contact" => json!({"business": "k1-biz", "name": format!("دکتر {n}"),
            "phone": "09121234567"}),
        "crm_opportunity" => json!({"business": "k1-biz", "title": format!("فرصت {n}")}),
        "crm_activity" => json!({"opportunity": "k1-opp", "occurred_at": "2026-12-10T08:00:00Z",
            "summary": format!("تماس {n}")}),
        "crm_growth_asset" => json!({"kind": "message", "title": format!("پیام {n}"),
            "tag": format!("k1-asset-{n}")}),
        "crm_outreach_draft" => json!({"opportunity": "k1-opp", "asset_tag": "k1-asset-1",
            "body": format!("پیام {n}")}),
        "crm_outreach_settings" => json!({"daily_cap": 10 + n}),
        "crm_site_audit" => json!({"business": "k1-biz", "score": 10 + n,
            "checked_at": format!("2026-12-1{n}T08:00:00Z")}),
        // Unlisted, so it needs no provision zone.
        "charges_building" => json!({"title": format!("ساختمان {n}")}),
        "charges_unit" => json!({"label": format!("k1-{n}"), "building": "k1-bld"}),
        "charges_tenant" => json!({"name": format!("مستأجر {n}")}),
        // On the second unit: the first already has the parents' lease.
        "charges_lease" => json!({"unit": "k1-free", "tenant": "k1-tenant",
            "from": "2026-02-01", "rent_rial": 1000 + n}),
        // `k1-thread` is made by `channels_parents` (x-ref target).
        "channels_thread" => json!({"channel": "sms", "address": format!("+98912000000{n}"),
            "state": "open"}),
        "channels_message" => json!({"thread_id": "k1-thread", "direction": "out",
            "body": format!("پیام {n}"), "kind": "text", "origin": "human"}),
        "fleet_demo" => {
            let letter = char::from(b'a' + (n % 26) as u8);
            json!({"trade": format!("k-sample-{letter}"), "title": "نمونه",
                "address": "https://sample.demo.karbaft.ir"})
        }
        "fleet_customer_site" => json!({"site_id": format!("site-{n}"), "host_id": "host-1",
            "business_id": "k1-biz", "brand": "karbaft", "domain": format!("site{n}.example.ir")}),
        "fleet_site_request" => json!({"site": format!("k1-site-{n}"), "pack": "professional",
            "business_name": "کلینیک", "city": "شیراز", "phone": "09121234567",
            "consent": true, "host_id": "host-1"}),
        "probe_note" => json!({"title": format!("یادداشت {n}")}),
        "kb_source" => json!({"title": format!("منبع {n}"), "content": "متن نمونه"}),
        // `k1-loc`, `k1-svc`, `k1-prov`, `k1-pool` are made by
        // `crm_parents` (x-ref targets).
        "location" => json!({"name": format!("شعبه {n}")}),
        "service" => json!({"name": format!("ویزیت {n}"), "duration_min": 30,
            "location": "k1-loc"}),
        "provider" => json!({"name": format!("دکتر {n}"), "location": "k1-loc"}),
        "provider_service" => json!({"provider": "k1-prov", "service": "k1-svc"}),
        "resource_pool" => json!({"name": format!("صندلی {n}"), "location": "k1-loc"}),
        "resource_unit" => json!({"pool": "k1-pool", "label": format!("صندلی {n}")}),
        "service_requirement" => json!({"service": "k1-svc", "pool": "k1-pool", "quantity": 1}),
        "availability_rule" => json!({"provider": "k1-prov", "weekday": "sat",
            "start": "09:00", "end": "13:00"}),
        "availability_override" => json!({"location": "k1-loc", "from": "2026-12-20",
            "until": "2026-12-21", "kind": "closed", "note": format!("تعطیلی {n}")}),
        "booking" => json!({"service": "k1-svc", "provider": "k1-prov", "location": "k1-loc",
            "location_mode": "in_person", "start_at": "2026-12-20T06:00:00Z",
            "end_at": "2026-12-20T06:30:00Z", "local_date": "2026-12-20", "status": "booked",
            "tracking_code": format!("K{n}"), "name": format!("مریم {n}"),
            "mobile": "09121234567", "source": "web"}),
        "booking_settings" => json!({"key": "site", "hold_min": 10 + n}),
        // `k1-shop-cat` and `k1-shop-product` are made by `shop_parents` (x-ref targets).
        "shop_category" => json!({"name": format!("دسته {n}"), "slug": format!("k1-cat-{n}"),
            "position": n, "attributes": [], "published": true}),
        "shop_product" => json!({"name": format!("کالا {n}"), "slug": format!("k1-product-{n}"),
            "code": format!("K1-{n}"), "category": "k1-shop-cat", "price_rial": 1_000_000,
            "in_stock": true, "photos": [], "attributes": [], "published": true}),
        "shop_request" => json!({"name": format!("مریم {n}"), "phone": "09121234567",
            "message": "سلام", "page": "home", "product": "k1-shop-product"}),
        "work_task" => json!({"title": format!("کار {n}"), "due": "2026-12-23"}),
        // `k1-shop-delivery`, the settings and the claimed order are made by
        // `order_parents`.
        "shop_order" => json!({"items": "k1-shop-product:1", "delivery": "k1-shop-delivery",
            "payment_method": "card", "name": format!("مریم {n}"), "mobile": "09121234567",
            "province": "تهران", "city": "تهران", "address": "خیابان یک", "agree": "1",
            "token": format!("{n:048x}"), "key": format!("{n:048x}")}),
        "shop_delivery_method" => {
            json!({"name": format!("پیک {n}"), "price_rial": n, "position": n, "active": true})
        }
        "shop_settings" => json!({"key": "site", "on_delivery": n == 1, "card": false}),
        "shop_payment_claim" => {
            json!({"page": format!("orders/{PARENT_TOKEN:048x}"), "digits": format!("{n}234")})
        }
        "redirects_rule" => json!({"from": format!("/k1-old-{n}"), "to": format!("/k1-new-{n}"),
            "kind": "moved"}),
        "alias" => {
            json!({"path": format!("/k1-old/{n}.html"), "kind": "page", "target": format!("k1-new-{n}")})
        }
        "crm_offer_reply" => json!({"page": format!("k1-{n}")}),
        "seo_meta" => json!({"address": format!("/k1-seo-{n}"), "title": format!("عنوان {n}")}),
        "seo_tag" => json!({"name": format!("k1-tag-{n}"), "content": "x"}),
        "seo_site" => json!({"name": format!("سازمان {n}"), "defaults": false}),
        // The document defaults to an empty carousel.
        "studio_composition" => json!({"title": format!("کاروسل {n}")}),
        // A piece version is never edited and a (type, version) is written
        // once: the same data for every `n`, so `update` saves it unchanged.
        "channel_profile" => {
            json!({"channel": "bale", "handle": format!("@k1_{n}"), "voice": "", "enabled": true})
        }
        "composition" => json!({"type": "lib_k1_row", "version": 1, "label": "ردیف",
            "region": "page", "schema": {"type": "object", "additionalProperties": false,
                "properties": {"title": {"type": "string", "maxLength": 80}}},
            "variants": [{"id": "card", "label": "کارت", "body": {"id": "title",
                "type": "heading", "props": {"text": "{{props.title}}", "level": 2}}}],
            "fixtures": [{"title": "نمونه"}]}),
        other => panic!(
            "no sample data for entity type {other:?}: add one to sample() in \
             crates/server/tests/kernel_invariants.rs"
        ),
    }
}

/// The rows the CRM samples point at, written directly (setup only).
async fn crm_parents(w: &World) {
    for (table, id, data) in [
        ("crm_crm_business", "k1-biz", r#"{"name":"k1"}"#),
        (
            "crm_crm_opportunity",
            "k1-opp",
            r#"{"business":"k1-biz","title":"k1"}"#,
        ),
    ] {
        sqlx::query(AssertSqlSafe(format!(
            "INSERT OR IGNORE INTO {table} (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', '2026-12-10T00:00:00Z', '2026-12-10T00:00:00Z')"
        )))
        .bind(id)
        .bind(data)
        .execute(&w.state.pool)
        .await
        .unwrap();
    }
    // The appointments module is optional in a build: skip when it is absent.
    for (table, id, data) in [
        ("appointments_location", "k1-loc", r#"{"name":"k1"}"#),
        (
            "appointments_service",
            "k1-svc",
            r#"{"name":"k1","duration_min":30,"location":"k1-loc"}"#,
        ),
        (
            "appointments_provider",
            "k1-prov",
            r#"{"name":"k1","location":"k1-loc"}"#,
        ),
        (
            "appointments_resource_pool",
            "k1-pool",
            r#"{"name":"k1","location":"k1-loc"}"#,
        ),
    ] {
        let exists: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?")
                .bind(table)
                .fetch_one(&w.state.pool)
                .await
                .unwrap();
        if exists == 0 {
            continue;
        }
        sqlx::query(AssertSqlSafe(format!(
            "INSERT OR IGNORE INTO {table} (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', '2026-12-10T00:00:00Z', '2026-12-10T00:00:00Z')"
        )))
        .bind(id)
        .bind(data)
        .execute(&w.state.pool)
        .await
        .unwrap();
    }
}

/// The rows the shop samples point at, written directly (setup only): a
/// published category and a published product in it. Nothing to write in a
/// build without the shop module: its tables do not exist.
async fn shop_parents(w: &World) {
    if !cfg!(feature = "shop") {
        return;
    }
    for (table, id, data) in [
        (
            "shop_shop_category",
            "k1-shop-cat",
            r#"{"name":"k1","slug":"k1-shop-cat","position":0,"attributes":[],"published":true}"#,
        ),
        (
            "shop_shop_product",
            "k1-shop-product",
            r#"{"name":"k1","slug":"k1-shop-product","code":"K1-PARENT","category":"k1-shop-cat","price_rial":1,"in_stock":true,"photos":[],"description":"","attributes":[],"published":true}"#,
        ),
    ] {
        sqlx::query(AssertSqlSafe(format!(
            "INSERT OR IGNORE INTO {table} (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', '2026-12-10T00:00:00Z', '2026-12-10T00:00:00Z')"
        )))
        .bind(id)
        .bind(data)
        .execute(&w.state.pool)
        .await
        .unwrap();
    }
}

/// The tool the loan samples point at, written directly (setup only). Nothing in a build
/// without the module.
async fn tool_parents(w: &World) {
    if !cfg!(feature = "toolshed") {
        return;
    }
    sqlx::query(
        "INSERT OR IGNORE INTO toolshed_tool (id, data, version, search_key, created_at, updated_at)
         VALUES ('k1-tool', '{\"title\":\"k1\",\"note\":\"\"}', 1, '', '2026-12-10T00:00:00Z', '2026-12-10T00:00:00Z')",
    )
    .execute(&w.state.pool)
    .await
    .unwrap();
}

/// The rows the rent samples point at, written directly (setup only): a
/// building, two units, a tenant and a lease. Nothing in a build without the
/// module.
async fn charges_parents(w: &World) {
    if !cfg!(feature = "charges") {
        return;
    }
    for (table, id, data) in [
        ("charges_charges_building", "k1-bld", r#"{"title":"k1"}"#),
        (
            "charges_charges_unit",
            "k1-unit",
            r#"{"label":"1","building":"k1-bld","active":true}"#,
        ),
        (
            "charges_charges_unit",
            "k1-free",
            r#"{"label":"2","building":"k1-bld","active":true}"#,
        ),
        (
            "charges_charges_tenant",
            "k1-tenant",
            r#"{"name":"k1","phone":"09120000000"}"#,
        ),
        (
            "charges_charges_lease",
            "k1-lease",
            r#"{"title":"1","unit":"k1-unit","tenant":"k1-tenant","from":"2026-01-01","rent_rial":1000}"#,
        ),
    ] {
        sqlx::query(AssertSqlSafe(format!(
            "INSERT OR IGNORE INTO {table} (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', '2026-12-10T00:00:00Z', '2026-12-10T00:00:00Z')"
        )))
        .bind(id)
        .bind(data)
        .execute(&w.state.pool)
        .await
        .unwrap();
    }
}

/// One amount the sample lease owes (setup); the first money line of a site.
async fn charges_owed(w: &World) {
    charges_parents(w).await;
    run_owner(
        w,
        "charges.charge.add",
        json!({"lease": "k1-lease", "month": "1405-09", "amount_rial": 1000, "title": "k1",
               "request_id": "k1-charge-owed"}),
    )
    .await;
}

/// The rows the conversation samples point at, written directly (setup only):
/// a CRM contact with a mobile and an SMS thread with it, one message unread.
/// Nothing in a build without the module.
async fn channels_parents(w: &World) {
    if !cfg!(feature = "channels") {
        return;
    }
    crm_parents(w).await;
    insert_row(
        w,
        "crm_crm_contact",
        "k1-phone",
        r#"{"business":"k1-biz","name":"k1","phone":"09121234567"}"#,
        "2026-12-10T00:00:00Z",
    )
    .await;
    insert_row(
        w,
        "channels_channels_thread",
        "k1-thread",
        r#"{"channel":"sms","account":"","address":"+989121234567","contact_id":"k1-phone","state":"open","unread":1}"#,
        "2026-12-10T00:00:00Z",
    )
    .await;
}

/// `channels_parents` on a site that may send an SMS now: outside quiet
/// hours, with the opt-out line every SMS carries (setup).
async fn channels_sendable(w: &World) {
    outreach_parents(w).await;
    run_owner(
        w,
        "crm.outreach.settings_set",
        json!({"optout_line": "لغو۱۱"}),
    )
    .await;
    channels_parents(w).await;
}

/// `k1-biz` as a client with a Bale contact, outside quiet hours.
async fn client(w: &World) {
    outreach_parents(w).await;
    sqlx::query(
        "UPDATE crm_crm_opportunity SET data = json_set(data, '$.stage', 'active')
         WHERE id = 'k1-opp'",
    )
    .execute(&w.state.pool)
    .await
    .unwrap();
}

/// The token of the order `order_parents` writes.
const PARENT_TOKEN: u32 = 900;

/// What an order needs (a delivery method and the ways to pay), and an order
/// for a payment claim, written directly (setup only).
async fn order_parents(w: &World, type_: &str) {
    if !cfg!(feature = "shop") {
        return;
    }
    let mut rows = vec![];
    if type_ == "shop_order" {
        rows.push((
            "shop_shop_delivery_method",
            "k1-shop-delivery",
            r#"{"name":"k1","price_rial":1,"position":0,"active":true}"#.to_owned(),
        ));
        rows.push((
            "shop_shop_settings",
            "k1-shop-settings",
            r#"{"key":"site","on_delivery":true,"card":true,"card_number":"6037 9975 9999 9993","card_holder":"","after_note":""}"#.to_owned(),
        ));
    }
    if type_ == "shop_payment_claim" {
        rows.push((
            "shop_shop_order",
            "k1-shop-order",
            order_row(999, "new", PARENT_TOKEN),
        ));
    }
    for (table, id, data) in rows {
        insert_row(w, table, id, &data, "2026-12-10T00:00:00Z").await;
    }
}

/// A stored order paid by card, in `state`.
fn order_row(number: u32, state: &str, token: u32) -> String {
    json!({"title": "k1", "number": number, "state": state, "payment_state": "unpaid",
        "payment_method": "card", "lines": [], "items_rial": 1, "delivery_name": "k1",
        "delivery_rial": 0, "total_rial": 1, "name": "k1", "mobile": "09121234567",
        "province": "k1", "city": "k1", "address": "k1", "postal_code": "", "note": "",
        "cancel_reason": "", "items": "", "delivery": "", "agree": "", "agreed_to": "k1",
        "agreed_at": null, "token": "", "token_hash": token_hash(token), "key": "",
        "key_hash": "", "placed_at": null,
        "blanked_at": null})
    .to_string()
}

/// What an order row keeps of its token.
fn token_hash(token: u32) -> String {
    Sha256::digest(format!("{token:048x}").as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

async fn insert_row(w: &World, table: &str, id: &str, data: &str, at: &str) {
    sqlx::query(AssertSqlSafe(format!(
        "INSERT OR IGNORE INTO {table} (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, '', ?, ?)"
    )))
    .bind(id)
    .bind(data)
    .bind(at)
    .bind(at)
    .execute(&w.state.pool)
    .await
    .unwrap();
}

/// The outreach rows the S4 samples point at, on top of `crm_parents`: a
/// contact with a Bale id and an approved message asset (setup only).
async fn outreach_parents(w: &World) {
    crm_parents(w).await;
    for (table, id, data) in [
        (
            "crm_crm_contact",
            "k1-contact",
            r#"{"business":"k1-biz","name":"k1","bale_id":"777"}"#,
        ),
        (
            "crm_crm_growth_asset",
            "k1-msg",
            r#"{"kind":"message","title":"k1","tag":"k1-msg","status":"approved","body":"سلام {business}"}"#,
        ),
    ] {
        sqlx::query(AssertSqlSafe(format!(
            "INSERT OR IGNORE INTO {table} (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', '2026-12-10T00:00:00Z', '2026-12-10T00:00:00Z')"
        )))
        .bind(id)
        .bind(data)
        .execute(&w.state.pool)
        .await
        .unwrap();
    }
    // The sender limits read the wall clock here: a zone in which it is now
    // around noon keeps the fixtures out of quiet hours at any time of day.
    let utc_hour = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        / 3600
        % 24) as i64;
    let offset = (12 - utc_hour + 11).rem_euclid(24) - 11; // -11..=12
    // `Etc/GMT-3` is UTC+3: the sign is inverted.
    let zone = if offset == 0 {
        "Etc/UTC".to_owned()
    } else {
        format!("Etc/GMT{:+}", -offset)
    };
    run_owner(
        w,
        "crm.outreach.settings_set",
        json!({"timezone": zone, "link_base": "https://karbaft.ir"}),
    )
    .await;
}

/// Runs `cmd` as the owner (setup); panics on failure.
/// Commands only the job runner itself may run: the owner is refused.
const JOB_ONLY: &[&str] = &[
    "content.publication.record",
    "content.publication.claim",
    "content.publication.finish",
    "mcp.key.revoke_for_user",
    "mcp.api.sweep",
];

/// The caller `cmd` is run as: the owner, or the job runner; at noon in Tehran
/// for the one command that refuses the night. The operator's grant of a paid
/// module and its daily check run as the system, never as the owner.
fn caller(w: &World, cmd: &str) -> Ctx {
    match cmd {
        "entitlement.grant" => return Ctx::system(Actor::job(&["entitlement:grant"])),
        "entitlement.expire" => return Ctx::system(Actor::job(&["entitlement:system"])),
        _ => {}
    }
    if JOB_ONLY.contains(&cmd) {
        return Ctx {
            actor: Actor::job(&["content:record", "content:deliver", "mcp:system"]),
            ..w.owner.clone()
        };
    }
    // Declared for the site's jobs (`Caller::JOBS`); `job_only.rs` checks
    // that a person is refused.
    let job = match cmd {
        "payment.reconcile" => Some("payment:system"),
        "subscription.scan" => Some("subscription:system"),
        "wallet.hold.expire" | "wallet.hold.sweep" => Some("wallet:system"),
        "fleet.demo.check" => Some("fleet_demo:write"),
        "fleet.report.keep" | "fleet.poll" => Some("fleet_report:write"),
        "fleet.follow" => Some("fleet_site_request:write"),
        _ => None,
    };
    if let Some(permission) = job {
        return Ctx {
            actor: Actor::job(&[permission]),
            ..w.owner.clone()
        };
    }
    if cmd == "charges.reminder.send" {
        let today = w.state.clock.now().date_naive();
        let noon = today.and_hms_opt(8, 30, 0).expect("a time").and_utc();
        return Ctx {
            clock: Arc::new(karb_core::clock::FixedClock(noon)),
            ..w.owner.clone()
        };
    }
    w.owner.clone()
}

async fn run_owner(w: &World, cmd: &str, input: Value) -> Value {
    w.state
        .commands
        .run(&caller(w, cmd), cmd, input)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// One found business with the look at its site, as `crm.prospect.file` takes it.
fn found_business(source_ref: &str) -> Value {
    json!({"business": {"name": "کلینیک تازه", "city": "شیراز", "source": "osm",
                        "website": "https://tazeh.example.ir", "source_ref": source_ref},
           // Every field, and a time of today: an old look is not a look.
           "audit": {"status": "ok", "https": true, "mobile": false, "booking": false,
                     "contact": false, "checked_at": chrono::Utc::now().to_rfc3339()},
           "campaign": "scout:dental:shiraz", "asset_tag": "k1-msg"})
}

/// A fresh outreach draft on `k1-opp` (setup); returns its id.
async fn outreach_draft(w: &World, channel: &str) -> String {
    outreach_parents(w).await;
    let out = run_owner(
        w,
        "crm.outreach.draft",
        json!({"opportunity": "k1-opp", "asset_tag": "k1-msg", "channel": channel,
               "contact": "k1-contact"}),
    )
    .await;
    out["id"]
        .as_str()
        .unwrap_or_else(|| panic!("crm.outreach.draft refused: {out}"))
        .to_owned()
}

/// The outreach settings row is written only by `crm.outreach.settings_set`,
/// threads and messages only by their module's own commands: each hook asks
/// which command a write belongs to (crm and channels `guard.rs`), so the
/// generic commands, still registered, can never write them. Each is held to
/// refuse, to change nothing and to call nobody. Beside each name, the words of
/// its refusal.
const ALWAYS_REFUSED: [(&str, &str); 11] = [
    ("crm_outreach_settings.create", "outreach guard"),
    ("crm_outreach_settings.update", "outreach guard"),
    ("crm_outreach_settings.delete", "outreach guard"),
    ("channels_thread.create", CHANNELS_REFUSAL),
    ("channels_thread.update", CHANNELS_REFUSAL),
    ("channels_thread.delete", CHANNELS_REFUSAL),
    ("channels_thread.erase", CHANNELS_REFUSAL),
    ("channels_message.create", CHANNELS_REFUSAL),
    ("channels_message.update", CHANNELS_REFUSAL),
    ("channels_message.delete", CHANNELS_REFUSAL),
    ("channels_message.erase", CHANNELS_REFUSAL),
];
const CHANNELS_REFUSAL: &str = "written only by its own commands";

fn always_refused(name: &str) -> Option<&'static str> {
    ALWAYS_REFUSED.iter().find(|r| r.0 == name).map(|r| r.1)
}

/// Runs one of [`ALWAYS_REFUSED`] with an input that is good in itself.
async fn assert_refused(name: &str) {
    let w = world().await;
    let input = prepare(&w, name).await;
    w.calls.take();
    let before = snapshot(&w.state.pool).await;
    let out = w.state.commands.run(&caller(&w, name), name, input).await;
    let refusal = format!("{:?}", out.expect_err(name));
    let words = always_refused(name).expect(name);
    assert!(refusal.contains(words), "{name}: {refusal}");
    let after = snapshot(&w.state.pool).await;
    let changed = changed_tables(&before, &after);
    assert!(
        changed.is_empty(),
        "{name} was refused and left {changed:?}"
    );
    assert!(w.calls.take().is_empty(), "{name} was refused and called");
}

/// Creates a `type_` row as the owner (setup, before the snapshot).
async fn create(w: &World, type_: &str) -> String {
    crm_parents(w).await;
    shop_parents(w).await;
    tool_parents(w).await;
    charges_parents(w).await;
    order_parents(w, type_).await;
    if type_ == "crm_outreach_settings" {
        run_owner(w, "crm.outreach.settings_set", sample(type_, 1)).await;
        return sqlx::query_scalar("SELECT id FROM crm_crm_outreach_settings")
            .fetch_one(&w.state.pool)
            .await
            .unwrap();
    }
    if type_.starts_with("channels_") {
        channels_parents(w).await;
        return channels_row(w, type_).await;
    }
    let out = w
        .state
        .commands
        .run(
            &w.owner,
            &format!("{type_}.create"),
            json!({"data": sample(type_, 1)}),
        )
        .await
        .unwrap_or_else(|e| panic!("creating a {type_}: {e:?}"));
    out["id"].as_str().unwrap().to_owned()
}

/// A thread or a message written directly (setup only): their generic create
/// is refused ([`ALWAYS_REFUSED`]).
async fn channels_row(w: &World, type_: &str) -> String {
    let id = format!("k1-row-{type_}");
    let data = sample(type_, 1).to_string();
    let table = format!("channels_{type_}");
    insert_row(w, &table, &id, &data, "2026-12-10T00:00:00Z").await;
    id
}

/// A lead that still waits for a follow-up: new, and its form had the
/// consent tick (setup); returns its id.
async fn waiting_lead(w: &World) -> String {
    let mut data = sample("lead", 1);
    data["consent"] = json!(true);
    run_owner(w, "lead.create", json!({ "data": data })).await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// A waiting lead whose follow-up was asked for, on a site that may send:
/// the outreach settings hold an opt-out line and sending hours (setup).
#[cfg(feature = "leads")]
async fn due_lead(w: &World) -> String {
    outreach_parents(w).await;
    run_owner(
        w,
        "crm.outreach.settings_set",
        json!({"optout_line": "لغو۱۱"}),
    )
    .await;
    let id = waiting_lead(w).await;
    run_owner(
        w,
        "lead.followup.due",
        json!({"entity_type": "lead", "entity_id": id, "event": "lead.created",
               "at": "2026-12-22T09:00:00Z"}),
    )
    .await;
    id
}

/// A page saved twice (versions 1 and 2), made by the owner (setup).
async fn page_v2(w: &World) -> String {
    let id = create(w, "page").await;
    let mut data = sample("page", 1);
    data["title"] = json!("صفحه دوم");
    w.state
        .commands
        .run(
            &w.owner,
            "page.update",
            json!({"id": id, "version": 1, "data": data}),
        )
        .await
        .unwrap();
    id
}

/// A `fleet_site_request` row in `state`, made by the owner (setup).
async fn site_request(w: &World, state: &str) -> String {
    let mut data = sample("fleet_site_request", 1);
    data["state"] = json!(state);
    let out = w
        .state
        .commands
        .run(
            &w.owner,
            "fleet_site_request.create",
            json!({ "data": data }),
        )
        .await
        .unwrap_or_else(|e| panic!("creating a site request: {e:?}"));
    out["id"].as_str().unwrap().to_owned()
}

/// A changeset an agent proposed: one block edit on a fresh page.
async fn proposal(w: &World) -> String {
    let page = create(w, "page").await;
    let agent = Ctx::system(Actor::agent_for(&owner()));
    w.state
        .changesets
        .propose(
            &agent,
            "تیتر تازه",
            vec![Op {
                command: "page.set_block".into(),
                input: json!({"page_id": page, "version": 1, "block_id": "hero",
                              "props": {"title": "تیتر تازه"}}),
            }],
            None,
        )
        .await
        .unwrap()
}

/// A pending proposal `k1-proposal` of `origin` for `post.create`.
async fn file_proposal(w: &World, origin: &str, key: &str) {
    let input = json!({"data": sample("post", 1)});
    sqlx::query(
        "INSERT INTO proposal (id, origin, key, command, input, content_hash, summary,
                               provenance, effect_key, proposed_by, created_at, expires_at)
         VALUES ('k1-proposal', ?, ?, 'post.create', ?, ?, 'خلاصه',
                 'untrusted', 'k1:effect', 'agent-1', ?, ?)",
    )
    .bind(origin)
    .bind(key)
    .bind(input.to_string())
    .bind(karb_core::proposal::content_hash("post.create", &input))
    .bind(karb_core::clock::to_db(w.state.clock.now()))
    .bind(karb_core::clock::to_db(
        w.state.clock.now() + chrono::Duration::hours(1),
    ))
    .execute(&w.state.pool)
    .await
    .unwrap();
}

/// A sent offer on a deal whose business has a mobile, on a site that may
/// send; returns (offer id, the page's token).
async fn sent_offer(w: &World) -> (Value, String) {
    outreach_parents(w).await;
    run_owner(
        w,
        "crm.outreach.settings_set",
        json!({"optout_line": "لغو۱۱"}),
    )
    .await;
    sqlx::query(
        "UPDATE crm_crm_business SET data = json_set(data, '$.phone', '09121112233')
         WHERE id = 'k1-biz'",
    )
    .execute(&w.state.pool)
    .await
    .unwrap();
    // Recording the send moves an early deal on to `proposal`.
    sqlx::query(
        "UPDATE crm_crm_opportunity SET data = json_set(data, '$.stage', 'qualified')
         WHERE id = 'k1-opp'",
    )
    .execute(&w.state.pool)
    .await
    .unwrap();
    let id = offer_draft(w).await;
    let ready = run_owner(w, "crm.offer.ready", json!({ "id": id })).await;
    run_owner(
        w,
        "crm.offer.sent",
        json!({"id": id, "way": "bale", "follow_up": "2099-01-01T05:30:00Z"}),
    )
    .await;
    let path = ready["path"].as_str().unwrap();
    (id, path.rsplit('/').next().unwrap().to_owned())
}

/// The offer's page was opened ten days ago (setup).
async fn opened_long_ago(w: &World, offer: &Value) {
    sqlx::query("INSERT INTO crm_offer_seen (offer, opened_at) VALUES (?, ?)")
        .bind(offer.as_i64().unwrap())
        .bind(karb_core::clock::to_db(
            w.state.clock.now() - chrono::Duration::days(10),
        ))
        .execute(&w.state.pool)
        .await
        .unwrap();
}

/// A booking for tomorrow that waits for approval, and the message approving
/// it would send.
#[cfg(feature = "appointments")]
async fn waiting_booking(w: &World) -> Value {
    outreach_parents(w).await;
    run_owner(
        w,
        "crm.outreach.settings_set",
        json!({"optout_line": "لغو۱۱"}),
    )
    .await;
    let tz = chrono_tz::Asia::Tehran;
    let tomorrow = w.state.clock.now().with_timezone(&tz).date_naive() + chrono::Duration::days(1);
    let start = tomorrow
        .and_hms_opt(12, 0, 0)
        .unwrap()
        .and_local_timezone(tz)
        .unwrap()
        .with_timezone(&chrono::Utc);
    let mut d = sample("booking", 12);
    d["local_date"] = json!(tomorrow.format("%Y-%m-%d").to_string());
    d["start_at"] = json!(start.to_rfc3339());
    d["end_at"] = json!((start + chrono::Duration::minutes(30)).to_rfc3339());
    d["status"] = json!("pending_approval");
    d["mobile"] = json!("09361234567");
    let made = run_owner(w, "booking.create", json!({ "data": d })).await;
    let id = made["id"].as_str().unwrap().to_owned();
    let data: String = sqlx::query_scalar("SELECT data FROM appointments_booking WHERE id = ?")
        .bind(&id)
        .fetch_one(&w.state.pool)
        .await
        .unwrap();
    let mut read = w
        .state
        .modules
        .read("appointments", &w.state.pool)
        .await
        .unwrap();
    let body =
        karb_module_appointments::approval_text(&mut read, &serde_json::from_str(&data).unwrap())
            .await
            .unwrap();
    json!({"booking": id, "body": body})
}

/// Does any setup `name` needs and returns an input on which it succeeds
/// and writes. Panics for a command it does not know, so a new command
/// cannot slip past these invariants.
fn offer_draft_input() -> Value {
    json!({"opportunity": "k1-opp", "what_we_do": "نمونه", "included": "نمونه",
           "price_rial": 12_345_670, "valid_days": 14})
}

async fn offer_draft(w: &World) -> Value {
    run_owner(w, "crm.offer.save", offer_draft_input()).await["id"].clone()
}

async fn prepare(w: &World, name: &str) -> Value {
    match name {
        "toolshed.out" => {
            create(w, "loan").await;
            json!({})
        }
        "loan.give_back" | "loan.remind" => json!({"id": create(w, "loan").await}),
        "loan.create" | "loan.update" => {
            tool_parents(w).await;
            let verb = name.rsplit('.').next().unwrap();
            generic_input(w, "loan", verb).await
        }
        // Colleagues: the acting owner and one more user have to exist.
        "users.list" => {
            staff_rows(w).await;
            json!({})
        }
        "users.add" => {
            staff_rows(w).await;
            json!({"username": "k1-hamkar", "phone": "09121234567", "role": "admin"})
        }
        "users.set_role" => {
            staff_rows(w).await;
            karb_core::staff::ensure_role(&w.state.pool, "k1-role", &["page:read".to_owned()])
                .await
                .unwrap();
            json!({"id": "k1-user", "role": "k1-role"})
        }
        "users.set_active" => {
            staff_rows(w).await;
            json!({"id": "k1-user", "active": false})
        }
        "users.sign_in_link" => {
            staff_rows(w).await;
            json!({"id": "k1-user"})
        }
        "colleagues.end_turns" => {
            json!({"entity_type": "user", "entity_id": "k1-user",
                   "event": "user.switched_off", "at": "2026-12-22T09:00:00.000Z"})
        }
        "settings.update" => json!({"group": "theme", "version": 0,
            "value": {"primary": "#112233", "accent": "#445566", "radius": 4, "scale": 1.0}}),
        "notify.link_code" => json!({}),
        "job.list" => json!({}),
        "charges.setup.units" => {
            charges_parents(w).await;
            json!({"building": "k1-bld", "from": 5, "to": 6})
        }
        "charges.setup.leases" => {
            charges_parents(w).await;
            json!({"building": "k1-bld", "rows": [{"unit": "2", "name": "k1",
                "rent_rial": 1000, "from": "2026-02-01"}]})
        }
        "charges.month.preview" => {
            charges_parents(w).await;
            json!({"building": "k1-bld", "month": "1405-10"})
        }
        "charges.month.post" => {
            charges_parents(w).await;
            json!({"building": "k1-bld", "month": "1405-10", "shared_total_rial": 100,
                   "request_id": "k1-request"})
        }
        "charges.month.view" => {
            charges_parents(w).await;
            json!({"building": "k1-bld", "month": "1405-10"})
        }
        "charges.unit.account" => {
            charges_parents(w).await;
            json!({"unit": "k1-unit"})
        }
        "charges.expense.list" => {
            charges_parents(w).await;
            json!({"building": "k1-bld"})
        }
        "charges.leases.ending" => json!({}),
        // Conversations: an SMS to a contact with a mobile, and a reply on
        // their thread, each queued through the CRM; the views; reading the
        // thread's one unread message.
        "channels.send" => {
            channels_sendable(w).await;
            json!({"contact_id": "k1-phone", "channel": "sms", "body": "سلام",
                   "purpose": "service"})
        }
        "channels.reply" => {
            channels_sendable(w).await;
            json!({"thread_id": "k1-thread", "body": "سلام"})
        }
        "channels.threads" => {
            channels_parents(w).await;
            json!({})
        }
        "channels.thread" | "channels.mark_read" => {
            channels_parents(w).await;
            json!({"thread_id": "k1-thread"})
        }
        "charges.charge.add" => {
            charges_parents(w).await;
            json!({"lease": "k1-lease", "month": "1405-09", "amount_rial": 1000, "title": "k1",
                   "request_id": "k1-charge"})
        }
        "charges.payment.record" => {
            charges_parents(w).await;
            json!({"lease": "k1-lease", "amount_rial": 1000, "paid_on": "2026-12-01",
                   "method": "cash", "request_id": "k1-payment"})
        }
        "charges.line.reverse" => {
            charges_owed(w).await;
            json!({"line": 1, "reason": "k1"})
        }
        "charges.expense.add" => {
            charges_parents(w).await;
            json!({"building": "k1-bld", "category": "cleaning", "title": "k1",
                   "amount_rial": 1000, "spent_on": "2026-12-01", "request_id": "k1-expense"})
        }
        "charges.expense.reverse" => {
            charges_parents(w).await;
            run_owner(
                w,
                "charges.expense.add",
                json!({"building": "k1-bld", "category": "cleaning", "title": "k1",
                       "amount_rial": 1000, "spent_on": "2026-12-01", "request_id": "k1-expense"}),
            )
            .await;
            json!({"expense": 1, "reason": "k1"})
        }
        "charges.reminder.send" => {
            charges_owed(w).await;
            json!({"lease": "k1-lease"})
        }
        "charges.tenant.erase" => {
            charges_parents(w).await;
            json!({"tenant": "k1-tenant"})
        }
        // A tenant whose lease ended long ago and who owes nothing.
        "charges.retention" => {
            charges_parents(w).await;
            sqlx::query(
                "UPDATE charges_charges_lease
                 SET data = json_set(data, '$.until', '2020-01-01', '$.from', '2019-01-01')",
            )
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({})
        }
        // A page at version 2, put back to version 1.
        "document.revert" => {
            let id = page_v2(w).await;
            json!({"kind": "page", "id": id, "version": 1, "base": 2})
        }
        "document.history" => json!({"kind": "page", "id": page_v2(w).await}),
        "document.get" => json!({"kind": "page", "id": page_v2(w).await, "version": 1}),
        "document.pin" => {
            json!({"kind": "page", "id": create(w, "page").await, "version": 1, "label": "خوب"})
        }
        // An existing pin, removed.
        "document.unpin" => {
            let input = json!({"kind": "page", "id": create(w, "page").await, "version": 1});
            w.state
                .commands
                .run(&w.owner, "document.pin", input.clone())
                .await
                .unwrap();
            input
        }
        // Two proposals past their expiry and one settled row older than 30
        // days that still holds text: the pass writes three events in one
        // transaction.
        "proposal.sweep" => {
            let past = karb_core::clock::to_db(w.state.clock.now() - chrono::Duration::hours(1));
            let old = karb_core::clock::to_db(w.state.clock.now() - chrono::Duration::days(31));
            file_proposal(w, "k1", "k1-key").await;
            sqlx::query("UPDATE proposal SET expires_at = ? WHERE id = 'k1-proposal'")
                .bind(&past)
                .execute(&w.state.pool)
                .await
                .unwrap();
            sqlx::query(
                "INSERT INTO proposal (id, origin, key, command, input, content_hash, summary,
                                       provenance, effect_key, proposed_by, created_at, expires_at)
                 SELECT 'k1-proposal-2', origin, 'k1-key-2', command, input, 'k1-hash-2', summary,
                        provenance, 'k1:effect-2', proposed_by, created_at, ?
                 FROM proposal WHERE id = 'k1-proposal'",
            )
            .bind(&past)
            .execute(&w.state.pool)
            .await
            .unwrap();
            sqlx::query(
                "INSERT INTO proposal (id, origin, key, command, input, content_hash, summary,
                                       provenance, effect_key, proposed_by, status, result,
                                       created_at, expires_at, decided_at, decided_by)
                 SELECT 'k1-proposal-old', origin, 'k1-key-old', command, input, 'k1-hash-old',
                        summary, provenance, 'k1:effect-old', proposed_by, 'rejected', 'null',
                        created_at, ?, ?, 'owner-1'
                 FROM proposal WHERE id = 'k1-proposal'",
            )
            .bind(&old)
            .bind(&old)
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({})
        }
        // One item waits and the owner's chat is linked: a notice is queued.
        "inbox.notice" => {
            file_proposal(w, "k1", "k1-key").await;
            json!({})
        }
        // Publishing by hand (#388): a channel and a published post.
        "content.post.send" => {
            create(w, "channel_profile").await;
            json!({"post_id": content_post(w).await, "post_version": 1})
        }
        "content.publication.claim" | "content.publication.finish" => {
            create(w, "channel_profile").await;
            let send = json!({"post_id": content_post(w).await, "post_version": 1});
            run_owner(w, "content.post.send", send).await;
            if name == "content.publication.claim" {
                json!({})
            } else {
                let next = run_owner(w, "content.publication.claim", json!({})).await;
                json!({"id": next["next"]["id"], "ending": "sent"})
            }
        }
        "content.publication.list" => json!({}),
        // The week plan (#388): a draft post and a day far enough ahead.
        "content.plan.add" => {
            json!({"post_id": content_draft(w).await, "channel": "site", "day": "2999-01-01"})
        }
        "content.plan.move" | "content.plan.cancel" => {
            let add =
                json!({"post_id": content_draft(w).await, "channel": "site", "day": "2999-01-01"});
            let id = run_owner(w, "content.plan.add", add).await["id"].clone();
            if name == "content.plan.move" {
                json!({"id": id, "day": "2999-01-02"})
            } else {
                json!({"id": id})
            }
        }
        "content.plan.week" => json!({}),
        // A post that was created published, told as its subscription tells it.
        "content.publication.record" => {
            let id = content_post(w).await;
            let at: String = sqlx::query_scalar(
                "SELECT at FROM event_log WHERE entity_id = ? AND event = 'post.created'",
            )
            .bind(&id)
            .fetch_one(&w.state.pool)
            .await
            .unwrap();
            json!({"entity_type": "post", "entity_id": id, "event": "post.created", "at": at})
        }
        // The brief is on and its window is open now; with nothing waiting it
        // still sends its quiet line to the linked chat.
        "brief.send" => {
            let local = w.state.clock.now().with_timezone(&w.state.config.tz());
            let hour = chrono::Timelike::hour(&local).saturating_sub(1);
            let value = json!({"enabled": true, "hour": hour, "quiet_line": true}).to_string();
            sqlx::query(
                r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
                   VALUES ('brief', ?, 1, 'k1', '2026-12-21T00:00:00.000Z')"#,
            )
            .bind(value)
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({})
        }
        "appointment.find_slots" => json!({}),
        "appointment.day" => json!({"date": "2026-12-12"}),
        "appointment.upcoming" => json!({}),
        "appointment.hours.get" => {
            appointment_clinic(w).await;
            json!({})
        }
        // New weekly hours for the clinic's doctor.
        "appointment.hours.set" => {
            let c = appointment_clinic(w).await;
            json!({"provider": c.provider, "days": ["sat", "mon"],
                   "ranges": [{"start": "16:00", "end": "20:00"}]})
        }
        // A staff booking into a free slot of its own clinic.
        "appointment.book" => {
            let c = appointment_clinic(w).await;
            json!({"service": c.svc, "provider": c.provider, "start": c.last,
                   "name": "بیمار", "mobile": "09121234567",
                   "idempotency_key": "k1-book", "notify": false})
        }
        // A booked one, moved to the clinic's first slot.
        "appointment.reschedule" => {
            let c = appointment_clinic(w).await;
            let b = staff_book(w, &c, "09131234567", "k1-resched-src").await;
            json!({"booking": b, "start": c.first, "idempotency_key": "k1-resched"})
        }
        "appointment.set_status" => {
            let c = appointment_clinic(w).await;
            let b = staff_book(w, &c, "09141234567", "k1-status-src").await;
            json!({"booking": b, "status": "confirmed"})
        }
        // A clinic open all day but Friday; the last free start of the
        // first free day after today (clear of the notice, whatever the
        // wall clock says).
        "appointment.hold" => json!({"token": appointment_token(w).await,
                                     "name": "بیمار", "mobile": "09121234567"}),
        // A held booking (its own clinic) and the code the hold returned.
        "appointment.confirm" => {
            let held = w
                .state
                .commands
                .run(
                    &w.owner,
                    "appointment.hold",
                    json!({"token": appointment_token(w).await,
                           "name": "بیمار", "mobile": "09351234567"}),
                )
                .await
                .unwrap_or_else(|e| panic!("appointment.hold: {e:?}"));
            json!({"booking": held["booking"], "code": held["code"]})
        }
        // A held booking whose code SMS could not be sent.
        "appointment.release_hold" => {
            let held = w
                .state
                .commands
                .run(
                    &w.owner,
                    "appointment.hold",
                    json!({"token": appointment_token(w).await,
                           "name": "بیمار", "mobile": "09191234567"}),
                )
                .await
                .unwrap_or_else(|e| panic!("appointment.hold: {e:?}"));
            json!({"booking": held["booking"]})
        }
        // A held booking whose hold lapsed long ago: the run expires it.
        "appointment.run_due" => {
            crm_parents(w).await;
            let mut d = sample("booking", 9);
            d["status"] = json!("held");
            d["hold_expires_at"] = json!("2020-01-01T00:00:00.000Z");
            w.state
                .commands
                .run(&w.owner, "booking.create", json!({ "data": d }))
                .await
                .unwrap_or_else(|e| panic!("booking.create: {e:?}"));
            json!({})
        }
        // A held booking whose hold lapsed long ago: its own job expires it.
        "appointment.hold.expire" => {
            crm_parents(w).await;
            let mut d = sample("booking", 10);
            d["status"] = json!("held");
            d["hold_expires_at"] = json!("2020-01-01T00:00:00.000Z");
            let made = w
                .state
                .commands
                .run(&w.owner, "booking.create", json!({ "data": d }))
                .await
                .unwrap_or_else(|e| panic!("booking.create: {e:?}"));
            json!({"booking": made["id"]})
        }
        // A booking for tomorrow (Tehran) with the reminder hour at 00:00,
        // so its reminder is due whatever the hour: its own job sends it.
        // The switches are a real booking's, from a hold.
        "appointment.remind" => {
            crm_parents(w).await;
            let held = w
                .state
                .commands
                .run(
                    &w.owner,
                    "appointment.hold",
                    json!({"token": appointment_token(w).await,
                           "name": "بیمار", "mobile": "09361234567"}),
                )
                .await
                .unwrap_or_else(|e| panic!("appointment.hold: {e:?}"));
            let switches: String = sqlx::query_scalar(
                "SELECT json_extract(data, '$.switches') FROM appointments_booking WHERE id = ?",
            )
            .bind(held["booking"].as_str().unwrap())
            .fetch_one(&w.state.pool)
            .await
            .unwrap();
            let mut switches: Value = serde_json::from_str(&switches).unwrap();
            switches["reminder"] = json!(true);
            switches["reminder_hour"] = json!(0);
            let tz = chrono_tz::Asia::Tehran;
            let tomorrow =
                w.state.clock.now().with_timezone(&tz).date_naive() + chrono::Duration::days(1);
            let start = tomorrow
                .and_hms_opt(12, 0, 0)
                .unwrap()
                .and_local_timezone(tz)
                .unwrap()
                .with_timezone(&chrono::Utc);
            let mut d = sample("booking", 11);
            d["local_date"] = json!(tomorrow.format("%Y-%m-%d").to_string());
            d["start_at"] = json!(start.to_rfc3339());
            d["end_at"] = json!((start + chrono::Duration::minutes(30)).to_rfc3339());
            d["switches"] = switches;
            let made = w
                .state
                .commands
                .run(&w.owner, "booking.create", json!({ "data": d }))
                .await
                .unwrap_or_else(|e| panic!("booking.create: {e:?}"));
            json!({"booking": made["id"]})
        }
        // A clinic with the alert on and a threshold of 500 free times, more than its week has.
        "appointment.low_slots" => {
            appointment_clinic(w).await;
            w.state
                .commands
                .run(
                    &w.owner,
                    "booking_settings.create",
                    json!({"data": {"key": "site", "low_slots_alert": true,
                                    "low_slots_threshold": 500, "owner_alert": "bale"}}),
                )
                .await
                .unwrap_or_else(|e| panic!("booking_settings.create: {e:?}"));
            json!({})
        }
        // A booking a visitor made through the booking routes (the only
        // path that makes a cancel link), cancelled from its link.
        "appointment.cancel_by_link" => {
            let visitor = Ctx::system(Actor::visitor(vec!["appointment:visit".into()]));
            let base = "https://k1.example";
            // No cancellation window, whatever the wall clock says.
            w.state
                .commands
                .run(
                    &w.owner,
                    "booking_settings.create",
                    json!({"data": {"key": "site", "cancel_window_hours": 0}}),
                )
                .await
                .unwrap_or_else(|e| panic!("booking_settings.create: {e:?}"));
            let held = w
                .state
                .commands
                .run(
                    &visitor,
                    "appointment.hold",
                    json!({"token": appointment_token(w).await, "name": "بیمار",
                           "mobile": "09171234567", "cancel_base": base}),
                )
                .await
                .unwrap_or_else(|e| panic!("appointment.hold: {e:?}"));
            w.state
                .commands
                .run(
                    &visitor,
                    "appointment.confirm",
                    json!({"booking": held["booking"], "code": held["code"], "cancel_base": base}),
                )
                .await
                .unwrap_or_else(|e| panic!("appointment.confirm: {e:?}"));
            let body: String = sqlx::query_scalar(
                "SELECT body FROM outbox WHERE body LIKE '%/b/cancel/%' ORDER BY rowid DESC LIMIT 1",
            )
            .fetch_one(&w.state.pool)
            .await
            .unwrap();
            let token = body.split("/b/cancel/").nth(1).unwrap().trim().to_owned();
            json!({"token": token, "cancel": true})
        }
        // An activity that also moves `k1-opp`'s follow-up (two entity writes).
        "crm.log_activity" => {
            crm_parents(w).await;
            json!({"data": {"opportunity": "k1-opp", "summary": "تماس",
                            "occurred_at": "2026-12-10T08:00:00Z",
                            "next_follow_up": "2026-12-12T05:30:00Z"}})
        }
        // Sets a tag and a URL on `k1-opp` and notes a demo activity.
        "crm.opportunity.attach_demo" => {
            crm_parents(w).await;
            json!({"opportunity": "k1-opp", "demo_url": "https://amir.karbaft.ir"})
        }
        // Closes `k1-opp` as won and notes the close.
        "crm.opportunity.mark_won" => {
            crm_parents(w).await;
            json!({"opportunity": "k1-opp", "value_rial": 1_000_000})
        }
        // Marks `k1-opp` not suitable and its business rejected (two entity writes).
        "crm.next_step.set" => {
            crm_parents(w).await;
            json!({"opportunity": "k1-opp", "step": "not_suitable", "reason": "تعطیل شده"})
        }
        // A first contact needs a chosen step and a text for the trade.
        "crm.first_contact.prepare" | "crm.first_contact.sent" => {
            crm_parents(w).await;
            run_owner(
                w,
                "crm.next_step.set",
                json!({"opportunity": "k1-opp", "step": "look_at_site"}),
            )
            .await;
            run_owner(
                w,
                "crm_growth_asset.create",
                json!({"data": {"kind": "message", "title": "اولین تماس",
                                "tag": "first-general", "body": "سلام {business}"}}),
            )
            .await;
            if name == "crm.first_contact.prepare" {
                json!({"opportunity": "k1-opp"})
            } else {
                json!({"opportunity": "k1-opp", "way": "phone", "text": "سلام",
                       "follow_up": "2099-01-01T05:30:00Z"})
            }
        }
        "crm.offer.save" | "crm.offer.preview" | "crm.offer.list" => {
            crm_parents(w).await;
            match name {
                "crm.offer.save" => offer_draft_input(),
                "crm.offer.list" => json!({"opportunity": "k1-opp"}),
                _ => json!({"id": offer_draft(w).await}),
            }
        }
        "crm.offer.states" => {
            crm_parents(w).await;
            offer_draft(w).await;
            json!({})
        }
        // A ready offer a person says they sent.
        "crm.offer.sent" => {
            crm_parents(w).await;
            let id = offer_draft(w).await;
            run_owner(w, "crm.offer.ready", json!({ "id": id })).await;
            json!({"id": id, "way": "bale", "follow_up": "2099-01-01T05:30:00Z"})
        }
        "crm.offer.ready" | "crm.offer.withdraw" => {
            crm_parents(w).await;
            json!({"id": offer_draft(w).await})
        }
        // A ready offer whose button was pressed: the call goes on the deal.
        "crm.offer.follow_up" => {
            crm_parents(w).await;
            let id = offer_draft(w).await;
            let ready = run_owner(w, "crm.offer.ready", json!({ "id": id })).await;
            let page = ready["path"]
                .as_str()
                .unwrap()
                .trim_start_matches('/')
                .to_owned();
            let reply =
                run_owner(w, "crm_offer_reply.create", json!({"data": {"page": page}})).await;
            json!({"entity_type": "crm_offer_reply", "entity_id": reply["id"],
                   "event": "crm_offer_reply.created", "at": "2026-12-23T09:00:00.000Z"})
        }
        "crm.first_contact.starters" => json!({}),
        "crm.stage_history" | "crm.payments" | "crm.contact.closed" => json!({}),
        "crm.payment.record" => {
            crm_parents(w).await;
            json!({"opportunity": "k1-opp", "amount_rial": 1_000_000,
                   "paid_on": "2026-12-01", "reference": "k1-ref-1"})
        }
        "crm.payment.void" => {
            crm_parents(w).await;
            run_owner(
                w,
                "crm.payment.record",
                json!({"opportunity": "k1-opp", "amount_rial": 1_000_000,
                       "paid_on": "2026-12-01", "reference": "k1-ref-2"}),
            )
            .await;
            json!({"id": 1, "reason": "k1"})
        }
        // An opportunity with a demo attached; opening its link notes `link_opened`.
        "crm.demo_link.open" => {
            crm_parents(w).await;
            let out = w
                .state
                .commands
                .run(
                    &w.owner,
                    "crm.opportunity.attach_demo",
                    json!({"opportunity": "k1-opp", "demo_url": "https://amir.karbaft.ir"}),
                )
                .await
                .unwrap_or_else(|e| panic!("crm.opportunity.attach_demo: {e:?}"));
            json!({"tag": out["tag"], "record": true})
        }
        // S4 outreach: a draft from an approved message asset (no demo link).
        "crm.outreach.draft" => {
            outreach_parents(w).await;
            json!({"opportunity": "k1-opp", "asset_tag": "k1-msg", "channel": "bale",
                   "contact": "k1-contact"})
        }
        // Read only (listed in READS).
        "crm.outreach.check" => json!({"id": outreach_draft(w, "bale").await}),
        // The lead follow-up (package F). The look a day later: one
        // run-once job for the engine and one event, in one transaction.
        "lead.followup.due" => json!({"entity_type": "lead",
            "entity_id": waiting_lead(w).await, "event": "lead.created",
            "at": "2026-12-22T09:00:00Z"}),
        // The task rules: the command a rule runs, on one made-up key.
        "work.ensure" => ensure_task(),
        "work.close" => {
            run_owner(w, "work.ensure", ensure_task()).await;
            json!({"key": "request:probe", "state": "done"})
        }
        // The rules job with a rule on and one new request: one task, one event.
        #[cfg(feature = "leads")]
        "work.rules" => {
            run_owner(
                w,
                "settings.update",
                json!({"group": "task_rules", "version": 0, "value": {"new_request": true}}),
            )
            .await;
            waiting_lead(w).await;
            json!({})
        }
        // The service notice: one client, reached by Bale.
        "crm.notice.clients" => json!({}),
        "crm.notice.preview" => {
            client(w).await;
            json!({"body": "خبر", "businesses": ["k1-biz"]})
        }
        "crm.notice.send" => {
            client(w).await;
            notice()
        }
        "crm.notice.feed" => {
            client(w).await;
            run_owner(w, "crm.notice.send", notice()).await;
            json!({})
        }
        "crm.notice.stop" => {
            client(w).await;
            run_owner(w, "crm.notice.send", notice()).await;
            json!({"key": "k1"})
        }
        "crm.notice.result" => json!({"key": "k1"}),
        // Read only (listed in READS).
        "lead.followup.check" => json!({"id": waiting_lead(w).await}),
        "lead.followup.claim" => json!({"id": waiting_lead(w).await}),
        #[cfg(feature = "appointments")]
        "appointment.approve_and_tell" => waiting_booking(w).await,
        "crm.offer.opened" => json!({"token": sent_offer(w).await.1}),
        "crm.offer.nudge" => {
            let (id, _) = sent_offer(w).await;
            opened_long_ago(w, &id).await;
            json!({"id": id, "body": karb_module_crm::NUDGE_TEXT})
        }
        // One rule on and one case for it: one card.
        "proactive.scan" => {
            let (id, _) = sent_offer(w).await;
            opened_long_ago(w, &id).await;
            let value = json!({"offer_enabled": true}).to_string();
            sqlx::query(
                r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
                   VALUES ('proactive', ?, 1, 'k1', '2026-12-21T00:00:00.000Z')"#,
            )
            .bind(value)
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({})
        }
        // The approved message: one SMS in the outbox, the lead marked.
        #[cfg(feature = "leads")]
        "lead.followup.send" => json!({"id": due_lead(w).await,
            "body": "سلام، برای هماهنگی به همین پیام پاسخ دهید."}),
        // A bale draft: approving it enqueues one message and logs outreach_sent.
        "crm.outreach.approve" => {
            json!({"id": outreach_draft(w, "bale").await, "version": 1})
        }
        "crm.outreach.reject" => {
            json!({"id": outreach_draft(w, "bale").await, "reason": "نه"})
        }
        // An approved manual draft, marked as sent by hand.
        "crm.outreach.mark_sent" => {
            let id = outreach_draft(w, "manual").await;
            run_owner(w, "crm.outreach.approve", json!({"id": id, "version": 1})).await;
            json!({"id": id})
        }
        // A reply asking to stop: activity, follow-up and do-not-contact.
        "crm.outreach.log_reply" => {
            crm_parents(w).await;
            json!({"opportunity": "k1-opp", "stop": true})
        }
        // A queued bale draft whose outbox row was sent.
        "crm.outreach.reconcile" => {
            let id = outreach_draft(w, "bale").await;
            run_owner(w, "crm.outreach.approve", json!({"id": id, "version": 1})).await;
            sqlx::query("UPDATE outbox SET status = 'sent'")
                .execute(&w.state.pool)
                .await
                .unwrap();
            json!({})
        }
        // Erases a draft (sealed delete) and notes the erase on `k1-opp`.
        "crm.outreach.erase" => json!({"id": outreach_draft(w, "bale").await}),
        "crm.outreach.settings_set" => json!({"daily_cap": 5}),
        // A found business with a weak site: the business, a deal, the
        // audit and a first message drafted from the approved asset.
        "crm.prospect.file" => {
            outreach_parents(w).await;
            found_business("osm:node/901")
        }
        "crm.import" => {
            outreach_parents(w).await;
            json!({"prospects": [found_business("osm:node/902")]})
        }
        // A manual message sent on `k1-opp` whose follow-up is past due:
        // the pulse drafts the follow-up and moves the date.
        "crm.pulse.run" => {
            let id = outreach_draft(w, "manual").await;
            run_owner(w, "crm.outreach.approve", json!({"id": id, "version": 1})).await;
            run_owner(w, "crm.outreach.mark_sent", json!({"id": id})).await;
            sqlx::query(
                "UPDATE crm_crm_opportunity
                 SET data = json_set(data, '$.next_follow_up', '2020-01-01T00:00:00.000Z')
                 WHERE id = 'k1-opp'",
            )
            .execute(&w.state.pool)
            .await
            .unwrap();
            run_owner(
                w,
                "crm.outreach.settings_set",
                json!({"pulse_enabled": true, "followup_asset_tag": "k1-msg"}),
            )
            .await;
            json!({})
        }
        // A manual message sent on `k1-opp`, then closed as won long ago
        // with the referral message switched on: the ask is drafted and the
        // opportunity stamped.
        "crm.referral.ask" => {
            let id = outreach_draft(w, "manual").await;
            run_owner(w, "crm.outreach.approve", json!({"id": id, "version": 1})).await;
            run_owner(w, "crm.outreach.mark_sent", json!({"id": id})).await;
            sqlx::query(
                "UPDATE crm_crm_opportunity
                 SET data = json_set(data, '$.stage', 'won',
                                     '$.won_at', '2020-01-01T00:00:00.000Z')
                 WHERE id = 'k1-opp'",
            )
            .execute(&w.state.pool)
            .await
            .unwrap();
            run_owner(
                w,
                "crm.outreach.settings_set",
                json!({"pulse_enabled": true, "referral_asset_tag": "k1-msg"}),
            )
            .await;
            json!({"entity_type": "crm_opportunity", "entity_id": "k1-opp",
                   "event": "crm_opportunity.updated", "at": "2026-12-22T09:00:00.000Z"})
        }
        // The bookmarks are placed, then `k1-opp` is closed: the pass
        // schedules the referral ask's job and moves a bookmark.
        "subscription.scan" => {
            crm_parents(w).await;
            run_owner(w, "subscription.scan", json!({})).await;
            run_owner(
                w,
                "crm.opportunity.mark_won",
                json!({"opportunity": "k1-opp", "value_rial": 1_000_000}),
            )
            .await;
            json!({})
        }
        // The MCP door's keys (#459), in a build with the `mcp` feature.
        "mcp.key.create" => json!({"label": "k1"}),
        "mcp.key.list" => json!({}),
        "mcp.key.revoke" => {
            let key = run_owner(w, "mcp.key.create", json!({"label": "k1"})).await;
            json!({"id": key["id"]})
        }
        // The owner holds a key and their password changes after it was made.
        "mcp.api.sweep" => {
            sqlx::query(
                "INSERT OR REPLACE INTO mcp_api_idempotency \
                 (key_id, idempotency_key, request_hash, created_at) \
                 VALUES ('k', 'k', '', '2000-01-01T00:00:00.000Z')",
            )
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({})
        }
        "mcp.key.revoke_for_user" => {
            run_owner(w, "mcp.key.create", json!({"label": "k1"})).await;
            json!({"entity_type": "user", "entity_id": "owner-1",
                   "event": "user.password_changed", "at": "2999-01-01T00:00:00.000Z"})
        }
        "wallet.topup_request" => json!({"amount_rial": 100_000}),
        "modules.set_enabled" => json!({"module": "faq", "enabled": false}),
        "plans.save" => json!({"slug": "pro", "name": "حرفه‌ای", "price_rial": 100_000,
                               "duration_days": 30, "quotas": {"storage_bytes": 1000}}),
        // #92: a paid purchase, granted by the gateway callback (not a command).
        "plans.refund" => {
            let plan = w
                .state
                .commands
                .run(&w.owner, "plans.save", prepare_plan())
                .await
                .unwrap();
            let ctx = Ctx::system(Actor::visitor(vec![]));
            let start = karb_plans::checkout(
                &w.state.payments,
                &w.state.pool,
                &ctx,
                "subject-1",
                plan["slug"].as_str().unwrap(),
            )
            .await
            .unwrap();
            let track: String = sqlx::query_scalar(
                "SELECT i.track_id FROM plan_purchase p
                 JOIN payment_intent i ON i.id = p.intent_id WHERE p.id = ?",
            )
            .bind(&start.purchase_id)
            .fetch_one(&w.state.pool)
            .await
            .unwrap();
            w.payments.inner.pay(&track);
            w.state
                .payments
                .settle(&Ctx::system(Actor::system()), &track)
                .await
                .unwrap();
            json!({"purchase_id": start.purchase_id, "amount_rial": 100_000})
        }
        "page.change" => {
            let id = create(w, "page").await;
            json!({"page_id": id, "version": 1, "ops": [{"op": "set", "id": "hero", "props": {"title": "نو"}}]})
        }
        "page.set_block" => {
            let id = create(w, "page").await;
            json!({"page_id": id, "version": 1, "block_id": "hero", "props": {"title": "نو"}})
        }
        "page.add_block" => {
            let id = create(w, "page").await;
            json!({"page_id": id, "version": 1, "after": null,
                   "block": {"id": "more", "type": "hero", "props": {"title": "بیشتر"}}})
        }
        "changeset.approve" | "changeset.reject" => json!({"id": proposal(w).await}),
        "probe.pin" => json!({"note": create(w, "probe_note").await}),
        // The control room's site requests: a new one, then each verb on a
        // row in the state it acts on.
        "fleet.report.keep" => {
            json!({"host": "host-1", "at": "2026-12-11T10:00:00Z", "error": "unreachable"})
        }
        "fleet.site.request" => json!({"site": "k1-new", "pack": "professional",
            "business_name": "کلینیک", "city": "شیراز", "phone": "09125550000",
            "consent": true, "host_id": "host-1"}),
        "fleet.site.accept" => json!({"id": site_request(w, "requested").await}),
        "fleet.site.suspend" => json!({"id": site_request(w, "ready").await}),
        "fleet.site.resume" => json!({"id": site_request(w, "suspended").await}),
        "fleet.site.stop_waiting" => {
            let mut data = sample("fleet_site_request", 1);
            data["state"] = json!("provisioning");
            data["job_id"] = json!("0".repeat(32));
            data["waiting"] = json!("no_answer");
            data["since"] = json!("2020-01-01T00:00:00+00:00");
            let input = json!({ "data": data });
            let out = w
                .state
                .commands
                .run(&w.owner, "fleet_site_request.create", input)
                .await
                .unwrap_or_else(|e| panic!("creating a waiting site request: {e:?}"));
            json!({"id": out["id"]})
        }
        "fleet.site.retry" => {
            let mut data = sample("fleet_site_request", 1);
            data["state"] = json!("failed");
            data["failed_step"] = json!("refused");
            let input = json!({ "data": data });
            let out = w
                .state
                .commands
                .run(&w.owner, "fleet_site_request.create", input)
                .await
                .unwrap_or_else(|e| panic!("creating a failed site request: {e:?}"));
            json!({"id": out["id"]})
        }
        "fleet.site.set_host" => {
            json!({"id": site_request(w, "ready").await, "host": "k1.example.ir"})
        }
        "fleet.demo.check" | "fleet.poll" | "fleet.follow" => json!({}),
        "fleet.site.check_certificate" => {
            let mut data = sample("fleet_site_request", 1);
            data["state"] = json!("ready");
            data["domain"] = json!("k1.example.ir");
            data["certificate"] = json!("failed");
            let input = json!({ "data": data });
            let out = w
                .state
                .commands
                .run(&w.owner, "fleet_site_request.create", input)
                .await
                .unwrap_or_else(|e| panic!("creating a connected site request: {e:?}"));
            json!({"id": out["id"]})
        }
        // Knowledge Karb: a read that logs only that it searched.
        "knowledge.search" => {
            create(w, "kb_source").await;
            json!({"query": "متن"})
        }
        // Studio: one op on the version the fixture just created.
        "studio_composition.change" => {
            let id = create(w, "studio_composition").await;
            json!({"id": id, "base": 1, "ops": [{"op": "add_item", "track": "title",
                "item": {"id": "k1-title", "at": {"page": 0},
                    "content": {"type": "text", "text": "تیتر"},
                    "props": {"role": "title", "background": "#0f766e"}}}]})
        }
        // One page, kept as a file of the site.
        "studio_composition.export" => {
            let id = create(w, "studio_composition").await;
            let ops = json!([{"op": "add_item", "track": "title",
                "item": {"id": "k1-title", "at": {"page": 0},
                    "content": {"type": "text", "text": "تیتر"},
                    "props": {"role": "title", "background": "#0f766e"}}}]);
            let change = json!({"id": id, "base": 1, "ops": ops});
            run_owner(w, "studio_composition.change", change).await;
            json!({ "id": id })
        }
        // H0-9 (K7): a message that failed for good, text still kept.
        "outbox.retry" => {
            sqlx::query(
                "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at,
                                     created_at)
                 VALUES ('k1-failed', 'bale', '777', 'پیام', 'failed', 6, ?, ?)",
            )
            .bind(karb_core::clock::to_db(w.state.clock.now()))
            .bind(karb_core::clock::to_db(w.state.clock.now()))
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({"id": "k1-failed"})
        }
        // A declared job to pause; the table is infrastructure, so the
        // fixture writes the row the boot would have written.
        "job.pause" => {
            sqlx::query(
                "INSERT INTO job_state (name, module, command, every_secs, next_due_at)
                 VALUES ('k1.job', 'k1', 'k1.noop', 60, ?)",
            )
            .bind(karb_core::clock::to_db(w.state.clock.now()))
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({"name": "k1.job", "on": true})
        }
        // A waiting run-once job to cancel.
        "job.stop" => {
            sqlx::query(
                "INSERT INTO job_once (id, module, key, command, input, perms, lane, status,
                                       run_at, max_attempts, created_at)
                 VALUES ('k1-once', 'k1', 'k', 'k1.noop', '{}', '[\"k1:x\"]', 'default',
                         'pending', ?1, 5, ?1)",
            )
            .bind(karb_core::clock::to_db(w.state.clock.now()))
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({"id": "k1-once"})
        }
        // #702: one queued message for the delivery pass to send.
        "outbox.send" => {
            let mut tx = w.state.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
            outbox::enqueue(&mut tx, &w.owner, "bale", "777", "پیام")
                .await
                .unwrap();
            tx.commit().await.unwrap();
            json!({})
        }
        // A text sent three days ago that nobody could say anything about.
        "outbox.delivery" => {
            sqlx::query(
                "INSERT INTO outbox (id, channel, recipient, body, status, attempts, next_at,
                                     created_at, sent_at, provider, provider_id, delivery)
                 VALUES ('k1-sent', 'sms', '09120000000', '', 'sent', 1, ?1, ?1, ?1,
                         'kavenegar', '1', 'awaiting')",
            )
            .bind(karb_core::clock::to_db(
                w.state.clock.now() - chrono::Duration::days(3),
            ))
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({})
        }
        // #702: a top-up opened an hour ago and paid at the gateway, never
        // called back, so the reconcile asks, verifies and credits it.
        "payment.reconcile" => {
            let start = w
                .state
                .commands
                .run(
                    &w.owner,
                    "wallet.topup_request",
                    json!({"amount_rial": 100_000}),
                )
                .await
                .unwrap();
            let track: String =
                sqlx::query_scalar("SELECT track_id FROM payment_intent ORDER BY at DESC LIMIT 1")
                    .fetch_one(&w.state.pool)
                    .await
                    .unwrap();
            assert!(start.is_object());
            w.payments.inner.pay(&track);
            sqlx::query("UPDATE payment_intent SET at = ? WHERE track_id = ?")
                .bind(karb_core::clock::to_db(
                    w.state.clock.now() - chrono::Duration::hours(1),
                ))
                .bind(&track)
                .execute(&w.state.pool)
                .await
                .unwrap();
            json!({})
        }
        // F2c: an accepted provider event waiting for its job. No provider is enabled in this
        // world, so the run marks it failed: an infrastructure write, no event.
        "inbound.process" => {
            sqlx::query(
                "INSERT INTO inbound_event (id, provider, event_id, received_at, body)
                 VALUES ('k1-event', 'fake', 'k1', '2026-12-22T00:00:00.000Z', '{}')",
            )
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({"id": "k1-event"})
        }
        // #702: a hold taken 20 minutes ago, past its expiry, for the expiry
        // job (by id) and the hourly sweep (every expired hold).
        "entitlement.purchase" => {
            sell_probe(w).await;
            let ctx = Ctx::system(Actor::system());
            let wallet = karb_core::wallet::WalletCtx::new(&w.state.pool, &ctx);
            karb_core::wallet::topup(&wallet, 1000, "k1-topup")
                .await
                .unwrap();
            json!({"feature": "module:k1probe", "unit": "30d", "amount_rial": 100})
        }
        "entitlement.grant" => json!({"feature": "module:k1probe"}),
        // One entitlement ending soon (the owner is told), one module on
        // sale with none (switched off), one past its end (closed).
        "entitlement.expire" => {
            sell_probe(w).await;
            let soon = karb_core::clock::to_db(w.state.clock.now() + chrono::Duration::days(1));
            sqlx::query(
                "INSERT INTO site_entitlement (feature, source, ref, starts_at, expires_at)
                 VALUES ('module:k1probe', 'grant', 'k1', '2020-01-01T00:00:00.000Z', ?1),
                        ('module:k1probe', 'grant', 'k1', '2020-01-01T00:00:00.000Z',
                         '2020-02-01T00:00:00.000Z')",
            )
            .bind(soon)
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({})
        }
        "wallet.hold.expire" | "wallet.hold.sweep" => {
            let past = Ctx {
                clock: Arc::new(karb_core::clock::FixedClock(
                    w.state.clock.now() - chrono::Duration::minutes(20),
                )),
                ..Ctx::system(Actor::system())
            };
            let w2 = karb_core::wallet::WalletCtx::new(&w.state.pool, &past);
            karb_core::wallet::topup(&w2, 1000, "k1-topup")
                .await
                .unwrap();
            let id = karb_core::wallet::hold(&w2, "ai", "k1-hold", 400)
                .await
                .unwrap();
            if name == "wallet.hold.sweep" {
                json!({})
            } else {
                json!({"id": id.0})
            }
        }
        // A pending proposal for a registered `Ask` command. K1 exercises
        // only the reject path: an approval commits the approved command
        // first and marks the row after, by design (a crash between the two
        // is settled by the effect key, not rolled back). The approve path is
        // covered by `crates/core/tests/proposal_decide.rs` and
        // `crates/server/tests/engine_approval.rs`. The row is written here
        // because no command files a proposal: an origin calls the store.
        "proposal.decide" => {
            file_proposal(w, "k1", "k1-key").await;
            json!({"id": "k1-proposal", "approve": false})
        }
        // The same, filed by the engine: the old command name still decides it.
        "engine.approval.decide" => {
            file_proposal(w, "engine", "k1-run:1").await;
            json!({"id": "k1-proposal", "approve": false})
        }
        // A read that logs only that it listed.
        "engine.approval.list" => json!({}),
        "engine.pause_role" => json!({"role": "writer", "on": true}),
        "engine.pause_agents"
        | "engine.hold_outbox"
        | "engine.assistant.set"
        | "engine.documents.set" => {
            json!({"on": true})
        }
        "engine.budget.raise_today" => json!({"scope_key": "global", "usd": 1.0}),
        // The workflow the world's engine folder holds (`engine_folder`).
        "engine.workflow.set" => json!({"name": "k1", "on": true}),
        "engine.workflow.list" => json!({}),
        // A run starts only for a workflow that is on.
        "engine.run.start" => {
            sqlx::query(
                "INSERT INTO engine_workflow (name, enabled, owner_sub, set_at)
                 VALUES ('k1', 1, 'owner-1', '2026-12-22T00:00:00Z')",
            )
            .execute(&w.state.pool)
            .await
            .unwrap();
            json!({"workflow": "k1", "key": "k1"})
        }
        // Shop Karb: reads that log only that they read.
        "shop.catalogue" => {
            shop_parents(w).await;
            json!({})
        }
        "shop.product" => {
            shop_parents(w).await;
            json!({"slug": "k1-shop-product"})
        }
        "shop.product.check" => {
            shop_parents(w).await;
            json!({"category": "k1-shop-cat", "attributes": []})
        }
        // Shop step 2. The generated update may not change what the order
        // computed, so it changes the buyer's note on the stored row.
        "shop_order.update" => {
            let id = create(w, "shop_order").await;
            let stored: String =
                sqlx::query_scalar("SELECT data FROM shop_shop_order WHERE id = ?")
                    .bind(&id)
                    .fetch_one(&w.state.pool)
                    .await
                    .unwrap();
            let mut data: Value = serde_json::from_str(&stored).unwrap();
            data["note"] = json!("زنگ بزنید");
            json!({"id": id, "version": 1, "data": data})
        }
        "shop_order.confirm_payment" => json!({"id": create(w, "shop_order").await,
            "seen_state": "new", "seen_payment": "unpaid"}),
        "shop_order.set_state" => json!({"id": create(w, "shop_order").await,
            "state": "confirmed", "seen_state": "new", "seen_payment": "unpaid"}),
        "shop_order.cancel" => json!({"id": create(w, "shop_order").await,
            "reason": "پشیمان شد", "seen_state": "new", "seen_payment": "unpaid"}),
        // Confirmed, then taken back.
        "shop_order.step_back" => {
            let id = create(w, "shop_order").await;
            let confirm = json!({"id": id, "state": "confirmed",
                "seen_state": "new", "seen_payment": "unpaid"});
            w.state
                .commands
                .run(&w.owner, "shop_order.set_state", confirm)
                .await
                .unwrap();
            json!({"id": id, "step": "state", "reason": "k1",
                "seen_state": "confirmed", "seen_payment": "unpaid"})
        }
        // A cancelled order whose buyer says they paid.
        "shop_order.close_money" => {
            let id = create(w, "shop_order").await;
            // Where an order stands moves only while the shop marks it.
            let mut tx = w.state.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
            for sql in [
                "INSERT INTO shop_order_move (id) VALUES (?)",
                "UPDATE shop_shop_order SET data = json_set(data, '$.state', 'cancelled',
                     '$.cancel_reason', 'k1', '$.payment_state', 'claimed') WHERE id = ?",
                "DELETE FROM shop_order_move WHERE id = ?",
            ] {
                sqlx::query(sql).bind(&id).execute(&mut *tx).await.unwrap();
            }
            tx.commit().await.unwrap();
            json!({"id": id, "outcome": "nothing_arrived",
                "seen_state": "cancelled", "seen_payment": "claimed"})
        }
        "shop_order.waiting" => json!({}),
        "shop_order.note_claim" => json!({"entity_type": "shop_payment_claim",
            "entity_id": create(w, "shop_payment_claim").await,
            "event": "shop_payment_claim.created",
            "at": "2026-12-22T00:00:00Z"}),
        // A delivered order older than the period asked for.
        "shop_order.retention" => {
            insert_row(
                w,
                "shop_shop_order",
                "k1-old-order",
                &order_row(998, "delivered", 901),
                "2020-01-01T00:00:00Z",
            )
            .await;
            json!({"older_than_days": 365})
        }
        // Licences: a batch of one licence with one item; it logs the batch.
        "licenses.import" => json!({"licenses": [{
            "id": "k1-license", "title": "مجوز", "sector": "صنفی",
            "source_url": "https://example.test/k1", "retrieved_at": "2026-11-25T19:06:48Z",
            "items": [{"kind": "cost", "seq": 1, "label": "هزینه"}],
        }]}),
        // Licences: one licence with a guide and one inquiry is seeded, so derive
        // has something to compute; it writes the base kit and the families and
        // logs the run.
        "licenses.derive" => {
            for sql in [
                "INSERT OR IGNORE INTO licenses_license
                    (id, title, sector, guide, source_url, retrieved_at)
                 VALUES ('k1-license', 'مجوز', 'صنفی', 'راهنما',
                         'https://example.test/k1', '2026-11-25T19:06:48Z')",
                "INSERT OR IGNORE INTO licenses_item (license_id, kind, seq, label)
                 VALUES ('k1-license', 'inquiry', 1, 'استعلام')",
            ] {
                sqlx::query(sql).execute(&w.state.pool).await.unwrap();
            }
            json!({})
        }
        // Translations: English is switched on, a page exists; `delete` removes
        // what `set` wrote first.
        "translation.set" | "translation.delete" => {
            sqlx::query(
                r#"INSERT OR REPLACE INTO settings ("group", value, version, updated_by, updated_at)
                   VALUES ('languages', '{"base":"fa","enabled":["en"]}', 1, 'k1', '2026-12-17T00:00:00.000Z')"#,
            )
            .execute(&w.state.pool)
            .await
            .unwrap();
            let id = create(w, "page").await;
            let set = json!({"target_type": "page", "target_id": id, "lang": "en",
                             "fields": {"title": "Home"}, "published": false});
            if name == "translation.delete" {
                w.state
                    .commands
                    .run(&w.owner, "translation.set", set.clone())
                    .await
                    .unwrap();
                json!({"target_type": "page", "target_id": id, "lang": "en"})
            } else {
                set
            }
        }
        // Pieces are saved only with the page builder on.
        "composition.save" => {
            layout_on(w).await;
            json!({"piece": sample("composition", 1), "base_version": 0})
        }
        "composition.remove" => {
            layout_on(w).await;
            create(w, "composition").await;
            json!({"type": "lib_k1_row", "version": 1})
        }
        _ => {
            let (type_, verb) = name.rsplit_once('.').expect("qualified command name");
            if type_ == "composition" {
                layout_on(w).await;
            }
            crm_parents(w).await;
            shop_parents(w).await;
            charges_parents(w).await;
            order_parents(w, type_).await;
            let input = generic_input(w, type_, verb).await;
            if type_.starts_with("channels_") {
                channels_parents(w).await;
            }
            input
        }
    }
}

/// Turns the page builder on (pieces are saved only with it on).
async fn layout_on(w: &World) {
    sqlx::query(
        r#"INSERT OR REPLACE INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('layout', '{"enabled":true}', 1, 'k1', '2026-12-21T00:00:00.000Z')"#,
    )
    .execute(&w.state.pool)
    .await
    .unwrap();
}

/// A published post of its own.
async fn content_post(w: &World) -> String {
    let data = json!({"slug": "k1-content", "title": "عنوان", "body": "متن", "published": true});
    let out = w
        .state
        .commands
        .run(&w.owner, "post.create", json!({ "data": data }))
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

/// An unpublished post of its own.
async fn content_draft(w: &World) -> String {
    let data = json!({"slug": "k1-draft", "title": "پیش‌نویس", "body": "متن", "published": false});
    let out = run_owner(w, "post.create", json!({ "data": data })).await;
    out["id"].as_str().unwrap().to_owned()
}

/// Two owners in the database: the acting one (`owner-1`) and `k1-user`.
async fn staff_rows(w: &World) {
    for (id, name) in [("owner-1", "owner"), ("k1-user", "k1-other")] {
        sqlx::query(
            "INSERT INTO users (id, username, password_hash, created_at)
             VALUES (?, ?, '!', '2026-12-22T00:00:00.000Z')",
        )
        .bind(id)
        .bind(name)
        .execute(&w.state.pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO user_roles (user_id, role_id)
             SELECT ?, id FROM roles WHERE name = 'admin'",
        )
        .bind(id)
        .execute(&w.state.pool)
        .await
        .unwrap();
    }
}

/// The input of a generic entity command (`<type>.<verb>`), after its setup.
async fn generic_input(w: &World, type_: &str, verb: &str) -> Value {
    match verb {
        "create" | "intake" => json!({"data": sample(type_, 2)}),
        "update" => {
            let id = create(w, type_).await;
            json!({"id": id, "data": sample(type_, 2), "version": 1})
        }
        "delete" => json!({"id": create(w, type_).await, "version": 1}),
        "erase" => json!({"id": create(w, type_).await}),
        // The generated reads for agents: one row to read, one to find.
        "read" => json!({"id": create(w, type_).await}),
        "find" => {
            create(w, type_).await;
            json!({})
        }
        _ => panic!(
            "no K1/F4 fixture for command {type_}.{verb}: add one to prepare() in \
             crates/server/tests/kernel_invariants.rs"
        ),
    }
}

async fn appointment_token(w: &World) -> String {
    appointment_clinic(w).await.token
}

/// A clinic and two of its free slots on the first free day after today.
struct Clinic {
    svc: Value,
    provider: Value,
    first: String,
    last: String,
    token: String,
}

async fn staff_book(w: &World, c: &Clinic, mobile: &str, key: &str) -> String {
    let out = w
        .state
        .commands
        .run(
            &w.owner,
            "appointment.book",
            json!({"service": c.svc, "provider": c.provider, "start": c.last,
                   "name": "بیمار", "mobile": mobile, "idempotency_key": key}),
        )
        .await
        .unwrap_or_else(|e| panic!("appointment.book: {e:?}"));
    out["booking"].as_str().unwrap().to_owned()
}

async fn appointment_clinic(w: &World) -> Clinic {
    let run = |cmd: &str, input: Value| {
        let (w, cmd) = (w, cmd.to_owned());
        async move {
            w.state
                .commands
                .run(&w.owner, &cmd, input)
                .await
                .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
        }
    };
    let loc = run(
        "location.create",
        json!({"data": {"name": "k1", "timezone": "Asia/Tehran"}}),
    )
    .await["id"]
        .clone();
    let svc = run(
        "service.create",
        json!({"data": {"name": "k1", "duration_min": 30, "location": loc}}),
    )
    .await["id"]
        .clone();
    let p = run(
        "provider.create",
        json!({"data": {"name": "k1", "location": loc}}),
    )
    .await["id"]
        .clone();
    run(
        "provider_service.create",
        json!({"data": {"provider": p, "service": svc}}),
    )
    .await;
    for wd in ["sat", "sun", "mon", "tue", "wed", "thu"] {
        run(
            "availability_rule.create",
            json!({"data": {"provider": p, "weekday": wd, "start": "08:00", "end": "20:00"}}),
        )
        .await;
    }
    let days = run(
        "appointment.find_slots",
        json!({"service": svc, "provider": p}),
    )
    .await;
    let day = days["days"]
        .as_array()
        .unwrap()
        .iter()
        .skip(1)
        .find(|d| d["free"] == true)
        .expect("a free day")["date"]
        .clone();
    let slots = run(
        "appointment.find_slots",
        json!({"service": svc, "provider": p, "day": day}),
    )
    .await;
    let slots = slots["slots"].as_array().unwrap();
    let (first, last) = (slots.first().unwrap(), slots.last().unwrap());
    Clinic {
        svc,
        provider: p,
        first: first["start"].as_str().unwrap().to_owned(),
        last: last["start"].as_str().unwrap().to_owned(),
        token: last["token"].as_str().unwrap().to_owned(),
    }
}

fn ensure_task() -> Value {
    json!({"rule": "new_request", "key": "request:probe", "title": "تماس", "kind": "call",
           "due": "2026-12-23", "about": "request", "about_id": "probe"})
}

fn notice() -> Value {
    json!({"key": "k1", "body": "خبر", "businesses": ["k1-biz"], "confirmed": 1})
}

fn prepare_plan() -> Value {
    json!({"slug": "basic", "name": "پایه", "price_rial": 100_000, "duration_days": 30})
}

/// Puts the probe module on sale, the operator's way.
async fn sell_probe(w: &World) {
    let ctx = Ctx::system(Actor::system());
    let units = ["k1probe", "faq"].map(|m| karb_core::wallet::UnitPrice {
        capability: format!("feature:module:{m}"),
        unit: "30d".into(),
        rial_per_unit: 100,
    });
    let prices = karb_core::wallet::PriceList {
        units: units.to_vec(),
        ..Default::default()
    };
    let wallet = karb_core::wallet::WalletCtx::new(&w.state.pool, &ctx);
    karb_core::wallet::set_prices(&wallet, &prices)
        .await
        .unwrap();
}

async fn command_names() -> Vec<String> {
    let w = world().await;
    let names: Vec<String> = w
        .state
        .commands
        .list()
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect();
    assert!(names.len() > 10, "registry looks empty: {names:?}");
    names
}

/// What one successful run of `name` did.
struct Run {
    business: BTreeSet<String>,
    events: usize,
    /// The events' names, in order.
    names: Vec<String>,
    outbox: usize,
    calls: Vec<String>,
}

async fn run_ok(name: &str) -> Run {
    let w = world().await;
    let input = prepare(&w, name).await;
    w.calls.take();
    let before = snapshot(&w.state.pool).await;
    let mark = "SELECT COALESCE(MAX(seq), 0) FROM event_log";
    let mark: i64 = sqlx::query_scalar(mark)
        .fetch_one(&w.state.pool)
        .await
        .unwrap();
    let out = w.state.commands.run(&caller(&w, name), name, input).await;
    assert!(out.is_ok(), "{name}: the fixture must succeed: {out:?}");
    let after = snapshot(&w.state.pool).await;
    let names = sqlx::query_scalar("SELECT event FROM event_log WHERE seq > ? ORDER BY seq")
        .bind(mark)
        .fetch_all(&w.state.pool)
        .await
        .unwrap();
    Run {
        names,
        business: changed_tables(&before, &after)
            .into_iter()
            .filter(|t| is_business(t))
            .collect(),
        events: rows_added(&before, &after, "event_log"),
        outbox: rows_added(&before, &after, "outbox"),
        calls: w.calls.take(),
    }
}

/// What one run of `name` did when the caller supplied a cause.
struct CauseRun {
    changed_business: bool,
    /// Causes of the `event_log` rows this run wrote.
    causes: Vec<Option<String>>,
}

/// Like `run_ok`, but the owner's context carries `probe:<name>` as its cause.
async fn run_with_cause(name: &str) -> CauseRun {
    let w = world().await;
    let input = prepare(&w, name).await;
    let ctx = Ctx {
        cause: Some(format!("probe:{name}")),
        ..caller(&w, name)
    };
    let before = snapshot(&w.state.pool).await;
    let mark: i64 = sqlx::query_scalar("SELECT COALESCE(MAX(seq), 0) FROM event_log")
        .fetch_one(&w.state.pool)
        .await
        .unwrap();
    let out = w.state.commands.run(&ctx, name, input).await;
    assert!(out.is_ok(), "{name}: the fixture must succeed: {out:?}");
    let after = snapshot(&w.state.pool).await;
    let causes: Vec<Option<String>> =
        sqlx::query_scalar("SELECT cause FROM event_log WHERE seq > ? ORDER BY seq")
            .bind(mark)
            .fetch_all(&w.state.pool)
            .await
            .unwrap();
    CauseRun {
        changed_business: changed_tables(&before, &after)
            .iter()
            .any(|t| is_business(t)),
        causes,
    }
}

/// Whether `name`, run with a cause, leaves it on at least one event. A
/// command that changes no business table has nothing to prove: `None`.
async fn carries_cause(name: &str) -> Option<bool> {
    let run = run_with_cause(name).await;
    let probe = format!("probe:{name}");
    run.changed_business.then(|| {
        run.causes
            .iter()
            .any(|c| c.as_deref() == Some(probe.as_str()))
    })
}

/// Runs `name` with a failure at the `at`-th insert into `target`; the
/// command must fail and the database must be exactly as before. With `only`
/// that event alone fails and the log takes every other, so that a command of
/// `KEEPS_FILES` can take back what it kept.
async fn assert_atomic(name: &str, target: &str, at: usize, only: Option<&str>, metering: bool) {
    let w = world().await;
    let input = prepare(&w, name).await;
    let before = snapshot(&w.state.pool).await;
    arm(&w.state.pool, target, at).await;
    if let Some(only) = only {
        let fault = "UPDATE k1_fault SET only = ? WHERE target = 'event_log'";
        let fault = sqlx::query(fault).bind(only);
        fault.execute(&w.state.pool).await.unwrap();
    }
    let out = w.state.commands.run(&caller(&w, name), name, input).await;
    arm(&w.state.pool, target, 0).await;
    let keeps = KEEPS_FILES.iter().any(|(keeps, _)| *keeps == name);
    if keeps && metering && out.is_ok() {
        let done = "SELECT COUNT(*) FROM event_log WHERE command = ?";
        let done = sqlx::query_scalar::<_, i64>(done).bind(name);
        let done = done.fetch_one(&w.state.pool).await.unwrap();
        assert_eq!(done, 1, "{name}: unmetered, and not said to be done");
        return;
    }
    assert!(
        out.is_err() || LEFT_FOR_NEXT_PASS.contains(&name),
        "{name}: a failure at {target} insert #{at} {only:?} was swallowed: {out:?}"
    );
    let after = snapshot(&w.state.pool).await;
    let mut changed = changed_tables(&before, &after);
    if keeps {
        let old = before.get("storage_object").cloned().unwrap_or_default();
        let lost = old.iter().any(|row| !after["storage_object"].contains(row));
        assert!(!lost, "{name}: a file of before is gone");
        let files = "SELECT id, state FROM storage_object WHERE state <> 'deleted'";
        let files: Vec<(String, String)> = sqlx::query_as(files)
            .fetch_all(&w.state.pool)
            .await
            .unwrap();
        // Where the log takes nothing at all, no file can be marked deleted:
        // the sweep takes an unfinished one, and the error names the rest.
        let said = format!("{out:?}");
        let told = |(id, state): &(String, String)| state == "uploading" || said.contains(id);
        assert!(
            files.is_empty() || only.is_none() && files.iter().all(told),
            "K1 broken: {name} with a failure at {target} insert #{at} {only:?} left {files:?}: {said}"
        );
        let done = "SELECT COUNT(*) FROM event_log WHERE command = ?";
        let done: i64 = sqlx::query_scalar(done)
            .bind(name)
            .fetch_one(&w.state.pool)
            .await
            .unwrap();
        assert_eq!(done, 0, "{name}: it failed and says that it was done");
        // What went up is paid for, and the money book is only added to: one
        // entry for each file that was there, and nothing held open.
        let count = async |sql: &'static str| -> i64 {
            let n = sqlx::query_scalar(sql).fetch_one(&w.state.pool).await;
            n.unwrap()
        };
        let up = "SELECT COUNT(*) FROM event_log WHERE event = 'storage.uploaded'";
        let paid = "SELECT COUNT(*) FROM ledger_entry WHERE kind = 'capture'
                    AND capability = 'storage'";
        let open = "SELECT COUNT(*) FROM wallet_hold WHERE state = 'open'";
        let (up, paid, open) = (count(up).await, count(paid).await, count(open).await);
        assert!(
            only.is_none() || (paid, open) == (up, 0),
            "{name}: {only:?}: {up} went up, {paid} paid for, {open} held open"
        );
        let left = ["storage_object", "ledger_entry", "wallet_hold", "job_once"];
        changed.retain(|t| !left.contains(&t.as_str()) && !AUDIT_TRAIL.contains(&t.as_str()));
    }
    assert!(
        changed.is_empty(),
        "K1 broken: {name} with a failure at {target} insert #{at} left changes in {changed:?}"
    );
}

// ---------------------------------------------------------------- tests

/// A check over every registered command, in parts that run side by side: each
/// command gets sites of its own, so the order means nothing. `part_n` takes
/// every eighth command from the n-th on; together they are all of them.
macro_rules! in_parts {
    ($name:ident, $check:path) => {
        mod $name {
            in_parts!(@ $check, part_0 0, part_1 1, part_2 2, part_3 3,
                part_4 4, part_5 5, part_6 6, part_7 7);
        }
    };
    (@ $check:path, $($part:ident $n:literal),*) => {
        $(#[tokio::test]
        async fn $part() {
            $check($n).await;
        })*
    };
}

const PARTS: usize = 8;

async fn commands_of(part: usize) -> Vec<String> {
    let all = command_names().await;
    all.into_iter().skip(part).step_by(PARTS).collect()
}

/// The parts leave out no command and take none twice.
#[tokio::test]
async fn the_parts_are_all_the_commands() {
    let mut parts = vec![];
    for n in 0..PARTS {
        parts.extend(commands_of(n).await);
    }
    parts.sort();
    let mut all = command_names().await;
    all.sort();
    assert_eq!(parts, all);
}

/// K1 / F3: complete atomic audit for every registered command.
async fn audited(part: usize) {
    let mut checked = 0;
    for name in commands_of(part).await {
        if always_refused(&name).is_some() {
            assert_refused(&name).await;
            continue;
        }
        let run = run_ok(&name).await;
        if READS.contains(&name.as_str()) {
            assert!(
                run.business.is_empty() && run.events == 0 && run.outbox == 0,
                "{name} is listed as a read but wrote"
            );
            continue;
        }
        if INFRA_RUNS.contains(&name.as_str()) || NEEDS_A_ROOM.contains(&name.as_str()) {
            assert!(
                run.business.is_empty() && run.events == 0 && run.outbox == 0,
                "{name} is listed as an infrastructure run but changed {:?} or wrote events",
                run.business
            );
            continue;
        }
        assert!(
            !run.business.is_empty() || run.events > 0,
            "{name}: the fixture wrote nothing, so a fault proves nothing"
        );
        assert!(
            run.business.is_empty() || run.events > 0,
            "K1 broken: {name} changed {:?} without an event",
            run.business
        );
        // Every event, `changeset.approve` included: an approval applies
        // all its ops or none (audit delta 2026-12-13, item 1).
        for at in 1..=run.events {
            let metering = METERING.contains(&run.names[at - 1].as_str());
            assert_atomic(&name, "event_log", at, None, metering).await;
        }
        for at in 1..=run.outbox {
            assert_atomic(&name, "outbox", at, None, false).await;
        }
        if KEEPS_FILES.iter().any(|(keeps, _)| *keeps == name) {
            for only in &run.names {
                let metering = METERING.contains(&only.as_str());
                assert_atomic(&name, "event_log", 1, Some(only), metering).await;
            }
        }
        checked += 1;
    }
    assert!(checked > 0);
}
in_parts!(
    k1_f3_every_command_is_completely_and_atomically_audited,
    super::audited
);

/// D2: a command that needs approval, run so that it takes effect, leaves what
/// the kernel looks for to know the approval ran (`proposal/decide.rs`,
/// `RAN_BY`): an event with that run's cause that is not the proposal store's
/// own. A command that only reads changes nothing and writes no row. A repeat
/// or a refusal that changes nothing is not held to this.
async fn approved_runs_leave_their_mark(part: usize) {
    for name in commands_of(part).await {
        if always_refused(&name).is_some() {
            assert_refused(&name).await;
            continue;
        }
        let w = world().await;
        let owner = caller(&w, &name);
        let command = w.state.commands.authorize(&owner, &name);
        let reads = command.unwrap_or_else(|e| panic!("{name}: {e}")).reads();
        if reads {
            let run = run_ok(&name).await;
            assert!(
                run.business.is_empty() && run.events == 0 && run.outbox == 0,
                "{name} says it only reads, and wrote"
            );
            continue;
        }
        if w.state.commands.autonomy(&name) != Some(karb_core::command::Autonomy::Ask) {
            continue;
        }
        if always_refused(&name).is_some() {
            assert_refused(&name).await;
            continue;
        }
        let input = prepare(&w, &name).await;
        let cause = format!("approval:{name}");
        let ctx = Ctx {
            cause: Some(cause.clone()),
            ..caller(&w, &name)
        };
        let out = w.state.commands.run(&ctx, &name, input).await;
        assert!(out.is_ok(), "{name}: the fixture must succeed: {out:?}");
        let marks: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM event_log WHERE cause = ? AND entity_type != 'proposal'",
        )
        .bind(&cause)
        .fetch_one(&w.state.pool)
        .await
        .unwrap();
        assert!(
            marks > 0,
            "{name} needs approval and ran, with no event under that run's cause"
        );
    }
}
in_parts!(
    every_approved_run_leaves_its_mark,
    super::approved_runs_leave_their_mark
);

/// Commands whose events do not carry the caller's cause. The engine cannot
/// prove such a command ran once, so none of these may be offered to an agent.
const KNOWN_CAUSE_GAPS: [&str; 0] = [];

/// Commands whose fixture changes no table the probe classes as business
/// data, so the cause property has nothing to check. Not all of them are read
/// only: two change tables classed as infrastructure (see their entries).
/// Adding a command here is a reviewed act: it exempts that command from
/// `k1_every_change_carries_the_callers_cause`.
const CAUSE_NOT_APPLICABLE: &[&str] = &[
    // Only notes in the log that a lent tool is due: it changes no record.
    #[cfg(feature = "toolshed")]
    "loan.remind",
    // The rent module's views and its preview of a month: they write nothing.
    #[cfg(feature = "charges")]
    "charges.expense.list",
    #[cfg(feature = "charges")]
    "charges.leases.ending",
    #[cfg(feature = "charges")]
    "charges.month.preview",
    #[cfg(feature = "charges")]
    "charges.month.view",
    #[cfg(feature = "charges")]
    "charges.unit.account",
    // The conversations module's two views: they write nothing (in READS).
    #[cfg(feature = "channels")]
    "channels.threads",
    #[cfg(feature = "channels")]
    "channels.thread",
    "crm.notice.clients",
    "crm.notice.preview",
    "crm.notice.result",
    // A list of what was sent to a channel: read only.
    #[cfg(feature = "content")]
    "content.publication.list",
    // One week of the plan: read only.
    #[cfg(feature = "content")]
    "content.plan.week",
    // The generated reads for agents (`x-agent` fields). Each is read only
    // and writes its audit event (field names, no values) and nothing else.
    #[cfg(feature = "leads")]
    "lead.read",
    #[cfg(feature = "leads")]
    "lead.find",
    #[cfg(feature = "channels")]
    "channels_thread.read",
    #[cfg(feature = "channels")]
    "channels_thread.find",
    #[cfg(feature = "channels")]
    "channels_message.read",
    #[cfg(feature = "channels")]
    "channels_message.find",
    #[cfg(feature = "shop")]
    "shop_product.read",
    #[cfg(feature = "shop")]
    "shop_product.find",
    // The CRM's reads of its own side tables: they write nothing at all.
    "crm.payments",
    "crm.stage_history",
    // Read only; writes nothing (also in `READS`).
    #[cfg(feature = "shop")]
    "shop_order.waiting",
    "crm.contact.closed",
    // Read only; writes its audit event and nothing else.
    "engine.approval.list",
    // Read only; writes its audit event and nothing else.
    "knowledge.search",
    // The shop's three reads exist only in a build with the `shop` feature
    // (CI also runs this test without it). Each is read only and writes its
    // audit event and nothing else: the store's public catalogue, one
    // published product, and a check of attribute values against the
    // category's set.
    #[cfg(feature = "shop")]
    "shop.catalogue",
    #[cfg(feature = "shop")]
    "shop.product",
    #[cfg(feature = "shop")]
    "shop.product.check",
    // The appointments reads exist only in a build with the `appointments`
    // feature. Each is read only and writes nothing: free times, and one
    // day's schedule.
    #[cfg(feature = "appointments")]
    "appointment.day",
    #[cfg(feature = "appointments")]
    "appointment.upcoming",
    #[cfg(feature = "appointments")]
    "appointment.find_slots",
    #[cfg(feature = "appointments")]
    "appointment.hours.get",
    // Read only on a snapshot; writes nothing (listed in READS).
    // Read only; writes nothing (listed in READS).
    "crm.first_contact.prepare",
    "crm.offer.preview",
    "crm.offer.list",
    "crm.offer.states",
    // Read only on a snapshot; writes nothing (listed in READS).
    "crm.outreach.check",
    // Read only; writes nothing (listed in READS).
    #[cfg(feature = "leads")]
    "lead.followup.check",
    // Not read only: requeues an outbox row, a table classed as infrastructure
    // (INFRASTRUCTURE), so the probe cannot see it. The cause is unchecked.
    "outbox.retry",
    // Not read only: inserts a notify_link_codes row, classed as infrastructure,
    // so the probe cannot see it. The cause is unchecked.
    "notify.link_code",
    // Read only on a snapshot; writes nothing (listed in READS).
    "job.list",
    // Read only; writes nothing (listed in READS).
    "engine.workflow.list",
    "document.history",
    "document.get",
    #[cfg(feature = "mcp")]
    "mcp.key.list",
    // Not read only: sets a flag in job_state, classed as infrastructure, and
    // appends its event, so the probe sees no business change.
    "job.pause",
    // Not read only: queues the owner's notice (outbox, infrastructure) and
    // appends its event, so the probe sees no business change.
    "inbox.notice",
    // Cancels or flags a job_once row (infrastructure) and appends its event.
    "job.stop",
    // Queues the owner's morning brief (outbox, infrastructure) and appends
    // its event, so the probe sees no business change.
    "brief.send",
    // Delivers outbox rows (infrastructure) and writes no event (#702).
    "outbox.send",
    // Settles what became of sent outbox rows (infrastructure), no event.
    "outbox.delivery",
    // Marks an accepted provider event done or failed (infrastructure) and writes no event (F2c).
    "inbound.process",
    // Writes only unlogged tables, what the poller saw; no event.
    "fleet.report.keep",
    // Moves a bookmark and schedules run-once jobs (both infrastructure),
    // with each job's own event.
    "subscription.scan",
    // Writes nothing (listed in READS).
    "users.list",
    // Writes nothing yet (listed in READS).
    "colleagues.end_turns",
];

/// K1 companion: a command that changes business data writes at least one
/// event carrying the caller's cause. The engine's exactly-once check
/// (`engine:<run_id>:<step_no>`) depends on it.
async fn carried(part: usize) {
    let (mut checked, mut skipped) = (0, BTreeSet::new());
    let names = commands_of(part).await;
    for name in names.clone() {
        // One that never writes has no cause to carry; `audited` holds it to that.
        if KNOWN_CAUSE_GAPS.contains(&name.as_str()) || always_refused(&name).is_some() {
            continue;
        }
        match carries_cause(&name).await {
            Some(true) => checked += 1,
            Some(false) => {
                panic!("{name} changed business data but no event carries the caller's cause")
            }
            None => {
                skipped.insert(name);
            }
        }
    }
    let listed: BTreeSet<String> = CAUSE_NOT_APPLICABLE
        .iter()
        .chain(NEEDS_A_ROOM)
        .map(|n| (*n).to_owned())
        .filter(|n| names.contains(n))
        .collect();
    let unlisted: Vec<_> = skipped.difference(&listed).collect();
    let stale: Vec<_> = listed.difference(&skipped).collect();
    assert!(
        unlisted.is_empty() && stale.is_empty(),
        "cause probe skips must equal CAUSE_NOT_APPLICABLE: changed no business table but \
         not listed: {unlisted:?}; listed but not skipped: {stale:?}"
    );
    eprintln!("cause probe: {checked} checked, {} skipped", skipped.len());
    assert!(checked > 0);
}
in_parts!(k1_every_change_carries_the_callers_cause, super::carried);

/// A site that is let go leaves nothing behind. Its messenger stands in every
/// module's `Db`, so it is gone only when they are.
#[tokio::test]
async fn a_dropped_site_is_gone() {
    let w = world().await;
    let kept = std::sync::Arc::downgrade(&w.messenger);
    drop(w);
    // A job of the site may still be ending.
    for _ in 0..100 {
        if kept.upgrade().is_none() {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    panic!("something still holds the site");
}

/// A listed name that no command has any more is stale too: no part meets it.
#[tokio::test]
async fn the_commands_without_a_cause_to_check_exist() {
    let names = command_names().await;
    for listed in CAUSE_NOT_APPLICABLE.iter().chain(NEEDS_A_ROOM) {
        assert!(names.iter().any(|n| n == listed), "{listed} is no command");
    }
}

/// The gap list cannot go stale: each listed command still fails the property.
#[tokio::test]
async fn known_cause_gaps_are_still_gaps() {
    for name in KNOWN_CAUSE_GAPS {
        assert_eq!(
            carries_cause(name).await,
            Some(false),
            "{name} now carries the cause (or changes nothing): remove it from KNOWN_CAUSE_GAPS"
        );
    }
}

/// Document versions are business data covered by their owner's event: a
/// page save and a theme save each change `document_version` and append an
/// event, and the fault injection of `k1_f3_...` reaches them (both commands
/// are in the registry).
#[tokio::test]
async fn k1_document_versions_are_written_under_the_owners_event() {
    for t in UNDER_OWNER_EVENT {
        assert!(is_business(t), "{t} must be business data for K1 to see it");
    }
    for name in [
        "page.update",
        "page.change",
        "settings.update",
        "document.revert",
    ] {
        let run = run_ok(name).await;
        assert!(
            run.business.contains("document_version"),
            "{name} wrote no version: {:?}",
            run.business
        );
        assert!(run.events >= 1, "{name} wrote no event");
    }
}

/// The fault switch itself works: armed, it fails a write that otherwise
/// succeeds (guards against a vacuous K1 test).
#[tokio::test]
async fn k1_fault_injection_bites() {
    let w = world().await;
    arm(&w.state.pool, "event_log", 1).await;
    let r = w
        .state
        .commands
        .run(&w.owner, "post.create", json!({"data": sample("post", 9)}))
        .await;
    assert!(r.is_err(), "{r:?}");
    arm(&w.state.pool, "event_log", 0).await;
    let r = w
        .state
        .commands
        .run(&w.owner, "post.create", json!({"data": sample("post", 9)}))
        .await;
    assert!(r.is_ok(), "{r:?}");
}

/// The lead path is the one with an effect: its owner message is enqueued
/// in the create transaction, never sent by the command.
#[cfg(feature = "leads")]
#[tokio::test]
async fn k3_lead_effects_go_through_the_outbox() {
    let run = run_ok("lead.intake").await;
    assert_eq!(run.outbox, 1);
    assert!(run.calls.is_empty(), "{:?}", run.calls);
}

/// K3 / F4: commands never call providers.
async fn without_providers(part: usize) {
    let mut leaks = vec![];
    for name in commands_of(part).await {
        if always_refused(&name).is_some() {
            assert_refused(&name).await;
            continue;
        }
        let run = run_ok(&name).await;
        let allowed: Vec<String> = PROVIDER_CALL_ALLOWED
            .iter()
            .filter(|(n, _)| *n == name)
            .map(|(_, c)| (*c).to_owned())
            .collect();
        if run.calls != allowed {
            leaks.push(format!("{name}: {:?}", run.calls));
        }
    }
    assert!(leaks.is_empty(), "commands called providers: {leaks:#?}");
}
in_parts!(
    k3_f4_commands_never_call_providers,
    super::without_providers
);

/// Runs an infrastructure path and returns the tables it changed.
async fn infra_changes<F, Fut>(w: &World, path: F) -> BTreeSet<String>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    let before = snapshot(&w.state.pool).await;
    path().await;
    let after = snapshot(&w.state.pool).await;
    changed_tables(&before, &after)
}

fn assert_infrastructure_only(path: &str, changed: &BTreeSet<String>, expect: &str) {
    let business: Vec<_> = changed.iter().filter(|t| is_business(t)).collect();
    assert!(
        business.is_empty(),
        "K2 broken: {path} changed business state {business:?}"
    );
    assert!(
        !changed.contains("event_log") && !changed.contains("revisions"),
        "{path} wrote the audit trail: {changed:?}"
    );
    assert!(
        changed.contains(expect),
        "{path} did nothing (expected a change in {expect}): {changed:?}"
    );
}

/// K2: sessions (login, logout).
#[tokio::test]
async fn k2_sessions_never_change_business_state() {
    let w = world().await;
    auth::create_user(&w.state.pool, "maryam", "pw-123456", "admin")
        .await
        .unwrap();
    let pool = w.state.pool.clone();
    let changed = infra_changes(&w, || async {
        let token = auth::login(&pool, "maryam", "pw-123456").await.unwrap();
        auth::session_user(&pool, &token).await.unwrap().unwrap();
        let second = auth::login(&pool, "maryam", "pw-123456").await.unwrap();
        auth::logout(&pool, &second).await.unwrap();
    })
    .await;
    assert_infrastructure_only("login/logout", &changed, "sessions");
}

/// K2: a wrong link code counts a miss on the live code and nothing else.
#[tokio::test]
async fn k2_link_code_misses_never_change_business_state() {
    let w = world().await;
    let out = w
        .state
        .commands
        .run(&w.owner, "notify.link_code", json!({}))
        .await
        .unwrap();
    let issued: u32 = out["code"].as_str().unwrap().parse().unwrap();
    let wrong = format!("{:06}", (issued + 1) % 1_000_000);
    w.messenger.inner.inbox.lock().unwrap().push(Update {
        update_id: 1,
        chat_id: "888".into(),
        text: wrong,
        ..Default::default()
    });
    let changed = infra_changes(&w, || async {
        let mut offset = 0;
        let n = notify::poll_links(&w.state.settings, &w.caps, &w.owner, &mut offset)
            .await
            .unwrap();
        assert_eq!(n, 0);
    })
    .await;
    assert_infrastructure_only("link-code miss", &changed, "notify_link_codes");
}

/// K2: outbox delivery, sent and terminally failed, touches only the
/// outbox row (ruling S1-R2).
#[tokio::test]
async fn k2_outbox_delivery_never_changes_business_state() {
    let w = world().await;
    for reject in [false, true] {
        let mut tx = w.state.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
        outbox::enqueue(&mut tx, &w.owner, "bale", "777", "پیام")
            .await
            .unwrap();
        tx.commit().await.unwrap();
        w.messenger.reject.store(reject, Ordering::SeqCst);
        let changed = infra_changes(&w, || async {
            outbox::run_due(&w.state.pool, &w.caps, w.state.clock.as_ref(), 10)
                .await
                .unwrap();
        })
        .await;
        assert_infrastructure_only("outbox delivery", &changed, "outbox");
    }
    let statuses: Vec<String> = sqlx::query_scalar("SELECT status FROM outbox ORDER BY id")
        .fetch_all(&w.state.pool)
        .await
        .unwrap();
    assert_eq!(statuses, ["sent", "failed"]);
}

/// Takes every text and says of each that it arrived.
struct Arrives;

#[async_trait]
impl SmsProvider for Arrives {
    fn id(&self) -> &'static str {
        "arrives"
    }
    async fn send(&self, _: &str, _: &str) -> Result<String, CapabilityError> {
        Ok("a1".into())
    }
    fn report_batch(&self) -> usize {
        20
    }
    async fn reports(&self, ids: &[String]) -> Result<Vec<Report>, CapabilityError> {
        let arrived = |id: &String| Report {
            id: id.clone(),
            state: Delivery::Delivered,
            code: "10".into(),
        };
        Ok(ids.iter().map(arrived).collect())
    }
}

/// K2: a provider's answer about a sent text (`outbox.delivery`).
#[tokio::test]
async fn k2_what_became_of_a_text_never_changes_business_state() {
    let w = world().await;
    let caps = Capabilities::default().with_sms(Arc::new(Arrives));
    let clock = w.state.clock.as_ref();
    let mut tx = w.state.pool.begin_with("BEGIN IMMEDIATE").await.unwrap();
    let id = outbox::enqueue(&mut tx, &w.owner, "sms", "09121234567", "یادآوری")
        .await
        .unwrap();
    tx.commit().await.unwrap();
    outbox::run_due(&w.state.pool, &caps, clock, 10)
        .await
        .unwrap();
    // Taken long enough ago to be asked about.
    sqlx::query("UPDATE outbox SET sent_at = ? WHERE id = ?")
        .bind(to_db(clock.now() - chrono::Duration::hours(2)))
        .bind(&id)
        .execute(&w.state.pool)
        .await
        .unwrap();
    let changed = infra_changes(&w, || async {
        outbox::ask_due(&w.state.pool, &caps, clock).await.unwrap();
    })
    .await;
    assert_infrastructure_only("asking about sent texts", &changed, "outbox");
    let delivery: String = sqlx::query_scalar("SELECT delivery FROM outbox WHERE id = ?")
        .bind(&id)
        .fetch_one(&w.state.pool)
        .await
        .unwrap();
    assert_eq!(delivery, "delivered");
}

/// K2: the readiness heartbeat and the analytics flush.
#[tokio::test]
async fn k2_heartbeat_and_analytics_never_change_business_state() {
    let w = world().await;
    let changed = infra_changes(&w, || async {
        assert!(karb_server::health::write_probe(&w.state).await);
    })
    .await;
    assert_infrastructure_only("write probe", &changed, "heartbeat");

    w.state.analytics.record(
        &Visit {
            is_get: true,
            path: "/".into(),
            referer: None,
            user_agent: Some("Mozilla/5.0".into()),
            host: Some("example.ir".into()),
            ..Visit::default()
        },
        "example.ir",
        "2026-12-08",
    );
    let changed = infra_changes(&w, || async {
        w.state.analytics.flush(&w.state.pool).await.unwrap();
    })
    .await;
    assert_infrastructure_only("analytics flush", &changed, "pageview_daily");

    let now = w.state.clock.now();
    w.state.bazdid.view(
        &karb_visits::bazdid::View {
            path: "/",
            source: None,
            user_agent: Some("Mozilla/5.0 (X11; Linux x86_64) Firefox/130.0"),
            client: "5.6.7.8",
            ip: None,
            private: false,
        },
        now,
    );
    let changed = infra_changes(&w, || async {
        w.state.bazdid.flush(&w.state.pool, now).await.unwrap();
    })
    .await;
    assert_infrastructure_only("bazdid flush", &changed, "visit_session");
}

/// Every entity form shows its fields in a declared order: the server's JSON
/// objects are sorted by key, so without `x-order` the dashboard would show
/// them alphabetically (a FAQ's answer before its question).
#[tokio::test]
async fn every_entity_schema_orders_its_visible_fields() {
    let w = world().await;
    let mut checked = 0;
    for m in w.state.modules.list().as_array().unwrap() {
        for e in m["entities"].as_array().unwrap() {
            let ty = e["type"].as_str().unwrap();
            let props = e["schema"]["properties"].as_object().unwrap();
            let mut visible: Vec<&str> = props
                .iter()
                .filter(|(_, f)| f["x-hidden"] != true)
                .map(|(k, _)| k.as_str())
                .collect();
            if visible.len() < 2 {
                continue;
            }
            let mut order: Vec<&str> = e["schema"]["x-order"]
                .as_array()
                .unwrap_or_else(|| panic!("{ty}: no x-order"))
                .iter()
                .map(|v| v.as_str().unwrap())
                .collect();
            order.sort_unstable();
            visible.sort_unstable();
            assert_eq!(
                order, visible,
                "{ty}: x-order must list every visible field once"
            );
            checked += 1;
        }
    }
    // page, post and faq_item; lead too when the build accepts leads.
    let want = 3 + usize::from(karb_modules::ACCEPTS_LEADS);
    assert!(
        checked >= want,
        "checked {checked} entity forms, want {want}"
    );
}
