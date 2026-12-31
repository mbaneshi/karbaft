//! What the host of a control room gives the module when it builds it. A site
//! with no `[control_room]` gives none: no settings group and no address of
//! the room, while the records and commands stand everywhere.

use crate::Sample;
use karb_fleet_net::{DemoProbe, Names};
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
}
