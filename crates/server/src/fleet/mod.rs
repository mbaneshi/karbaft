//! The control room's side of the fleet (#190): a signed transport to each
//! host agent and the poller that stores what they report. Only a site with
//! `[control_room]` in its config runs any of this; the public demo door
//! is the fleet module's address and answers wherever that module is on.

mod jobs;
mod poller;

pub use jobs::{
    BLOCKER_SMS, BLOCKER_ZONE, DNS_NOT_READY, JOB_CAUSE, NO_HOST, REFUSED, Round, follow,
    follow_jobs, provision_blockers,
};
pub use karb_core::config::{ControlRoomConfig, FleetHost};
pub use karb_fleet_net::{
    Answer, BODY_LIMIT, DemoProbe, PROBE_BODY_LIMIT, ProbeFailed, Transport, TransportError, domain,
};
pub use karb_module_fleet::{CHECK_EVERY_SECS, MAX_LINKS};
pub use karb_module_fleet::{ControlRoomSettings, OutboundHost, valid_zone};
pub use karb_provider_fleet_http::{HttpProbe, HttpTransport, load_signing_key};
pub use poller::{MISMATCH, POLLER_TASK, ReportStore, STATUS_PATH, poll_once, spawn_poller};

/// The control room's signing key as the module sees it: a thing that signs.
/// The file is read at first use; the server has already refused to start on
/// one it cannot read.
pub struct FileSigner {
    path: std::path::PathBuf,
    key: std::sync::OnceLock<karb_fleet_proto::SigningKey>,
}

impl FileSigner {
    pub fn new(path: std::path::PathBuf) -> FileSigner {
        FileSigner {
            path,
            key: Default::default(),
        }
    }
}

impl karb_modules::Signer for FileSigner {
    fn sign(&self, command: karb_fleet_proto::Command) -> Option<karb_fleet_proto::SignedCommand> {
        if self.key.get().is_none() {
            match load_signing_key(&self.path) {
                Ok(key) => drop(self.key.set(key)),
                Err(e) => tracing::warn!(error = %e, "fleet signing key unreadable"),
            }
        }
        Some(self.key.get()?.sign_command(command))
    }
}
