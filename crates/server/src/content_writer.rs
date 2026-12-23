//! The content writer's two commands that need what a module cannot reach
//! (#389): the AI setting, the workflow switch, the wallet, the engine and the
//! site's `post`.
//!
//! - `content.draft.start` checks them in that order with the monthly cap and
//!   stores the request; `content.draft.run` then starts the run from it.
//! - `content.post.publish_new` publishes the approved draft on the website.
//!   It sends nothing anywhere. A source is accepted only when it is a
//!   published record that a fixed step of the asking run returned.

use async_trait::async_trait;
use chrono::{Datelike, TimeZone};
use karb_core::auth::Actor;
use karb_core::capability::{AiMode, AiSettings};
use karb_core::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::jalali::{from_jalali, to_jalali};
use karb_core::module::ModuleRegistry;
use karb_core::settings::{SettingsGroup, SettingsStore};
use karb_core::subscription::SubscriptionDecl;
use karb_engine::Workflows;
use karb_modules::content::claims;
use karb_modules::content::draft::{self, Draft};
use karb_modules::content::refusal::{DEFAULT_MONTHLY_DRAFTS, StartRefusal};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::HashSet;
use std::sync::{Arc, OnceLock, Weak};

fn monthly_cap() -> u32 {
    DEFAULT_MONTHLY_DRAFTS
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
pub struct WriterSettings {
    #[serde(default = "monthly_cap")]
    #[schemars(extend("x-label" = "سقف پیش‌نویس در هر ماه"))]
    pub monthly_cap: u32,
}

impl Default for WriterSettings {
    fn default() -> WriterSettings {
        WriterSettings {
            monthly_cap: DEFAULT_MONTHLY_DRAFTS,
        }
    }
}

impl SettingsGroup for WriterSettings {
    const GROUP: &'static str = "content_writer";
    const LABEL: &'static str = "نویسندهٔ محتوا";
    const AUDIT_VALUES: &'static [&'static str] = &["monthly_cap"];
}

/// What the two commands are built from.
pub struct Parts {
    pub pool: SqlitePool,
    pub modules: Arc<ModuleRegistry>,
    pub settings: Arc<SettingsStore>,
    pub workflows: Workflows,
    pub tz: chrono_tz::Tz,
    pub config_prices: Option<karb_core::wallet::PriceList>,
    /// Set by [`bind`] once the registry is finished.
    pub commands: OnceLock<Weak<Commands>>,
    pub starting: tokio::sync::Mutex<()>,
}

pub fn register(commands: &mut Commands, parts: Parts) -> Arc<Parts> {
    let parts = Arc::new(parts);
    commands.register(Start(parts.clone()));
    commands.register(Run(parts.clone()));
    commands.register(PublishNew(parts.clone()));
    parts
}

pub fn bind(parts: &Parts, commands: &Arc<Commands>) {
    let _ = parts.commands.set(Arc::downgrade(commands));
}

fn invalid(path: &str, code: &str, message: &str) -> CommandError {
    CommandError::Invalid(FieldErrors {
        messages: [(path.to_owned(), message.to_owned())].into(),
        codes: [(path.to_owned(), code.to_owned())].into(),
    })
}

fn failed(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

fn unfit() -> CommandError {
    invalid(
        "/",
        "content.draft.subject",
        "این مورد منتشر یا فعال نیست، یا همنام دیگری دارد.",
    )
}

/// What a source or a subject may be: its type and the field that names it.
struct Kind {
    type_: &'static str,
    name: &'static str,
}

const PRODUCT: Kind = Kind {
    type_: "shop_product",
    name: "name",
};
const SERVICE: Kind = Kind {
    type_: "service",
    name: "name",
};

impl Parts {
    /// What a public reader gets of one record: by the type's own public rule
    /// (`rows = "public"`), the fields an agent may read of those a visitor
    /// sees. `None` when there is no such public record.
    ///
    /// Read here and not through `<type>.read`, which records each call: a
    /// filing that fails must leave nothing behind.
    async fn public_record(&self, type_: &str, id: &str) -> Result<Option<Value>, CommandError> {
        let Some(def) = self.modules.entity(type_) else {
            return Ok(None);
        };
        let (Some(rule), Some(public)) = (def.public, def.public_condition(&def.table)) else {
            return Ok(None);
        };
        if !self.modules.is_enabled(&def.module) {
            return Ok(None);
        }
        let sql = format!(
            "SELECT data FROM {table} WHERE id = ? AND {public}",
            table = def.table
        );
        let data: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(failed)?;
        let Some(data) = data else {
            return Ok(None);
        };
        let data: Value = serde_json::from_str(&data).map_err(|e| CommandError::Other(e.into()))?;
        // A reference holds another record's id, whose digits say nothing
        // about this one.
        let fields = def.agent_fields().iter().filter(|f| {
            rule.fields.contains(&f.as_str()) && !def.refs.iter().any(|r| r.field == **f)
        });
        Ok(Some(Value::Object(
            fields
                .filter_map(|f| Some((f.clone(), data.get(f)?.clone())))
                .collect(),
        )))
    }

    fn commands(&self) -> Result<Arc<Commands>, CommandError> {
        self.commands
            .get()
            .and_then(Weak::upgrade)
            .ok_or_else(|| CommandError::Other(anyhow::anyhow!("no command registry")))
    }

    fn content_on(&self) -> Result<(), CommandError> {
        if self.modules.is_enabled("content") {
            Ok(())
        } else {
            Err(CommandError::ModuleDisabled)
        }
    }
}

/// The first moment of the Jalali month `ctx`'s time falls in, as stored.
fn month_start(ctx: &Ctx, tz: chrono_tz::Tz) -> Result<String, CommandError> {
    let today = ctx.clock.now().with_timezone(&tz).date_naive();
    let (year, month, _) = to_jalali(today.year(), today.month(), today.day());
    let first = from_jalali(year, month, 1)
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .and_then(|t| tz.from_local_datetime(&t).earliest())
        .ok_or_else(|| CommandError::Other(anyhow::anyhow!("no start of month")))?;
    Ok(karb_core::clock::to_db(first.to_utc()))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StartInput {
    /// One service or one product.
    #[serde(default)]
    pub service_id: Option<String>,
    #[serde(default)]
    pub product_id: Option<String>,
    /// The owner's own words for the writer.
    #[serde(default)]
    #[schemars(length(max = 500))]
    pub note: String,
}

pub struct Start(pub Arc<Parts>);

#[async_trait]
impl Command for Start {
    const NAME: &'static str = "content.draft.start";
    const DESCRIPTION: &'static str = "Start the writer on a draft post about one published service or product. It spends from the wallet; the draft then waits for approval.";
    const PERMISSION: &'static str = "content:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = StartInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: StartInput) -> Result<Value, CommandError> {
        let p = &self.0;
        p.content_on()?;
        let note = input.note.trim();
        if note.chars().count() > 500 {
            return Err(invalid("/note", "invalid", "یادداشت حداکثر ۵۰۰ نویسه است."));
        }
        let chosen = |id: &Option<String>| {
            id.as_deref()
                .map(str::trim)
                .filter(|i| !i.is_empty())
                .map(str::to_owned)
        };
        let (kind, id, workflow, field) =
            match (chosen(&input.service_id), chosen(&input.product_id)) {
                (Some(id), None) => (&SERVICE, id, "content_post_service", "service_id"),
                (None, Some(id)) => (&PRODUCT, id, "content_post_product", "product_id"),
                _ => {
                    return Err(invalid(
                        "/product_id",
                        "invalid",
                        "یک خدمت یا یک محصول را انتخاب کنید.",
                    ));
                }
            };
        // Held to the end: two presses must not both take the last place.
        let _one = p.starting.lock().await;
        p.admit(ctx, workflow, None).await?;
        let Some(subject) = p.subject(kind, &id).await? else {
            return Err(unfit());
        };
        let mut data = json!({"subject": subject, "note": note});
        data[field] = json!(id);
        let created = p
            .commands()?
            .run(ctx, "draft_request.create", json!({ "data": data }))
            .await?;
        Ok(json!({"id": created["id"]}))
    }
}

impl Parts {
    /// Whether a draft may be made now, refused in this order: AI off,
    /// workflow off, monthly cap, wallet. `upto` counts the month only as far
    /// as one stored request, which holds its place.
    async fn admit(
        &self,
        ctx: &Ctx,
        workflow: &str,
        upto: Option<&str>,
    ) -> Result<(), CommandError> {
        let ai: AiSettings = self
            .settings
            .get_typed()
            .await
            .map_err(CommandError::Other)?;
        if ai.mode == AiMode::Off {
            return Err(StartRefusal::AiOff.into());
        }
        let on = self
            .workflows
            .switches
            .get(workflow)
            .await
            .map_err(CommandError::Other)?
            .is_some_and(|s| s.on);
        if !on {
            return Err(StartRefusal::WorkflowOff.into());
        }
        let cap: WriterSettings = self
            .settings
            .get_typed()
            .await
            .map_err(CommandError::Other)?;
        // Counted in the log, so deleting a request frees no place.
        let used: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM event_log WHERE entity_type = 'draft_request' \
             AND event = 'draft_request.created' AND at >= ?1 \
             AND (?2 IS NULL OR seq <= (SELECT MIN(seq) FROM event_log WHERE \
             entity_type = 'draft_request' AND entity_id = ?2))",
        )
        .bind(month_start(ctx, self.tz)?)
        .bind(upto)
        .fetch_one(&self.pool)
        .await
        .map_err(failed)?;
        let room = i64::from(cap.monthly_cap) + i64::from(upto.is_some());
        if used >= room {
            return Err(StartRefusal::MonthlyCap {
                cap: cap.monthly_cap,
            }
            .into());
        }
        let wallet = karb_core::wallet::status(&self.pool)
            .await
            .map_err(CommandError::Other)?;
        if wallet.mode == "prepaid" {
            let (prices, _) = karb_core::wallet::prices(&self.pool, self.config_prices.as_ref())
                .await
                .map_err(CommandError::Other)?;
            if wallet.available_rial < prices.ai_hold_rial {
                return Err(StartRefusal::WalletShort.into());
            }
        }
        Ok(())
    }

    /// The record's exact name, when it is public and no other of its kind has
    /// it: the run finds the record by name.
    async fn subject(&self, kind: &Kind, id: &str) -> Result<Option<String>, CommandError> {
        let Some(record) = self.public_record(kind.type_, id).await? else {
            return Ok(None);
        };
        let (Some(name), Some(def)) = (record[kind.name].as_str(), self.modules.entity(kind.type_))
        else {
            return Ok(None);
        };
        let sql = format!(
            "SELECT COUNT(*) FROM {} WHERE json_extract(data, '$.{}') = ?",
            def.table, kind.name
        );
        let named: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(name)
            .fetch_one(&self.pool)
            .await
            .map_err(failed)?;
        Ok((named == 1).then(|| name.to_owned()))
    }
}

/// What a subscription gives its command.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunInput {
    pub entity_type: String,
    pub entity_id: String,
    pub event: String,
    pub at: String,
}

/// Starts the writer's run for a stored request, checking again what
/// `content.draft.start` checked: a request made any other way passes the same
/// gates, and a run is started once for each request.
pub struct Run(pub Arc<Parts>);

#[async_trait]
impl Command for Run {
    const NAME: &'static str = "content.draft.run";
    const DESCRIPTION: &'static str = "System only: start the writer for a stored draft request.";
    const PERMISSION: &'static str = RUN_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RunInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: RunInput) -> Result<Value, CommandError> {
        let p = &self.0;
        p.content_on()?;
        let row: Option<(Option<String>, Option<String>)> = sqlx::query_as(
            "SELECT json_extract(data, '$.service_id'), json_extract(data, '$.product_id') \
             FROM content_draft_request WHERE id = ?",
        )
        .bind(&input.entity_id)
        .fetch_optional(&p.pool)
        .await
        .map_err(failed)?;
        let skipped = |why: &str| Ok(json!({"run_id": null, "skipped": why}));
        let (kind, id, workflow) = match row {
            Some((Some(id), None)) => (&SERVICE, id, "content_post_service"),
            Some((None, Some(id))) => (&PRODUCT, id, "content_post_product"),
            _ => return skipped("no_subject"),
        };
        if let Err(refused) = p.admit(ctx, workflow, Some(&input.entity_id)).await {
            return match refused {
                CommandError::Invalid(f) => {
                    skipped(&f.codes.into_values().next().unwrap_or_default())
                }
                other => Err(other),
            };
        }
        let Some(subject) = p.subject(kind, &id).await? else {
            return skipped("content.subject");
        };
        // The run acts for the person who turned the workflow on; this actor
        // only passes the start's own permission.
        let mut engine = ctx.clone();
        engine.actor = Actor::job(&["engine:run"]);
        let run = p
            .commands()?
            .run(
                &engine,
                "engine.run.start",
                json!({"workflow": workflow, "key": input.entity_id,
                       "input": {"request": input.entity_id, "subject": subject}}),
            )
            .await?;
        Ok(json!({"run_id": run["run_id"]}))
    }
}

const RUN_PERMISSION: &str = "content:run";

/// Every stored request is taken to the writer.
pub fn subscription() -> SubscriptionDecl {
    SubscriptionDecl {
        name: "content.draft_request.created",
        event: "draft_request.created",
        command: Run::NAME,
        delay: std::time::Duration::ZERO,
        perms: &[RUN_PERMISSION],
    }
}

/// The run a command runs for, from the cause the engine writes a step's
/// effect under: `engine:<run>:<step>[:for:<owner>]`.
fn run_of(ctx: &Ctx) -> Option<&str> {
    let mut parts = ctx.cause.as_deref()?.strip_prefix("engine:")?.split(':');
    let run = parts.next()?;
    parts.next()?.parse::<i64>().ok()?;
    Some(run)
}

/// Every string under a key `id`, at any depth.
fn ids_in(v: &Value, out: &mut HashSet<String>) {
    match v {
        Value::Object(map) => {
            for (k, v) in map {
                match v {
                    Value::String(s) if k == "id" => {
                        out.insert(s.clone());
                    }
                    _ => ids_in(v, out),
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|v| ids_in(v, out)),
        _ => {}
    }
}

pub struct PublishNew(pub Arc<Parts>);

impl PublishNew {
    /// The ids the run's fixed steps returned: the tool steps before its first
    /// model step.
    async fn returned(&self, run: &str) -> Result<HashSet<String>, CommandError> {
        let outputs: Vec<String> = sqlx::query_scalar(
            "SELECT output FROM engine_step WHERE run_id = ?1 AND kind = 'tool' \
             AND status = 'done' AND output IS NOT NULL AND step_no < COALESCE( \
             (SELECT MIN(step_no) FROM engine_step WHERE run_id = ?1 AND kind = 'model'), \
             9223372036854775807)",
        )
        .bind(run)
        .fetch_all(&self.0.pool)
        .await
        .map_err(failed)?;
        let mut ids = HashSet::new();
        for text in outputs {
            if let Ok(v) = serde_json::from_str(&text) {
                ids_in(&v, &mut ids);
            }
        }
        Ok(ids)
    }

    /// What can be refused without a run: every source is a public record,
    /// every number of the draft is in one of them, and no post has this title
    /// or text. The ids of the sources come back.
    async fn check(&self, draft: &Draft) -> Result<Vec<String>, CommandError> {
        self.0.content_on()?;
        let unknown = || {
            invalid(
                "/sources",
                "content.source_unknown",
                "یکی از منبع‌ها یک مورد منتشرشده و خوانده‌شده نیست.",
            )
        };
        let mut ids = Vec::new();
        let mut records = Vec::new();
        for source in &draft.sources {
            let (type_, id) = draft::source(source).ok_or_else(unknown)?;
            records.push(self.0.public_record(type_, id).await?.ok_or_else(unknown)?);
            ids.push(id.to_owned());
        }
        claims::check_numbers(draft, &records)?;
        let same: Option<i64> = sqlx::query_scalar(
            "SELECT 1 FROM site_post WHERE json_extract(data, '$.title') = ?1 \
             OR json_extract(data, '$.body') = ?2",
        )
        .bind(&draft.title)
        .bind(&draft.body)
        .fetch_optional(&self.0.pool)
        .await
        .map_err(failed)?;
        if same.is_some() {
            return Err(invalid(
                "/title",
                "content.duplicate",
                "نوشته‌ای با همین عنوان هست.",
            ));
        }
        Ok(ids)
    }
}

#[async_trait]
impl Command for PublishNew {
    const NAME: &'static str = "content.post.publish_new";
    const DESCRIPTION: &'static str = "Publish a new post on the website, after the owner approves it. It sends nothing to any channel. Each source is type:id of a published record that this run read.";
    const PERMISSION: &'static str = "content:file";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = Draft;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: Draft) -> Result<Value, CommandError> {
        let draft = draft::check(input)?;
        let ids = self.check(&draft).await?;
        if !ids.is_empty() {
            let returned = match run_of(ctx) {
                Some(run) => self.returned(run).await?,
                None => HashSet::new(),
            };
            if ids.iter().any(|id| !returned.contains(id)) {
                return Err(invalid(
                    "/sources",
                    "content.source_unknown",
                    "یکی از منبع‌ها در این اجرا خوانده نشده است.",
                ));
            }
        }
        let id = ctx.ids.new_id();
        let tail: String = id
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        let slug = format!("p-{}", &tail[tail.len().saturating_sub(12)..]);
        let post = json!({
            "slug": slug,
            "title": draft.title,
            "body": draft.body,
            "published": true,
            "published_at": karb_core::clock::to_db(ctx.clock.now()),
        });
        // Approving this command is what allows the post; the approver needs
        // no permission of the site's own for it.
        let mut as_filer = ctx.clone();
        as_filer.actor.perms.push("post:write".to_owned());
        let out = self
            .0
            .commands()?
            .run(&as_filer, "post.create", json!({ "data": post }))
            .await?;
        Ok(json!({"post_id": out["id"], "slug": slug}))
    }

    async fn dry_run(&self, _ctx: &Ctx, input: Draft) -> Result<Option<Value>, CommandError> {
        let draft = draft::check(input)?;
        self.check(&draft).await?;
        Ok(Some(json!({"before": null, "after": {
            "title": draft.title,
            "body": draft.body,
            "sources": draft.sources,
            "note": draft::CARD_NOTE,
        }})))
    }
}
