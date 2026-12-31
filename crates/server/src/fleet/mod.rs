//! The control room's side of the fleet (#190): a signed transport to each
//! host agent and the poller that stores what they report. Only a site with
//! `[control_room]` in its config runs any of this; the public demo door
//! (`demos`) answers wherever the fleet module is on.

mod checkin;
mod demos;
mod jobs;
mod poller;
mod settings;

pub use checkin::{
    COMMAND_TTL_SECS, Outbound, QUEUE_CAP, RATE_PER_MINUTE, READ_VERBS, checkin as checkin_handler,
    routes_with as checkin_routes_with,
};
pub use demos::{
    CHECK_EVERY_SECS, MAX_LINKS, check_demos, routes as demo_routes, spawn_demo_checker,
};
pub(crate) use jobs::public_ipv4;
pub use jobs::{
    BLOCKER_SMS, BLOCKER_ZONE, DNS_NOT_READY, JOB_CAUSE, NO_HOST, REFUSED, Round, follow,
    follow_jobs, provision_blockers,
};
pub use karb_core::config::{ControlRoomConfig, FleetHost};
pub use karb_fleet_net::{
    Answer, BODY_LIMIT, DemoProbe, PROBE_BODY_LIMIT, ProbeFailed, Transport, TransportError, domain,
};
pub use karb_provider_fleet_http::{HttpProbe, HttpTransport, load_signing_key};
pub use poller::{MISMATCH, POLLER_TASK, ReportStore, STATUS_PATH, poll_once, spawn_poller};
pub use settings::{ControlRoomSettings, OutboundHost, valid_zone};
