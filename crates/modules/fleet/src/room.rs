//! What the host of a control room gives the module when it builds it. A site
//! with no `[control_room]` gives none: no settings group and no address of
//! the room, while the records and commands stand everywhere.

use crate::{Outbound, Sample, Signer};
use karb_fleet_net::{DemoProbe, FleetHost, Names, Transport};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone)]
pub struct Room {
    /// Looks a customer's domain up.
    pub names: Arc<dyn Names>,
    /// Where an operator's own list of CDNs may lie.
    pub data_dir: PathBuf,
    /// Asks a demo for a page.
    pub probe: Arc<dyn DemoProbe>,
    /// What a sample site of this program writes of itself.
    pub sample: Sample<'static>,
    /// Carries the signed calls to the hosts; none, and nothing is polled.
    pub transport: Option<Arc<dyn Transport>>,
    /// How often every host is asked, and every request looked at.
    pub poll_secs: u64,
    /// The hosts of the config.
    pub hosts: Vec<FleetHost>,
    /// The name an SMS to an owner is signed with, in Persian.
    pub sender: fn() -> String,
    /// The ids of the hosts the room polls: none of them may also check in.
    pub polled: Vec<String>,
    /// A host that has not been heard of for this long is said to be silent.
    pub stale_after_secs: u64,
    /// Whether the site can send an SMS; set when the module's commands are built.
    pub sms_ready: Arc<std::sync::OnceLock<bool>>,
    /// What the check-in remembers between requests.
    pub outbound: Arc<Outbound>,
    /// Signs the commands a check-in is answered with.
    pub signer: Arc<dyn Signer>,
}
