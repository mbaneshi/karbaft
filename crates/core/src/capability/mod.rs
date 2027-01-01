//! Capabilities: what the running binary can provide. Providers sit behind
//! traits; the kernel only ever sees the seam.

use std::collections::BTreeSet;
use std::sync::Arc;

pub mod ai;
#[cfg(any(test, feature = "contract"))]
pub mod contract;
pub mod files;
pub mod gate;
pub mod inbound;
pub mod messenger;
pub mod payments;
pub mod redact;
pub mod sms;
pub mod telemetry;

pub use ai::{
    AiProvider, AiRequest, AiResponse, AiSender, AiUsage, FakeAi, Message, Picture, RequestRefused,
    Role, ToolCall, ToolSpec,
};
pub use gate::{AiCall, AiGate, AiGateError, AiMode, AiSettings, PICTURE_UNIT};
pub use inbound::{
    FakeInbound, Headers, Inbound, InboundProvider, Query, Refusal, Reply, SecretSet, SiteLane,
};
pub use messenger::{FakeMessenger, MessengerProvider, MessengerSender, Update};
pub use payments::{
    FakePayments, Inquiry, PaymentError, PaymentEvent, PaymentProvider, PaymentStart, Refund,
    Settlement, Verified,
};
pub use redact::Redactor;
pub use sms::{
    Accepted, CapabilityError, Delivery, FakeSms, Report, SmsNow, SmsProvider, SmsSender,
};

#[derive(Clone, Default)]
pub struct Capabilities {
    /// Name-only capabilities (no provider behind them yet).
    names: BTreeSet<String>,
    sms: Vec<Arc<dyn SmsProvider>>,
    abroad: bool,
    messenger: Vec<Arc<dyn MessengerProvider>>,
    ai: Vec<Arc<dyn AiProvider>>,
    /// At most one: a payment is bound to the provider that issued it.
    payments: Option<Arc<dyn PaymentProvider>>,
    files: Option<Arc<dyn files::SiteFiles>>,
}

impl std::fmt::Debug for Capabilities {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Capabilities")
            .field("names", &self.names)
            .field("sms", &self.sms.iter().map(|p| p.id()).collect::<Vec<_>>())
            .field(
                "messenger",
                &self.messenger.iter().map(|p| p.id()).collect::<Vec<_>>(),
            )
            .field("ai", &self.ai.iter().map(|p| p.id()).collect::<Vec<_>>())
            .field("payments", &self.payments.as_ref().map(|p| p.id()))
            .finish()
    }
}

impl Capabilities {
    /// Name-only capabilities, for tests and not-yet-built seams. `sms`,
    /// `messenger` and `ai` are always derived from real providers, never from a name.
    pub fn new<I, S>(names: I) -> Capabilities
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Capabilities {
            names: names
                .into_iter()
                .map(Into::into)
                .filter(|n| {
                    n != "sms" && n != "messenger" && n != "ai" && n != "payments" && n != "files"
                })
                .collect(),
            sms: Vec::new(),
            abroad: false,
            messenger: Vec::new(),
            ai: Vec::new(),
            payments: None,
            files: None,
        }
    }

    /// Add an sms provider; providers are tried in the order added.
    pub fn with_sms(mut self, p: Arc<dyn SmsProvider>) -> Capabilities {
        self.sms.push(p);
        self
    }

    /// Add a messenger provider; providers are tried in the order added.
    pub fn with_messenger(mut self, p: Arc<dyn MessengerProvider>) -> Capabilities {
        self.messenger.push(p);
        self
    }

    /// Text messages may go to `+` numbers: the site is not Iranian.
    pub fn with_abroad(mut self, abroad: bool) -> Capabilities {
        self.abroad = abroad;
        self
    }

    /// Add an ai provider; providers are tried in the order added.
    pub fn with_ai(mut self, p: Arc<dyn AiProvider>) -> Capabilities {
        self.ai.push(p);
        self
    }

    /// Set the payment provider (replacing any earlier one).
    pub fn with_payments(mut self, p: Arc<dyn PaymentProvider>) -> Capabilities {
        self.payments = Some(p);
        self
    }

    /// The site's files, for a module's command; the server sets them.
    pub fn with_files(mut self, held_by: Arc<dyn files::SiteFiles>) -> Capabilities {
        self.files = Some(held_by);
        self
    }

    pub fn has(&self, name: &str) -> bool {
        match name {
            "sms" => !self.sms.is_empty(),
            "messenger" => !self.messenger.is_empty(),
            "ai" => !self.ai.is_empty(),
            "payments" => self.payments.is_some(),
            "files" => self.files.is_some(),
            other => self.names.contains(other),
        }
    }

    pub fn sms(&self) -> SmsSender {
        SmsSender::new(self.sms.clone()).abroad(self.abroad)
    }

    pub fn messenger(&self) -> MessengerSender {
        MessengerSender::new(self.messenger.clone())
    }

    pub fn ai(&self) -> AiSender {
        AiSender::new(self.ai.clone())
    }

    pub fn files(&self) -> Option<files::Files> {
        let held_by = self.files.clone()?;
        let kept = Vec::new();
        Some(files::Files { held_by, kept })
    }

    pub fn payments(&self) -> Option<Arc<dyn PaymentProvider>> {
        self.payments.clone()
    }
}
