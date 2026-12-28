//! The control room's side of the fleet (#190): a signed transport to each
//! host agent and the poller that stores what they report. Only a site with
//! `[control_room]` in its config runs any of this; the public demo door
//! (`demos`) answers wherever the fleet module is on.

mod checkin;
mod demos;
pub mod domain;
mod jobs;
mod poller;
mod settings;
mod transport;

use karb_core::{auth::Actor, ctx::Ctx};

pub use checkin::{
    COMMAND_TTL_SECS, Outbound, QUEUE_CAP, RATE_PER_MINUTE, READ_VERBS, checkin as checkin_handler,
    routes_with as checkin_routes_with,
};
pub use demos::{
    Answer, CHECK_EVERY_SECS, DemoProbe, HttpProbe, MAX_LINKS, PROBE_BODY_LIMIT, ProbeFailed,
    check_demos, demo_checker, routes as demo_routes,
};
pub(crate) use jobs::public_ipv4;
pub use jobs::{
    BLOCKER_SMS, BLOCKER_ZONE, DNS_NOT_READY, JOB_CAUSE, NO_HOST, OwnerText, REFUSED, Round,
    follow, follow_jobs, provision_blockers,
};
pub use karb_core::config::{ControlRoomConfig, FleetHost};
pub use poller::{MISMATCH, POLLER_TASK, STATUS_PATH, poll_once, poller};
pub use settings::{ControlRoomSettings, OutboundHost, valid_zone};
pub use transport::{
    BODY_LIMIT, HttpTransport, Transport, TransportError, load_signing_key, signed_transport,
};

/// What a background task of the control room does until it is stopped.
pub type Work = std::pin::Pin<Box<dyn Future<Output = ()> + Send>>;

/// The system acting with one permission, for `cause`.
fn system_ctx(state: &crate::app::AppState, perm: &str, cause: &str) -> Ctx {
    let mut actor = Actor::system();
    actor.perms = vec![perm.to_owned()];
    Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: Some(cause.to_owned()),
    }
}
