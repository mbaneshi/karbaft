use crate::auth::Actor;
use crate::clock::{Clock, SystemClock};
use crate::ids::{IdGen, UuidV7};
use std::sync::Arc;

/// Everything a command may touch besides its input: who acts, what time it
/// is, and where new ids come from. No global state.
#[derive(Clone)]
pub struct Ctx {
    pub actor: Actor,
    pub clock: Arc<dyn Clock>,
    pub ids: Arc<dyn IdGen>,
}

impl Ctx {
    /// Real clock and UUIDv7 ids.
    pub fn system(actor: Actor) -> Ctx {
        Ctx {
            actor,
            clock: Arc::new(SystemClock),
            ids: Arc::new(UuidV7),
        }
    }
}
