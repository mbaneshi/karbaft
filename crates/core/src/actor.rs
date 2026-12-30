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

    /// The person typing a command at the server's command line, holding
    /// exactly `rights`, each one spelled out: the exact `*:*` is refused.
    pub fn operator(rights: &[&str]) -> Actor {
        assert!(!rights.contains(&"*:*"), "the operator's rights are listed");
        Actor {
            sub: "operator:cli".to_owned(),
            username: "operator".to_owned(),
            perms: rights.iter().map(|p| (*p).to_owned()).collect(),
            kind: ActorKind::Human,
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
