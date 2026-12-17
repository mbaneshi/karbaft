//! Owner alerts. The engine decides when to alert; an `AlertSink` decides how
//! the message reaches the owner.

use crate::budget::BudgetScope;
use async_trait::async_trait;
use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq)]
pub enum Alert {
    Budget {
        scope: BudgetScope,
        percent: u8,
    },
    BalanceRunway {
        days: f64,
    },
    BreakerOpen {
        provider: String,
    },
    /// The wallet cannot cover the next model call: the run was stopped.
    WalletShort {
        needed_rial: i64,
        available_rial: i64,
    },
}

#[async_trait]
pub trait AlertSink: Send + Sync {
    /// Whether the alert reached its audience (or was already recorded as
    /// sent). `false` means nobody was told, so a sender that keeps its own
    /// "already sent" mark must clear it and try again later.
    async fn send(&self, a: Alert) -> bool;
}

/// Records every alert so a test can read them back.
#[derive(Default)]
pub struct FakeAlertSink {
    sent: Mutex<Vec<Alert>>,
}

impl FakeAlertSink {
    /// Alerts sent so far, in send order.
    pub fn sent(&self) -> Vec<Alert> {
        self.sent.lock().expect("alert log lock").clone()
    }
}

#[async_trait]
impl AlertSink for FakeAlertSink {
    async fn send(&self, a: Alert) -> bool {
        self.sent.lock().expect("alert log lock").push(a);
        true
    }
}

/// The phase A production sink: every alert becomes a warning in the log.
/// Delivery to the owner arrives in a later phase.
pub struct LogAlertSink;

#[async_trait]
impl AlertSink for LogAlertSink {
    async fn send(&self, a: Alert) -> bool {
        tracing::warn!(alert = ?a, "owner alert");
        true
    }
}
