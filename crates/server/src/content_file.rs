//! `content.post.publish_new` (#389): the writer's one filing command. It
//! creates a post published on the website and keeps its short text; it sends
//! nothing anywhere. It lives here because a module writes only its own
//! records and `post` is the site's.
//!
//! A claim may name its source. A source is accepted only when a fixed step of
//! the run that asks returned it; outside a run no source is accepted.

use async_trait::async_trait;
use karb_core::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::module::ModuleRegistry;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::HashSet;
use std::sync::{Arc, OnceLock, Weak};

const MAX_TITLE: usize = 200;
const MAX_BODY: usize = 20_000;
const MAX_CLAIMS: usize = 40;
const MAX_CLAIM: usize = 500;

#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    /// One statement of fact the text makes.
    pub text: String,
    /// The id of the record it rests on, as a fixed step of the run returned
    /// it. Left out: the claim has no source and the card says so.
    #[serde(default)]
    pub source_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PublishInput {
    pub title: String,
    pub body: String,
    /// What a later Bale send starts from.
    #[serde(default)]
    pub short_text: Option<String>,
    #[serde(default)]
    pub claims: Vec<Claim>,
}

pub struct PublishNew {
    pool: SqlitePool,
    modules: Arc<ModuleRegistry>,
    commands: Arc<OnceLock<Weak<Commands>>>,
}

/// Registers the command; [`bind`] gives it the finished registry.
pub fn register(
    commands: &mut Commands,
    pool: SqlitePool,
    modules: Arc<ModuleRegistry>,
) -> Arc<OnceLock<Weak<Commands>>> {
    let slot = Arc::new(OnceLock::new());
    commands.register(PublishNew {
        pool,
        modules,
        commands: slot.clone(),
    });
    slot
}

pub fn bind(slot: &OnceLock<Weak<Commands>>, commands: &Arc<Commands>) {
    let _ = slot.set(Arc::downgrade(commands));
}

fn invalid(path: &str, message: &str) -> CommandError {
    CommandError::Invalid(FieldErrors {
        messages: [(path.to_owned(), message.to_owned())].into(),
        codes: [(path.to_owned(), "invalid".to_owned())].into(),
    })
}

fn failed(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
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
        .fetch_all(&self.pool)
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

    /// Everything but the sources, which only a run can show.
    async fn check(&self, input: &PublishInput) -> Result<(), CommandError> {
        if !self.modules.is_enabled("content") {
            return Err(invalid("/title", "بخش محتوا خاموش است."));
        }
        let on: Option<Option<bool>> = sqlx::query_scalar(
            "SELECT json_extract(value, '$.enabled') FROM settings WHERE \"group\" = 'content_writer'",
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(failed)?;
        if on.flatten() != Some(true) {
            return Err(invalid(
                "/title",
                "نویسندهٔ محتوا خاموش است؛ از تنظیمات روشنش کنید.",
            ));
        }
        let within = |t: &str, max: usize| !t.trim().is_empty() && t.trim().chars().count() <= max;
        if !within(&input.title, MAX_TITLE) {
            return Err(invalid("/title", "عنوان باید ۱ تا ۲۰۰ نویسه باشد."));
        }
        if !within(&input.body, MAX_BODY) {
            return Err(invalid("/body", "متن باید ۱ تا ۲۰۰۰۰ نویسه باشد."));
        }
        if let Some(short) = &input.short_text
            && !within(short, karb_modules::content::MAX_SHORT_TEXT)
        {
            return Err(invalid(
                "/short_text",
                "متن کوتاه باید ۱ تا ۱۰۰۰ نویسه باشد.",
            ));
        }
        if input.claims.len() > MAX_CLAIMS
            || input.claims.iter().any(|c| !within(&c.text, MAX_CLAIM))
        {
            return Err(invalid(
                "/claims",
                "حداکثر ۴۰ ادعا، هر کدام ۱ تا ۵۰۰ نویسه.",
            ));
        }
        Ok(())
    }

    async fn check_sources(&self, ctx: &Ctx, input: &PublishInput) -> Result<(), CommandError> {
        let named: Vec<&str> = input
            .claims
            .iter()
            .filter_map(|c| c.source_id.as_deref())
            .collect();
        if named.is_empty() {
            return Ok(());
        }
        let returned = match run_of(ctx) {
            Some(run) => self.returned(run).await?,
            None => HashSet::new(),
        };
        if named.iter().any(|id| !returned.contains(*id)) {
            return Err(invalid(
                "/claims",
                "یک ادعا به منبعی اشاره می‌کند که در این اجرا خوانده نشده است.",
            ));
        }
        Ok(())
    }
}

#[async_trait]
impl Command for PublishNew {
    const NAME: &'static str = "content.post.publish_new";
    const DESCRIPTION: &'static str = "Publish a new post on the website, after the owner approves it. It sends nothing to any channel. A claim's source_id must be an id that a fixed step of this run returned; a claim without one is shown to the owner as unsourced.";
    const PERMISSION: &'static str = "content:file";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = PublishInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: PublishInput) -> Result<Value, CommandError> {
        self.check(&input).await?;
        self.check_sources(ctx, &input).await?;
        let commands = self
            .commands
            .get()
            .and_then(Weak::upgrade)
            .ok_or_else(|| CommandError::Other(anyhow::anyhow!("no command registry")))?;
        let id = ctx.ids.new_id();
        let tail: String = id
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_lowercase())
            .collect();
        let slug = format!("p-{}", &tail[tail.len().saturating_sub(12)..]);
        let post = json!({
            "slug": slug,
            "title": input.title.trim(),
            "body": input.body.trim(),
            "published": true,
            "published_at": karb_core::clock::to_db(ctx.clock.now()),
        });
        let out = commands
            .run(ctx, "post.create", json!({ "data": post }))
            .await?;
        let post_id = out["id"].as_str().unwrap_or_default().to_owned();
        if let Some(short) = &input.short_text {
            commands
                .run(
                    ctx,
                    "content.post.note",
                    json!({"post_id": post_id, "short_text": short}),
                )
                .await?;
        }
        Ok(json!({"post_id": post_id, "slug": slug}))
    }

    async fn dry_run(
        &self,
        _ctx: &Ctx,
        input: PublishInput,
    ) -> Result<Option<Value>, CommandError> {
        self.check(&input).await?;
        let (sourced, unsourced): (Vec<&Claim>, Vec<&Claim>) =
            input.claims.iter().partition(|c| c.source_id.is_some());
        Ok(Some(json!({"before": null, "after": {
            "title": input.title.trim(),
            "body": input.body.trim(),
            "short_text": input.short_text.as_deref().map(str::trim),
            "claims_with_source": sourced.iter()
                .map(|c| json!({"text": c.text, "source_id": c.source_id}))
                .collect::<Vec<_>>(),
            "claims_without_source": unsourced.iter().map(|c| &c.text).collect::<Vec<_>>(),
            "note": "روی سایت منتشر می‌شود و به هیچ کانالی فرستاده نمی‌شود.",
        }})))
    }
}
