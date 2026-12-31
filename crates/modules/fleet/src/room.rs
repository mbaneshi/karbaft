//! What the host of a control room gives the module when it builds it. A site
//! with no `[control_room]` gives none: no settings group and no address of
//! the room, while the records and commands stand everywhere.

use karb_fleet_net::Names;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone)]
pub struct Room {
    /// Looks a customer's domain up.
    pub names: Arc<dyn Names>,
    /// Where an operator's own list of CDNs may lie.
    pub data_dir: PathBuf,
}
