//! The polling loop: recover, then fetch, record, handle, sleep.
//!
//! Logs carry update ids, counts and error kinds only. A Bale error's text may
//! quote the request URL (which contains the bot token), so it is never logged.

use crate::handler::{UserLimiter, handle, is_allowed, send_kind};
use crate::site::SiteApi;
use crate::store::{Fresh, Store};
use crate::texts;
use ground_core::capability::MessengerSender;
use std::collections::HashSet;
use std::future::Future;
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct PollCfg {
    /// Pause between polls; also the first back-off step.
    pub every: Duration,
    /// Cap of the exponential back-off after a Bale error.
    pub max_backoff: Duration,
    /// Configured site ids (the link pattern's `<site>` part).
    pub sites: Vec<String>,
    /// Accepted messages per user per minute.
    pub per_minute: usize,
    /// Bale user ids the hub answers; empty: everyone. Never logged.
    pub allowed_users: Vec<String>,
}

impl PollCfg {
    pub fn new(sites: Vec<String>) -> PollCfg {
        PollCfg {
            every: Duration::from_secs(3),
            max_backoff: Duration::from_secs(60),
            sites,
            per_minute: 10,
            allowed_users: Vec::new(),
        }
    }
}

/// Runs until SIGTERM or ctrl-c.
pub async fn run(
    store: Store,
    site: Arc<dyn SiteApi>,
    bale: MessengerSender,
    cfg: PollCfg,
) -> anyhow::Result<()> {
    run_until(store, site, bale, cfg, shutdown_signal()).await
}

/// Runs until `shutdown` completes. The update being handled is finished
/// first; the rest of its batch (already recorded `received` and past the
/// offset) is left as is and recovered at the next start: the user is asked
/// to resend, nothing is retried.
pub async fn run_until(
    store: Store,
    site: Arc<dyn SiteApi>,
    bale: MessengerSender,
    cfg: PollCfg,
    shutdown: impl Future<Output = ()>,
) -> anyhow::Result<()> {
    tokio::pin!(shutdown);
    let limiter = UserLimiter::new(cfg.per_minute);

    // One notice per chat, however many of its updates were interrupted.
    let mut told = HashSet::new();
    for row in store.recover_interrupted().await? {
        tracing::warn!(
            update_id = row.update_id,
            "update interrupted, user asked to resend"
        );
        // A stranger (outside the allowlist) gets no notice.
        if !is_allowed(&cfg.allowed_users, &row.from_id) || !told.insert(row.chat_id.clone()) {
            continue;
        }
        if let Err(e) = bale.send(&row.chat_id, texts::RESEND).await {
            tracing::warn!(
                update_id = row.update_id,
                error = send_kind(&e),
                "resend notice not delivered"
            );
        }
    }

    let mut backoff = cfg.every;
    // Set once the shutdown future has completed; it must not be polled again.
    let mut stopping = false;
    loop {
        let offset = store.offset().await?;
        let fetched = tokio::select! {
            _ = &mut shutdown => break,
            r = bale.updates(offset) => r,
        };
        let wait = match fetched {
            Ok(updates) => {
                backoff = cfg.every;
                let recorded = store.set_offset_and_record(&updates).await?;
                for (u, fresh) in recorded {
                    if fresh == Fresh::No {
                        continue;
                    }
                    // Stop between updates: a turn may take up to 120 s, so a
                    // whole batch could outlast systemd's stop timeout.
                    if stopped(shutdown.as_mut()).await {
                        tracing::info!("shutdown requested, rest of batch left for recovery");
                        stopping = true;
                        break;
                    }
                    handle(
                        &store,
                        site.as_ref(),
                        &bale,
                        &limiter,
                        &cfg.sites,
                        &cfg.allowed_users,
                        u,
                    )
                    .await?;
                }
                cfg.every
            }
            Err(e) => {
                tracing::warn!(
                    error = send_kind(&e),
                    backoff_ms = backoff.as_millis() as u64,
                    "bale poll failed"
                );
                let w = backoff;
                backoff = (backoff * 2).min(cfg.max_backoff);
                w
            }
        };
        if stopping || stopped(shutdown.as_mut()).await {
            break;
        }
        tokio::select! {
            _ = &mut shutdown => break,
            _ = tokio::time::sleep(wait) => {}
        }
    }
    tracing::info!("hub stopped");
    Ok(())
}

/// True when the shutdown future is already complete (polled once).
async fn stopped(mut f: std::pin::Pin<&mut impl Future<Output = ()>>) -> bool {
    std::future::poll_fn(|cx| Poll::Ready(f.as_mut().poll(cx).is_ready())).await
}

async fn shutdown_signal() {
    use tokio::signal::unix::{SignalKind, signal};
    let term = signal(SignalKind::terminate());
    match term {
        Ok(mut t) => {
            tokio::select! {
                _ = t.recv() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
        }
        Err(_) => {
            let _ = tokio::signal::ctrl_c().await;
        }
    }
}
