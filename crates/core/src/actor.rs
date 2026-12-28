//! The actors the code outside the kernel may make. Kept beside `auth` and not
//! in it: nothing here is needed to sign anybody in.

use crate::auth::{Actor, ActorKind};

impl Actor {
    /// The kernel running a declared job: the system actor holding exactly `perms`.
    pub fn job(perms: &[&str]) -> Actor {
        Actor {
            perms: perms.iter().map(|p| (*p).to_owned()).collect(),
            ..Actor::system()
        }
    }

    /// The operator running a command on the server itself: a system actor
    /// (`Caller::Job`) recorded as `sub`, with no permissions until the
    /// command line gives it some.
    pub fn operator(sub: &str) -> Actor {
        Actor {
            sub: sub.to_owned(),
            username: "operator".to_owned(),
            ..Actor::system()
        }
    }

    /// An anonymous public caller holding exactly `perms` (normally
    /// `ModuleRegistry::intake_perms`).
    pub fn visitor(perms: Vec<String>) -> Actor {
        Actor {
            sub: "visitor".to_owned(),
            username: "visitor".to_owned(),
            perms,
            kind: ActorKind::Visitor,
        }
    }
}
