//! Capabilities: what the running binary can provide. Providers sit behind
//! traits; the kernel only ever sees the seam.

use std::collections::BTreeSet;
use std::sync::Arc;

#[cfg(any(test, feature = "contract"))]
pub mod contract;
pub mod sms;

pub use sms::{CapabilityError, FakeSms, SmsProvider, SmsSender, normalize_ir_mobile};

#[derive(Clone, Default)]
pub struct Capabilities {
    /// Name-only capabilities (no provider behind them yet).
    names: BTreeSet<String>,
    sms: Vec<Arc<dyn SmsProvider>>,
}

impl std::fmt::Debug for Capabilities {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Capabilities")
            .field("names", &self.names)
            .field("sms", &self.sms.iter().map(|p| p.id()).collect::<Vec<_>>())
            .finish()
    }
}

impl Capabilities {
    /// Name-only capabilities, for tests and not-yet-built seams. `sms` is
    /// always derived from real providers, never from a name.
    pub fn new<I, S>(names: I) -> Capabilities
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Capabilities {
            names: names
                .into_iter()
                .map(Into::into)
                .filter(|n| n != "sms")
                .collect(),
            sms: Vec::new(),
        }
    }

    /// Add an sms provider; providers are tried in the order added.
    pub fn with_sms(mut self, p: Arc<dyn SmsProvider>) -> Capabilities {
        self.sms.push(p);
        self
    }

    pub fn has(&self, name: &str) -> bool {
        match name {
            "sms" => !self.sms.is_empty(),
            other => self.names.contains(other),
        }
    }

    pub fn sms(&self) -> SmsSender {
        SmsSender::new(self.sms.clone())
    }
}
