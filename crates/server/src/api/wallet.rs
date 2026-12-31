//! Who may spend from the site's wallet (#59). The wallet itself is read
//! through the kernel's `kernel.wallet*` reads; credit is added by a verified
//! payment or the `karb wallet topup` CLI, and prices are the operator's.

use crate::app::AppState;
use karb_core::{auth::Actor, command::Command, entitlement, policy::Decision};

/// Whether `user` may unlock a feature from the wallet.
pub(crate) fn may_spend(state: &AppState, user: &Actor) -> bool {
    let permission = <entitlement::Purchase as Command>::PERMISSION;
    matches!(state.policy.check(user, permission), Decision::Allow)
}
