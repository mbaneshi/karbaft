//! Subscriptions: "when this event is committed, run this command, now or
//! after a delay" (ADR 0049). A subscription is a bookmark on the event log.
//! The scan reads the events after the bookmark and schedules one run-once
//! job per matching event, in the same transaction that moves the bookmark,
//! so a restart loses nothing and nothing is scheduled twice.
//!
//! A subscription starts at the log's tip when the scan first sees it: older
//! events do not fire. One that is no longer declared loses its bookmark, so
//! declaring it again starts at the tip again. The command runs as a job
//! holding the declared permissions, with the cause of its run-once job, and
//! must be safe to run twice. Its input is `{entity_type, entity_id, event,
//! at}`: names, an id and a time, never a value of the record.

use crate::clock::to_db;
use crate::command::{Autonomy, Command, CommandError, Commands};
use crate::ctx::Ctx;
use crate::jobs::{self, Lane, Once};
use anyhow::bail;
use async_trait::async_trait;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

mod sqlite;

/// Matching events one subscription takes per scan; the rest wait for the
/// next scan.
const BATCH: i64 = 100;
/// The longest delay a subscription may declare.
const MAX_DELAY_SECS: u64 = 366 * 24 * 3600;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubscriptionDecl {
    /// 1 to 64 of `a-z`, `0-9`, `_`, `.`; unique across the site.
    pub name: &'static str,
    /// The event's name as the log holds it, for example `lead.created`.
    pub event: &'static str,
    /// Run with the input `{entity_type, entity_id, event, at}`.
    pub command: &'static str,
    /// How long after the event the command runs; zero for at once.
    pub delay: Duration,
    /// As `JobDecl::perms`: what the command's run holds, and nothing else.
    pub perms: &'static [&'static str],
}

#[derive(Clone)]
pub struct Subscriptions {
    pool: SqlitePool,
    /// `(declaring module, declaration)`, by name.
    decls: Arc<Vec<(String, SubscriptionDecl)>>,
}

fn well_formed(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.'))
}

impl Subscriptions {
    /// Checks the declarations: names well-formed and unique, an event named,
    /// permissions as a run-once job holds them, a delay of at most 366
    /// days. Touches no table.
    pub fn new(
        pool: SqlitePool,
        mut decls: Vec<(String, SubscriptionDecl)>,
    ) -> anyhow::Result<Subscriptions> {
        let mut names = BTreeSet::new();
        for (_, d) in &decls {
            if !well_formed(d.name) {
                bail!(
                    "subscription name {:?} must be 1 to 64 of a-z, 0-9, _ and .",
                    d.name
                );
            }
            if !names.insert(d.name) {
                bail!("subscription {} is declared twice", d.name);
            }
            // The scan's own bookkeeping events would feed themselves.
            if d.event.is_empty() || d.event.len() > 128 || d.event.starts_with("job_once.") {
                bail!(
                    "subscription {}: event {:?} cannot be subscribed to",
                    d.name,
                    d.event
                );
            }
            // As a run-once job holds them: checked here so a bad list stops
            // the boot, not the first scan that meets an event.
            if !jobs::once::perms_ok(d.perms) {
                bail!(
                    "subscription {}: 1 to 8 permissions of group:action, no wildcard",
                    d.name
                );
            }
            if d.delay.as_secs() > MAX_DELAY_SECS {
                bail!("subscription {}: delay must be at most 366 days", d.name);
            }
        }
        decls.sort_by_key(|(_, d)| d.name);
        Ok(Subscriptions {
            pool,
            decls: Arc::new(decls),
        })
    }

    /// A subscription whose command is not registered stops the boot.
    pub fn check(&self, commands: &Commands) -> anyhow::Result<()> {
        for (_, d) in self.decls.iter() {
            if commands.input_schema(d.command).is_none() {
                bail!(
                    "subscription {}: command {} is not registered",
                    d.name,
                    d.command
                );
            }
        }
        Ok(())
    }

    pub fn register_commands(&self, commands: &mut Commands) {
        commands.register(Scan { subs: self.clone() });
    }

    /// One pass over every subscription, in one transaction; returns how many
    /// jobs it scheduled. A pass that fails leaves nothing behind and is run
    /// again by the next one.
    pub async fn scan(&self, ctx: &Ctx) -> anyhow::Result<u32> {
        let mut scheduled = 0;
        let mut tx = crate::db::begin_write_in(&self.pool).await?;
        let tip = sqlite::tip_in(&mut tx).await?;
        let stored = sqlite::bookmarks_in(&mut tx).await?;
        let mut wrote = false;
        // Bookmarks of subscriptions no longer declared go first.
        for (name, _) in &stored {
            if !self.decls.iter().any(|(_, d)| d.name == name) {
                sqlite::forget_in(&mut tx, name).await?;
                wrote = true;
            }
        }
        for (module, d) in self.decls.iter() {
            let Some(after) = stored.iter().find(|(n, _)| n == d.name).map(|(_, s)| *s) else {
                let now = to_db(ctx.clock.now());
                sqlite::start_in(&mut tx, d.name, module, tip, &now).await?;
                wrote = true;
                continue;
            };
            if after >= tip {
                continue;
            }
            let events = sqlite::events_in(&mut tx, d.event, after, tip, BATCH).await?;
            // A full batch stops at its last event; otherwise everything up
            // to the tip has been read.
            let full = i64::try_from(events.len()).unwrap_or(BATCH) >= BATCH;
            let reached = match events.last() {
                Some((seq, ..)) if full => *seq,
                _ => tip,
            };
            let delay = ChronoDuration::from_std(d.delay)?;
            for (seq, entity_type, entity_id, at) in &events {
                let happened = DateTime::parse_from_rfc3339(at)
                    .map_or_else(|_| ctx.clock.now(), |t| t.with_timezone(&Utc));
                let input = json!({ "entity_type": entity_type, "entity_id": entity_id,
                                    "event": d.event, "at": at });
                jobs::at(
                    &mut tx,
                    ctx,
                    module,
                    Once {
                        key: &format!("sub:{}:{seq}", d.name),
                        command: d.command,
                        input: &input,
                        perms: d.perms,
                        at: happened + delay,
                        lane: Lane::Default,
                        attempts: 5,
                    },
                )
                .await?;
                scheduled += 1;
            }
            sqlite::advance_in(&mut tx, d.name, reached).await?;
            wrote = true;
        }
        if wrote {
            tx.commit().await?;
        }
        Ok(scheduled)
    }
}

/// The kernel job behind every subscription.
pub struct Scan {
    subs: Subscriptions,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScanInput {}

#[async_trait]
impl Command for Scan {
    const NAME: &'static str = "subscription.scan";
    const CALLERS: &'static [crate::command::Caller] = crate::command::Caller::JOBS;
    const DESCRIPTION: &'static str = "System only: reads the events committed since the last pass and schedules the command of each subscription that names one of them.";
    const PERMISSION: &'static str = "subscription:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ScanInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: ScanInput) -> Result<Value, CommandError> {
        let scheduled = self.subs.scan(ctx).await?;
        Ok(json!({ "scheduled": scheduled }))
    }
}
