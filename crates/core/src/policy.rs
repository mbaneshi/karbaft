use crate::auth::Actor;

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
