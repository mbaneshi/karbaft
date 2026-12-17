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
    /// Why this happened, when it is not the actor's own initiative: e.g.
    /// `changeset:<id>` for an op applied by approving an agent's changeset.
    /// Recorded in `event_log.cause` (H0-3).
    pub cause: Option<String>,
    /// The language of the text this command saves, when it is not the
    /// site's base language: a visitor's submission from a page in another
    /// language. `None` means the base language.
    pub lang: Option<crate::text::Lang>,
}

impl Ctx {
    /// Real clock and UUIDv7 ids.
    pub fn system(actor: Actor) -> Ctx {
        Ctx {
            actor,
            clock: Arc::new(SystemClock),
            ids: Arc::new(UuidV7),
            cause: None,
            lang: None,
        }
    }
}
