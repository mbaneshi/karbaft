//! The kernel's background jobs and the loops the server spawns around them.

use super::*;

/// Outbox rows one `outbox.send` run takes per channel.
pub(super) const OUTBOX_BATCH: u32 = 20;

/// Delivers due outbox rows every 5 s, in the network lane. Declared only
/// when the site can send on an outbox channel, Bale or SMS (rows wait
/// otherwise). An SMS-only site needs it too: owner alerts go out by SMS
/// since #209.
pub(super) const OUTBOX_JOB: JobDecl = JobDecl {
    name: "outbox.send",
    command: "outbox.send",
    every: Duration::from_secs(5),
    perms: &["outbox:system"],
    lane: Lane::Network,
};

/// Asks every minute what became of the text messages a provider took (each
/// message on its own, slower turn). Declared only with a provider that can
/// tell. In the `heavy` lane: a phone that does not answer must not hold up
/// the outbox.
pub(super) const DELIVERY_JOB: JobDecl = JobDecl {
    name: "outbox.delivery",
    command: "outbox.delivery",
    every: Duration::from_secs(60),
    perms: &["outbox:system"],
    lane: Lane::Heavy,
};

/// Settles or expires payment intents open for more than 15 minutes, every
/// minute. Declared only with a payment provider. Its lane is `heavy`, not
/// `network`: a lane runs one job at a time, and a gateway that hangs must
/// not hold up the outbox (it had a loop of its own before #702).
pub(super) const PAYMENT_JOB: JobDecl = JobDecl {
    name: "payment.reconcile",
    command: "payment.reconcile",
    every: Duration::from_secs(60),
    perms: &["payment:system"],
    lane: Lane::Heavy,
};

/// Releases any wallet hold past its expiry, every hour: the safety net for
/// a hold whose own run-once job used up its attempts (the 60 s loop before
/// #702 retried forever). Declared on every site.
pub(super) const HOLD_SWEEP_JOB: JobDecl = JobDecl {
    name: "wallet.hold.sweep",
    command: "wallet.hold.sweep",
    every: Duration::from_secs(3600),
    perms: &["wallet:system"],
    lane: Lane::Default,
};

/// Ended entitlements switch their module off, and the ones ending soon are
/// announced, once a day. Declared on every site.
pub(super) const ENTITLEMENT_JOB: JobDecl = JobDecl {
    name: "entitlement.expire",
    command: entitlement::EXPIRE_COMMAND,
    every: Duration::from_secs(24 * 3600),
    perms: &[entitlement::SYSTEM_PERMISSION],
    lane: Lane::Default,
};

/// The kernel's own every-N jobs, under the module name `kernel`: the
/// proposal sweep, the inbox notice and the hold sweep on every site, and
/// the jobs for this site's providers.
pub(super) fn kernel_jobs(caps: &Capabilities) -> Vec<(String, JobDecl)> {
    let mut jobs = vec![
        (
            KERNEL.to_owned(),
            JobDecl {
                name: "proposal.sweep",
                command: "proposal.sweep",
                every: Duration::from_secs(600),
                perms: &["proposal:system"],
                lane: Lane::Default,
            },
        ),
        (
            KERNEL.to_owned(),
            JobDecl {
                name: "inbox.notice",
                command: "inbox.notice",
                every: Duration::from_secs(1800),
                perms: &["inbox:system"],
                lane: Lane::Default,
            },
        ),
        (KERNEL.to_owned(), HOLD_SWEEP_JOB),
        (KERNEL.to_owned(), ENTITLEMENT_JOB),
        // The owner's morning brief (`crate::brief`): off until switched on.
        (KERNEL.to_owned(), crate::brief::JOB),
        // The inbox cards of the follow-up rules (`crate::proactive`): each
        // off until switched on.
        (KERNEL.to_owned(), crate::proactive::JOB),
        (
            KERNEL.to_owned(),
            JobDecl {
                name: "subscription.scan",
                command: "subscription.scan",
                every: Duration::from_secs(10),
                perms: &["subscription:system"],
                lane: Lane::Default,
            },
        ),
    ];
    // The task rules (`crate::work_rules`): each off until switched on. A build
    // without the tasks has neither the rules nor their settings.
    #[cfg(feature = "work")]
    jobs.push((KERNEL.to_owned(), crate::work_rules::JOB));
    if caps.has("messenger") || caps.has("sms") {
        jobs.push((KERNEL.to_owned(), OUTBOX_JOB));
    }
    if caps.sms().reporting().next().is_some() {
        jobs.push((KERNEL.to_owned(), DELIVERY_JOB));
    }
    if caps.payments().is_some() {
        jobs.push((KERNEL.to_owned(), PAYMENT_JOB));
    }
    jobs
}

/// The module name kernel jobs are listed under.
pub(super) const KERNEL: &str = "kernel";

/// Makes the queued channel sends one at a time (module content).
#[cfg(feature = "content")]
pub(super) fn spawn_content_delivery(state: &AppState, caps: Capabilities) {
    if !caps.has("messenger") {
        return;
    }
    let state_ = state.clone();
    supervise_on(&state.tasks, "content-delivery", move || {
        let (state, caps) = (state_.clone(), caps.clone());
        async move {
            loop {
                state.maintenance.open().await;
                match crate::content_deliver::deliver_once(&state, &caps).await {
                    Ok(true) => continue,
                    Ok(false) => {}
                    Err(e) => {
                        tracing::warn!(code = e.code(), "content delivery failed; will retry");
                    }
                }
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    });
}

pub(super) const LINK_POLL_EVERY: Duration = Duration::from_secs(3);

/// While a link code is live, polls the bot every 3 s for the code; idle
/// sites make no Bale calls. The offset lives in memory, outside the task,
/// so a restart after a panic (H0-5) does not replay old updates.
pub(super) fn spawn_link_poller(
    tasks: &Arc<TaskBoard>,
    pool: SqlitePool,
    settings: Arc<SettingsStore>,
    caps: Capabilities,
    clock: Arc<dyn Clock>,
    maintenance: Maintenance,
) {
    if !caps.has("messenger") {
        return;
    }
    let offset = Arc::new(AtomicI64::new(0));
    supervise_on(tasks, "bale-link-poller", move || {
        let (pool, settings, caps, clock, offset) = (
            pool.clone(),
            settings.clone(),
            caps.clone(),
            clock.clone(),
            offset.clone(),
        );
        let maintenance = maintenance.clone();
        async move {
            let mut tick = tokio::time::interval(LINK_POLL_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                maintenance.open().await;
                match notify::has_live_code(&pool, clock.as_ref()).await {
                    Ok(false) => continue,
                    Ok(true) => {}
                    Err(e) => {
                        tracing::warn!(error = %e, "link code check failed");
                        continue;
                    }
                }
                let mut at = offset.load(Ordering::SeqCst);
                let polled = notify::poll_links(&settings, &caps, clock.clone(), &mut at).await;
                offset.store(at, Ordering::SeqCst);
                if let Err(e) = polled {
                    tracing::warn!(error = %e, "bale link poll failed; will retry");
                }
            }
        }
    });
}

pub(super) const RETENTION_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// Runs the retention sweep at start-up and then daily (H0-4). Errors are
/// logged and retried at the next tick; a panic restarts it (H0-5).
pub(super) fn spawn_retention_sweep(
    tasks: &Arc<TaskBoard>,
    pool: SqlitePool,
    modules: Arc<ModuleRegistry>,
    clock: Arc<dyn Clock>,
    assistant: karb_engine::Assistant,
    maintenance: Maintenance,
) {
    supervise_on(tasks, "retention-sweep", move || {
        let (pool, modules, clock) = (pool.clone(), modules.clone(), clock.clone());
        let assistant = assistant.clone();
        let maintenance = maintenance.clone();
        async move {
            let mut tick = tokio::time::interval(RETENTION_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                maintenance.open().await;
                // Before the kernel's sweep, whose checkpoint then drops the
                // text this one clears from the write-ahead log too.
                sweep_engine_records(&assistant).await;
                let defs = modules.retained_entities();
                match karb_core::retention::sweep(&pool, &defs, clock.clone()).await {
                    Ok(r) => tracing::info!(
                        purged = r.purged,
                        agent_messages = r.agent_messages,
                        changesets = r.changesets,
                        outbox_bodies = r.outbox_bodies,
                        outbox_recipients = r.outbox_recipients,
                        visit_sessions = r.visit_sessions,
                        end_user_accounts = r.end_users.accounts,
                        end_user_sessions = r.end_users.sessions,
                        end_user_codes = r.end_users.codes,
                        chat_link_codes = r.chat_links.codes,
                        chat_links = r.chat_links.links,
                        user_codes = r.user_codes,
                        run_once_jobs = r.run_once_jobs,
                        "retention sweep"
                    ),
                    Err(e) => tracing::warn!(error = %e, "retention sweep failed; will retry"),
                }
            }
        }
    });
}

/// The engine's part of the retention sweep (#834): cut-off chat turns are
/// ended and the records of old finished runs removed. Logs counts only.
pub async fn sweep_engine_records(assistant: &karb_engine::Assistant) {
    match assistant.sweep().await {
        Ok(s) => tracing::info!(
            runs = s.runs,
            steps = s.steps,
            approvals = s.approvals,
            chats_finished = s.chats_finished,
            chats_failed = s.chats_failed,
            "engine retention sweep"
        ),
        Err(e) => tracing::warn!(error = %e, "engine retention sweep failed; will retry"),
    }
}

pub(super) const ANALYTICS_EVERY: Duration = Duration::from_secs(60);

/// Flushes the page-view buffer to the database every 60 s; a failed flush
/// keeps its counts for the next tick, a panic restarts the task (H0-5).
pub(super) fn spawn_analytics_flush(state: AppState) {
    let tasks = state.tasks.clone();
    supervise_on(&tasks, "analytics-flush", move || {
        let state = state.clone();
        async move {
            let mut tick = tokio::time::interval(ANALYTICS_EVERY);
            tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                state.maintenance.open().await;
                if let Err(e) = state.analytics.flush(&state.pool).await {
                    tracing::warn!(error = %e, "analytics flush failed; will retry");
                }
            }
        }
    });
}

/// Wallet holds taken before each hold had its own expiry job (#702): the
/// expired ones are released now and the others get their job. Runs before
/// the lanes start; a second boot finds nothing to do. A failure is logged
/// and does not stop the boot: the next start tries again.
pub(super) async fn adopt_open_holds(state: &AppState) {
    match wallet::release_expired(&state.pool, state.clock.clone()).await {
        Ok(0) => {}
        Ok(n) => tracing::info!(released = n, "expired wallet holds released"),
        Err(e) => tracing::warn!(error = %e, "releasing expired wallet holds failed"),
    }
    let ctx = Ctx {
        lang: None,
        actor: Actor::system(),
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: Some("wallet.hold_expired".to_owned()),
    };
    match wallet::schedule_open_holds(&state.pool, &ctx).await {
        Ok(0) => {}
        Ok(n) => tracing::info!(scheduled = n, "open wallet holds given their expiry job"),
        Err(e) => tracing::warn!(error = %e, "scheduling open wallet holds failed"),
    }
}

/// The wait after a failed pass or a failed `next_wait`: 5 s in the network
/// lane, as the outbox's every-5-seconds job, a minute in the others.
pub(super) fn jobs_fallback_wait(lane: karb_core::jobs::Lane) -> Duration {
    match lane {
        karb_core::jobs::Lane::Network => Duration::from_secs(5),
        _ => Duration::from_secs(60),
    }
}

/// One dispatcher per lane for module jobs (#628, #702): each runs what is
/// due in its lane, sleeps until the next job of that lane is due, and
/// repeats, so a slow job holds up only its own lane. A failed pass is
/// logged; after it, or when the next due time cannot be read, the task waits
/// [`jobs_fallback_wait`]. A panic restarts the task.
pub(super) fn spawn_jobs(state: &AppState) {
    use karb_core::jobs::Lane;
    for lane in Lane::ALL {
        let jobs = state.jobs.clone();
        let name: &'static str = match lane {
            Lane::Default => "jobs-default",
            Lane::Network => "jobs-network",
            Lane::Heavy => "jobs-heavy",
        };
        let maintenance = state.maintenance.clone();
        supervise_on(&state.tasks, name, move || {
            let (jobs, maintenance) = (jobs.clone(), maintenance.clone());
            async move {
                loop {
                    // Jobs that fall due while the site is closed run after.
                    maintenance.open().await;
                    // After a failed pass, back off: an overdue row would
                    // otherwise make `next_wait_in` answer one second, every
                    // second.
                    let wait = match jobs.run_due_in(lane).await {
                        Ok(_) => jobs
                            .next_wait_in(lane)
                            .await
                            .unwrap_or(jobs_fallback_wait(lane)),
                        Err(e) => {
                            tracing::warn!(error = %e, lane = lane.as_str(), "jobs pass failed; will retry");
                            jobs_fallback_wait(lane)
                        }
                    };
                    tokio::time::sleep(wait).await;
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_network_pass_is_retried_after_five_seconds() {
        use karb_core::jobs::Lane;
        assert_eq!(jobs_fallback_wait(Lane::Network), Duration::from_secs(5));
        for lane in [Lane::Default, Lane::Heavy] {
            assert_eq!(jobs_fallback_wait(lane), Duration::from_secs(60));
        }
    }
}
