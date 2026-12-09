//! The polling loop: recover, then fetch, record, handle, sleep.
//!
//! Logs carry update ids, counts and error kinds only. A Bale error's text may
//! quote the request URL (which contains the bot token), so it is never logged.

use crate::handler::{UserLimiter, handle, send_kind};
use crate::site::SiteApi;
use crate::store::{Fresh, Store};
use crate::texts;
use ground_core::capability::MessengerSender;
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
}

impl PollCfg {
    pub fn new(sites: Vec<String>) -> PollCfg {
        PollCfg {
            every: Duration::from_secs(3),
            max_backoff: Duration::from_secs(60),
            sites,
            per_minute: 10,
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

/// Runs until `shutdown` completes. The update being handled (and the rest of
/// its batch, already recorded and past the offset) is finished first.
pub async fn run_until(
    store: Store,
    site: Arc<dyn SiteApi>,
    bale: MessengerSender,
    cfg: PollCfg,
    shutdown: impl Future<Output = ()>,
) -> anyhow::Result<()> {
    tokio::pin!(shutdown);
    let limiter = UserLimiter::new(cfg.per_minute);

    for row in store.recover_interrupted().await? {
        tracing::warn!(
            update_id = row.update_id,
            "update interrupted, user asked to resend"
        );
        if let Err(e) = bale.send(&row.chat_id, texts::RESEND).await {
            tracing::warn!(
                update_id = row.update_id,
                error = send_kind(&e),
                "resend notice not delivered"
            );
        }
    }

    let mut backoff = cfg.every;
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
                    if fresh == Fresh::Yes {
                        handle(&store, site.as_ref(), &bale, &limiter, &cfg.sites, u).await?;
                    }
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
        if stopped(shutdown.as_mut()).await {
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
