//! The path to the AI providers: routing by task class, retries for transient
//! failures, and a circuit breaker per provider.

use crate::alert::{Alert, AlertSink};
use crate::config::{Budgets, Routing};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use karb_core::capability::{AiProvider, AiRequest, AiResponse, AiSender, CapabilityError};
use karb_core::clock::Clock;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

/// Backoff before the next attempt; the argument is the failed attempt's
/// number, starting at 1.
pub type Jitter = Arc<dyn Fn(u32) -> Duration + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuardLimits {
    /// Attempts per call (the first try included).
    pub max_attempts: u32,
    /// Consecutive failed attempts that open the breaker.
    pub breaker_failures: u32,
    pub open_for: Duration,
}

impl From<&Budgets> for GuardLimits {
    fn from(b: &Budgets) -> GuardLimits {
        GuardLimits {
            max_attempts: b.max_attempts_per_provider,
            breaker_failures: b.breaker_failures,
            open_for: Duration::from_secs(u64::from(b.breaker_open_minutes) * 60),
        }
    }
}

enum Breaker {
    Closed {
        failures: u32,
    },
    Open {
        until: DateTime<Utc>,
    },
    /// One caller is probing; everyone else fails fast. A probe that never
    /// reports back (its caller was cancelled) goes stale after `open_for`.
    Probing {
        since: DateTime<Utc>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Admit {
    Normal,
    Probe,
}

/// Wraps one provider with retries and a circuit breaker.
pub struct Guarded {
    inner: Arc<dyn AiProvider>,
    clock: Arc<dyn Clock>,
    sink: Arc<dyn AlertSink>,
    jitter: Jitter,
    limits: GuardLimits,
    /// Held only to read or change the state, never across a provider call
    /// or a sleep.
    state: Mutex<Breaker>,
}

impl Guarded {
    pub fn new(
        inner: Arc<dyn AiProvider>,
        clock: Arc<dyn Clock>,
        sink: Arc<dyn AlertSink>,
        jitter: Jitter,
        limits: GuardLimits,
    ) -> Guarded {
        Guarded {
            inner,
            clock,
            sink,
            jitter,
            limits,
            state: Mutex::new(Breaker::Closed { failures: 0 }),
        }
    }

    fn open_until(&self, now: DateTime<Utc>) -> DateTime<Utc> {
        now + chrono::Duration::from_std(self.limits.open_for).unwrap_or(chrono::Duration::MAX)
    }

    fn breaker_open() -> CapabilityError {
        CapabilityError::Unavailable("breaker open".into())
    }

    /// Lets a call through, or says the breaker is open. After `open_for`
    /// exactly one caller becomes the probe.
    async fn admit(&self) -> Result<Admit, CapabilityError> {
        let now = self.clock.now();
        let mut st = self.state.lock().await;
        match *st {
            Breaker::Closed { .. } => Ok(Admit::Normal),
            Breaker::Open { until } if now >= until => {
                *st = Breaker::Probing { since: now };
                Ok(Admit::Probe)
            }
            Breaker::Probing { since } if now >= self.open_until(since) => {
                *st = Breaker::Probing { since: now };
                Ok(Admit::Probe)
            }
            Breaker::Open { .. } | Breaker::Probing { .. } => Err(Self::breaker_open()),
        }
    }

    async fn on_success(&self, admit: Admit) {
        let mut st = self.state.lock().await;
        match (admit, &*st) {
            (Admit::Probe, Breaker::Probing { .. }) | (Admit::Normal, Breaker::Closed { .. }) => {
                *st = Breaker::Closed { failures: 0 };
            }
            // a late success from before the breaker opened proves nothing
            _ => {}
        }
    }

    /// Counts a failed attempt. Returns true when the breaker is still
    /// closed, so the caller may retry.
    async fn on_failure(&self, admit: Admit) -> bool {
        let now = self.clock.now();
        let mut opened = false;
        let still_closed = {
            let mut st = self.state.lock().await;
            match (admit, &*st) {
                (Admit::Probe, Breaker::Probing { .. }) => {
                    *st = Breaker::Open {
                        until: self.open_until(now),
                    };
                    false
                }
                (Admit::Normal, Breaker::Closed { failures }) => {
                    let failures = failures + 1;
                    if failures >= self.limits.breaker_failures {
                        *st = Breaker::Open {
                            until: self.open_until(now),
                        };
                        opened = true;
                        false
                    } else {
                        *st = Breaker::Closed { failures };
                        true
                    }
                }
                (Admit::Normal, _) => false,
                (Admit::Probe, _) => false,
            }
        };
        if opened {
            self.sink
                .send(Alert::BreakerOpen {
                    provider: self.inner.id().to_owned(),
                })
                .await;
        }
        still_closed
    }

    /// A probe that ended in an error which says nothing about the provider's
    /// health: let the next caller probe.
    async fn release_probe(&self) {
        let now = self.clock.now();
        let mut st = self.state.lock().await;
        if matches!(*st, Breaker::Probing { .. }) {
            *st = Breaker::Open { until: now };
        }
    }
}

#[async_trait]
impl AiProvider for Guarded {
    fn id(&self) -> &str {
        self.inner.id()
    }

    fn is_local(&self) -> bool {
        self.inner.is_local()
    }

    async fn complete(&self, req: &AiRequest) -> Result<AiResponse, CapabilityError> {
        let mut attempt = 0;
        loop {
            attempt += 1;
            let admit = self.admit().await?;
            let err = match self.inner.complete(req).await {
                Ok(r) => {
                    self.on_success(admit).await;
                    return Ok(r);
                }
                Err(e) => e,
            };
            let retryable = match err {
                CapabilityError::Unavailable(_) | CapabilityError::Quota => true,
                CapabilityError::Auth => false,
                other => {
                    if admit == Admit::Probe {
                        self.release_probe().await;
                    }
                    return Err(other);
                }
            };
            let still_closed = self.on_failure(admit).await;
            if !retryable || !still_closed || attempt >= self.limits.max_attempts {
                return Err(err);
            }
            tokio::time::sleep((self.jitter)(attempt)).await;
        }
    }
}

/// Picks the providers for a task class on this node, in configured order.
///
/// The guarded providers are built once and shared by every run, so breaker
/// state is shared too; only the ordered chain is chosen per call, from the
/// routing table the caller passes (a run's pinned config).
pub struct Gateway {
    routing: Routing,
    node: String,
    providers: BTreeMap<String, Arc<dyn AiProvider>>,
}

impl Gateway {
    /// `providers` are already wrapped in `Guarded`. A provider id that
    /// routing names but the map lacks is skipped.
    pub fn new(
        routing: Routing,
        node: &str,
        providers: BTreeMap<String, Arc<dyn AiProvider>>,
    ) -> Gateway {
        for (class, nodes) in &routing.classes {
            let Some(ids) = nodes.get(node) else { continue };
            for id in ids.iter().filter(|id| !providers.contains_key(*id)) {
                tracing::warn!(
                    class,
                    node,
                    provider = id,
                    "routed provider not configured; skipped"
                );
            }
        }
        Gateway {
            routing,
            node: node.to_owned(),
            providers,
        }
    }

    /// A sender for `class` routed by the gateway's own (current) routing.
    pub fn sender_for(&self, class: &str) -> Option<AiSender> {
        self.sender_with(&self.routing, class)
    }

    /// A sender for `class` routed by `routing` on this node, over the shared
    /// guarded providers. `None` when the class has no configured provider
    /// here.
    pub fn sender_with(&self, routing: &Routing, class: &str) -> Option<AiSender> {
        let chain: Vec<Arc<dyn AiProvider>> = routing
            .classes
            .get(class)?
            .get(&self.node)?
            .iter()
            .filter_map(|id| self.providers.get(id).cloned())
            .collect();
        (!chain.is_empty()).then(|| AiSender::new(chain))
    }
}
