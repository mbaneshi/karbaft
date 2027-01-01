use crate::auth::Actor;

/// The right to see the site's own state: the overview, the brief and the
/// owner's first steps.
pub const SITE_STATUS: &str = "site:status";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny { reason: String },
}

/// Decides whether an actor holds a `collection:action` permission.
pub trait Policy: Send + Sync {
    fn check(&self, actor: &Actor, permission: &str) -> Decision;
}

/// Role-granted permissions (`*:*`, `group:*`, exact); deny by default.
pub struct RolePolicy;

impl Policy for RolePolicy {
    fn check(&self, actor: &Actor, permission: &str) -> Decision {
        if actor.can(permission) {
            Decision::Allow
        } else {
            Decision::Deny {
                reason: format!("missing permission {permission}"),
            }
        }
    }
}
