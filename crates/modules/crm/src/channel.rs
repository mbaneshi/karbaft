//! The outreach channel table: three named channels and what each needs to
//! reach a person. `bale` and `sms` deliver through the kernel outbox;
//! `manual` is the founder writing by hand, so nothing is enqueued.

use crate::{Contact, OutreachChannel};
use karb_core::sdk::{Country, local_mobile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Manual,
    Bale,
    Sms,
}

impl From<OutreachChannel> for Channel {
    fn from(c: OutreachChannel) -> Channel {
        match c {
            OutreachChannel::Manual => Channel::Manual,
            OutreachChannel::Bale => Channel::Bale,
            OutreachChannel::Sms => Channel::Sms,
        }
    }
}

impl Channel {
    pub fn parse(s: &str) -> Option<Channel> {
        match s {
            "manual" => Some(Channel::Manual),
            "bale" => Some(Channel::Bale),
            "sms" => Some(Channel::Sms),
            _ => None,
        }
    }

    /// Reaches someone who never asked to hear from us; gated by settings.
    pub fn cold_contact(self) -> bool {
        matches!(self, Channel::Sms)
    }

    /// The kernel outbox channel, or `None` when nothing is enqueued.
    pub fn outbox_name(self) -> Option<&'static str> {
        match self {
            Channel::Manual => None,
            Channel::Bale => Some("bale"),
            Channel::Sms => Some("sms"),
        }
    }

    /// The outbox recipient (`None` for manual). The error is a refusal
    /// code; no number is ever put into it.
    pub fn recipient_for(self, contact: Option<&Contact>) -> Result<Option<String>, &'static str> {
        self.recipient_in(contact, Country::Ir)
    }

    /// [`Channel::recipient_for`] under the site's country.
    pub fn recipient_in(
        self,
        contact: Option<&Contact>,
        country: Country,
    ) -> Result<Option<String>, &'static str> {
        match self {
            Channel::Manual => Ok(None),
            Channel::Sms => contact
                .and_then(|c| c.phone.as_deref())
                .and_then(|p| local_mobile(p, country))
                .map(Some)
                .ok_or("needs_mobile"),
            Channel::Bale => contact
                .and_then(|c| c.bale_id.as_deref())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| Some(s.to_string()))
                .ok_or("needs_bale_id"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contact(phone: Option<&str>, bale: Option<&str>) -> Contact {
        serde_json::from_value(serde_json::json!({
            "business": "b1", "name": "x",
            "phone": phone, "bale_id": bale,
        }))
        .unwrap()
    }

    #[test]
    fn from_outreach_channel_round_trips() {
        for (oc, ch) in [
            (OutreachChannel::Manual, Channel::Manual),
            (OutreachChannel::Bale, Channel::Bale),
            (OutreachChannel::Sms, Channel::Sms),
        ] {
            let s = serde_json::to_value(oc).unwrap();
            assert_eq!(Channel::parse(s.as_str().unwrap()), Some(ch), "{s}");
            assert_eq!(Channel::from(oc), ch);
        }
    }

    #[test]
    fn parse_known_and_unknown() {
        assert_eq!(Channel::parse("manual"), Some(Channel::Manual));
        assert_eq!(Channel::parse("bale"), Some(Channel::Bale));
        assert_eq!(Channel::parse("sms"), Some(Channel::Sms));
        assert_eq!(Channel::parse("SMS"), None);
        assert_eq!(Channel::parse(""), None);
    }

    #[test]
    fn cold_and_outbox_tables() {
        assert!(Channel::Sms.cold_contact());
        assert!(!Channel::Bale.cold_contact());
        assert!(!Channel::Manual.cold_contact());
        assert_eq!(Channel::Manual.outbox_name(), None);
        assert_eq!(Channel::Bale.outbox_name(), Some("bale"));
        assert_eq!(Channel::Sms.outbox_name(), Some("sms"));
    }

    #[test]
    fn manual_needs_nothing() {
        assert_eq!(Channel::Manual.recipient_for(None), Ok(None));
        let c = contact(None, None);
        assert_eq!(Channel::Manual.recipient_for(Some(&c)), Ok(None));
    }

    #[test]
    fn sms_normalises_mobile_forms() {
        for p in [
            "+989121234567",
            "00989121234567",
            "989121234567",
            "9121234567",
            "09121234567",
            "۰۹۱۲۱۲۳۴۵۶۷",
        ] {
            let c = contact(Some(p), None);
            assert_eq!(
                Channel::Sms.recipient_for(Some(&c)),
                Ok(Some("09121234567".to_string())),
                "{p}"
            );
        }
    }

    #[test]
    fn sms_refuses_landline_malformed_and_missing() {
        for p in [
            Some("07132345678"),
            Some("0912"),
            Some("abc"),
            Some(""),
            None,
        ] {
            let c = contact(p, None);
            assert_eq!(
                Channel::Sms.recipient_for(Some(&c)),
                Err("needs_mobile"),
                "{p:?}"
            );
        }
        assert_eq!(Channel::Sms.recipient_for(None), Err("needs_mobile"));
    }

    #[test]
    fn bale_trims_and_refuses_missing() {
        let c = contact(None, Some("  12345 "));
        assert_eq!(
            Channel::Bale.recipient_for(Some(&c)),
            Ok(Some("12345".to_string()))
        );
        for b in [None, Some(""), Some("   ")] {
            let c = contact(None, b);
            assert_eq!(Channel::Bale.recipient_for(Some(&c)), Err("needs_bale_id"));
        }
        assert_eq!(Channel::Bale.recipient_for(None), Err("needs_bale_id"));
    }
}
