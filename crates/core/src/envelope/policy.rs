//! The labels a derived thing takes from its sources, and where a model
//! call on labelled content may go. Pure functions.

use super::types::{Sensitivity, Visibility};
use crate::capability::gate::AiMode;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    pub sensitivity: Sensitivity,
    pub retention_until: Option<DateTime<Utc>>,
    pub visibility: Visibility,
    pub consent: Option<String>,
}

/// The policy of something made from `sources`: never more permissive than
/// any of them. The strictest sensitivity, the earliest end of retention,
/// the most private visibility; a source without consent leaves none.
pub fn inherit(own: Policy, sources: &[Policy]) -> Policy {
    sources.iter().fold(own, |p, s| Policy {
        sensitivity: if s.sensitivity.rank() > p.sensitivity.rank() {
            s.sensitivity
        } else {
            p.sensitivity
        },
        retention_until: match (p.retention_until, s.retention_until) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        },
        visibility: if s.visibility.rank() > p.visibility.rank() {
            s.visibility
        } else {
            p.visibility
        },
        consent: if s.consent.is_none() { None } else { p.consent },
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Deny,
    Local,
    Online,
}

/// Where a model call on content of this sensitivity may go under the
/// site's AI setting. `Personal` and stricter never go online, in any mode.
pub fn ai_route(s: Sensitivity, mode: AiMode, local_available: bool) -> Route {
    let local = if local_available {
        Route::Local
    } else {
        Route::Deny
    };
    match mode {
        AiMode::Off => Route::Deny,
        AiMode::LocalOnly => local,
        AiMode::Online if s.rank() >= Sensitivity::Personal.rank() => local,
        AiMode::Online => Route::Online,
    }
}
