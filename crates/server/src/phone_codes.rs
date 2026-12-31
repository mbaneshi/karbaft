//! Dashboard sign-in codes (#192): the throttles and the sending around
//! [`karb_core::phone_signin`]. Limits, all in memory like the password
//! sign-in throttles:
//!
//! - per phone: one code per [`RESEND_SECS`], 3 per 15 minutes, 10 a day;
//! - per client address: 10 code requests an hour;
//! - per site: `[auth] sign_in_codes_per_day` codes sent a day;
//! - wrong codes per client address: 20 per 15 minutes.
//!
//! The per-phone and per-address limits count every request, for a known
//! number or not, so a refusal says nothing about accounts. The site cap
//! counts codes that went out, and is checked before the number is looked
//! up. A code goes by SMS and, for a user with a linked Bale chat, by Bale
//! too (either is enough); a verify code goes by SMS only, since it proves
//! the user holds the number. Delivery runs in the background, so a known
//! number answers as fast as an unknown one.

use crate::app::AppState;
use crate::limiter::RateLimiter;
use chrono::{DateTime, Duration, Utc};
use karb_core::auth::Actor;
use karb_core::capability::{MessengerSender, SmsSender};
use karb_core::phone_signin::{self, Purpose, Requested};

/// The dashboard waits this long before offering "send again".
pub const RESEND_SECS: i64 = 60;

pub struct PhoneCodes {
    pub sms: SmsSender,
    pub bale: MessengerSender,
    /// `[control_room]` is configured: `*:*` makes an operator here.
    pub control_room: bool,
    resend: RateLimiter,
    by_phone: RateLimiter,
    by_phone_day: RateLimiter,
    by_ip: RateLimiter,
    site: RateLimiter,
    /// Wrong codes (and operators' wrong passwords) per client address.
    pub wrong_by_ip: RateLimiter,
}

impl PhoneCodes {
    pub fn new(
        sms: SmsSender,
        bale: MessengerSender,
        per_day: u32,
        control_room: bool,
    ) -> PhoneCodes {
        PhoneCodes {
            sms,
            bale,
            control_room,
            resend: RateLimiter::new(1, Duration::seconds(RESEND_SECS), 10_000),
            by_phone: RateLimiter::new(3, Duration::minutes(15), 10_000),
            by_phone_day: RateLimiter::new(10, Duration::days(1), 10_000),
            by_ip: RateLimiter::new(10, Duration::hours(1), 10_000),
            site: RateLimiter::new(per_day as usize, Duration::days(1), 1),
            wrong_by_ip: RateLimiter::new(20, Duration::minutes(15), 10_000),
        }
    }

    /// Whether a code can go out at all (an SMS or Bale provider is set).
    pub fn ready(&self) -> bool {
        self.sms.configured() || self.bale.configured()
    }

    /// How long `client` asking for `phone` must wait, if at all.
    pub fn wait(&self, client: &str, phone: &str, now: DateTime<Utc>) -> Option<Duration> {
        [
            self.resend.retry_after(phone, now),
            self.by_phone.retry_after(phone, now),
            self.by_phone_day.retry_after(phone, now),
            self.by_ip.retry_after(client, now),
            self.site.retry_after("site", now),
        ]
        .into_iter()
        .flatten()
        .max()
    }

    /// Counts a request (known number or not).
    pub fn count_request(&self, client: &str, phone: &str, now: DateTime<Utc>) {
        self.by_ip.record(client, now);
        self.count_sent(phone, now);
    }

    /// Counts a code for `phone` at `at` against the per-phone limits.
    pub fn count_sent(&self, phone: &str, at: DateTime<Utc>) {
        self.resend.record(phone, at);
        self.by_phone.record(phone, at);
        self.by_phone_day.record(phone, at);
    }

    /// Counts a code that goes out against the site's daily cap.
    pub fn count_site(&self, now: DateTime<Utc>) {
        self.site.record("site", now);
    }
}

/// An operator needs a password as well as the code: anyone granted
/// `fleet:accept` (or `fleet:*`) by name, or, on the control room, anyone
/// for whom `fleet:accept` holds (so `*:*` too).
pub fn is_operator(user: &Actor, control_room: bool) -> bool {
    if control_room {
        return user.can("fleet:accept");
    }
    user.perms
        .iter()
        .any(|p| p == "fleet:accept" || p == "fleet:*")
}

/// Sends the code in the background and records how it went.
pub fn deliver(state: &AppState, r: Requested, purpose: Purpose) {
    let state = state.clone();
    tokio::spawn(async move {
        let site = state.live.site().name.clone();
        let text = crate::wording::t(state.live.base(), "owner_code")
            .replace("{code}", &r.code)
            .replace("{site}", &site);
        let now = state.clock.now();
        let pc = &state.phone_codes;
        let mut channels: Vec<&str> = Vec::new();
        if pc.sms.configured() {
            match pc.sms.send_code(&r.phone, &r.code, &text).await {
                Ok(_) => channels.push("sms"),
                // The kind only: a provider message could echo the text.
                Err(e) => tracing::warn!(error = kind(&e), "sign-in code sms failed"),
            }
        }
        if purpose == Purpose::SignIn && pc.bale.configured() {
            let chats = phone_signin::bale_chats(&state.pool, &r.user_id, now)
                .await
                .unwrap_or_default();
            for chat in chats {
                match pc.bale.send(&chat, &text).await {
                    Ok(_) => {
                        channels.push("bale");
                        break;
                    }
                    Err(e) => tracing::warn!(error = kind(&e), "sign-in code bale failed"),
                }
            }
        }
        if let Err(e) = phone_signin::delivered(
            &state.pool,
            Some(&r.user_id),
            &r.phone,
            purpose,
            &channels,
            now,
        )
        .await
        {
            tracing::warn!(error = %e, "recording a sign-in code delivery failed");
        }
    });
}

/// Tells the phone an account had that it now has another one.
pub fn tell_old(state: &AppState, phone: String) {
    let state = state.clone();
    tokio::spawn(async move {
        let site = state.live.site().name.clone();
        let text = crate::wording::t(state.live.base(), "phone_changed").replace("{site}", &site);
        if let Err(e) = state.phone_codes.sms.send(&phone, &text).await {
            tracing::warn!(error = kind(&e), "phone change notice failed");
        }
    });
}

fn kind(e: &karb_core::capability::CapabilityError) -> &'static str {
    use karb_core::capability::CapabilityError as E;
    match e {
        E::InvalidRecipient => "invalid recipient",
        E::Unavailable(_) => "unavailable",
        E::Unknown(_) => "no answer",
        E::Quota => "quota",
        E::Auth => "auth",
        E::Other(_) => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use karb_core::auth::{Actor, ActorKind};

    fn user(perms: &[&str]) -> Actor {
        Actor {
            sub: "u".into(),
            username: "u".into(),
            perms: perms.iter().map(|p| p.to_string()).collect(),
            kind: ActorKind::Human,
        }
    }

    #[test]
    fn operators_are_fleet_holders_or_owners_of_the_control_room() {
        assert!(is_operator(&user(&["fleet:accept"]), false));
        assert!(is_operator(&user(&["fleet:*"]), false));
        assert!(!is_operator(&user(&["*:*"]), false));
        assert!(is_operator(&user(&["*:*"]), true));
        assert!(!is_operator(&user(&["page:*"]), true));
    }
}
