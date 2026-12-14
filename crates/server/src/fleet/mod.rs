//! The control room's side of the fleet (#190): a signed transport to each
//! host agent and the poller that stores what they report. Only a site with
//! `[control_room]` in its config runs any of this.

mod jobs;
mod poller;
mod settings;
mod transport;

pub use jobs::{JOB_CAUSE, NO_HOST, REFUSED, follow_jobs};
pub use karb_core::config::{ControlRoomConfig, FleetHost};
pub use poller::{MISMATCH, POLLER_TASK, STATUS_PATH, poll_once, spawn_poller};
pub use settings::{ControlRoomSettings, valid_zone};
pub use transport::{BODY_LIMIT, HttpTransport, Transport, TransportError, load_signing_key};
