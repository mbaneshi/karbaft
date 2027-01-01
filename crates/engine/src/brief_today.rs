//! The morning brief as the dashboard home shows it: the same lines
//! `brief.send` sends ([`crate::brief`]), whether or not a channel can carry
//! them, and at most one waiting follow-up card of the proactive rules
//! ([`crate::proactive`]) with its exact text and receiver. Empty while the
//! brief is off. Read-only: nothing is written or sent; the card is decided by
//! the inbox's own calls.
//!
//! One proposal a day: once a person decided a proactive card that day, here
//! or in the inbox, none is offered until the next. The proposal's own row
//! remembers it (`status`, `decided_at`).

use crate::brief::{self, BriefSettings, SendBrief};
use crate::proactive;
use chrono::{DateTime, NaiveDate, NaiveTime, TimeZone, Utc};
use chrono_tz::Tz;
use karb_core::auth::Actor;
use karb_core::changeset::Changesets;
use karb_core::clock::FixedClock;
use karb_core::ctx::Ctx;
use karb_core::ids::IdGen;
use karb_core::inbox::INBOX_LIMIT;
use karb_core::inbox_item::{Call, InboxItem, InboxSource};
use karb_core::module::ModuleRegistry;
use karb_core::notify::NotifySettings;
use karb_core::proposal::Proposals;
use karb_core::settings::SettingsStore;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, OnceLock};

/// The right that reads it.
pub use karb_core::policy::SITE_STATUS;

/// What the brief is read from, handed over by the host once the site is
/// built; the address that reads it is declared before that.
pub type Reader = Arc<OnceLock<Host>>;

pub struct Host {
    pub pool: SqlitePool,
    pub settings: Arc<SettingsStore>,
    pub modules: ModuleRegistry,
    pub proposals: Proposals,
    pub changesets: Changesets,
    pub ids: Arc<dyn IdGen>,
    pub base_url: url::Url,
    pub tz: Tz,
    /// The site has its own Bale bot.
    pub bale: bool,
    /// The site has an SMS provider.
    pub sms: bool,
}

#[derive(Debug, Default, Serialize)]
pub struct Brief {
    pub enabled: bool,
    /// Whether a channel is set that the brief can leave by.
    pub can_leave: bool,
    /// It cannot, although a mobile is set: the site has no SMS provider.
    pub no_provider: bool,
    /// What waits in the inbox sources the reader may read, the proposal included.
    pub waiting: u64,
    pub lines: Vec<BriefLine>,
    /// `sent` or `set_aside`: what was done with today's proposal.
    pub done: Option<&'static str>,
    pub proposal: Option<BriefProposal>,
}

#[derive(Debug, Serialize)]
pub struct BriefLine {
    pub text: String,
    /// The dashboard screen it is about, from the dashboard's root.
    pub path: &'static str,
}

#[derive(Debug, Serialize)]
pub struct BriefProposal {
    pub id: String,
    /// The rule that filed it: `lead`, `booking` or `offer`.
    pub kind: &'static str,
    /// What an approval sends it by; all three rules send SMS.
    pub channel: &'static str,
    /// A lead: days unanswered. A booking: days until it (0 is today).
    pub days: i64,
    /// The exact message an approval sends.
    pub text: String,
    pub name: String,
    pub phone: String,
    /// The outreach rule that would hold it back if approved now.
    pub held: Option<String>,
    pub approve: Call,
    pub reject: Call,
}

impl Host {
    /// The brief as `user` sees it at `now`, the time of their request.
    pub async fn today(&self, user: Actor, now: DateTime<Utc>) -> anyhow::Result<Brief> {
        let settings: BriefSettings = self.settings.get_typed().await?;
        if !settings.enabled {
            return Ok(Brief::default());
        }
        let (bale, sms) = (self.bale, self.sms);
        let notify: NotifySettings = self.settings.get_typed().await?;
        let number = notify
            .sms_phone
            .as_deref()
            .is_some_and(|p| !p.trim().is_empty());
        let to = brief::recipients(&self.pool, notify, bale, sms, now).await?;

        // The inbox's sources, as the brief job counts them.
        let mut sources: Vec<Arc<dyn InboxSource>> = vec![
            Arc::new(self.proposals.clone()),
            Arc::new(self.changesets.clone()),
        ];
        sources.extend(self.modules.inbox_sources());
        let ctx = Ctx {
            lang: None,
            actor: user,
            clock: Arc::new(FixedClock(now)),
            ids: self.ids.clone(),
            cause: None,
        };
        let (lines, waiting) = SendBrief {
            pool: self.pool.clone(),
            settings: self.settings.clone(),
            modules: self.modules.clone(),
            sources,
            base_url: self.base_url.clone(),
            tz: self.tz,
            bale,
            sms,
        }
        .today(&ctx, now)
        .await;
        let lines = lines
            .into_iter()
            .map(|(text, path)| BriefLine {
                text,
                path: path.strip_prefix("admin").unwrap_or(path),
            })
            .collect();

        let can_leave = brief::channel(&to) != "none";
        let done = self.decided_today(now).await?;
        Ok(Brief {
            enabled: true,
            can_leave,
            no_provider: !can_leave && number && !sms,
            waiting,
            lines,
            done,
            proposal: match done {
                Some(_) => None,
                None => self.proposal(&ctx, now).await?,
            },
        })
    }

    /// What a person last did with a proactive card today, by the site's
    /// calendar.
    async fn decided_today(&self, now: DateTime<Utc>) -> anyhow::Result<Option<&'static str>> {
        let midnight = now
            .with_timezone(&self.tz)
            .date_naive()
            .and_time(NaiveTime::MIN);
        let since = self
            .tz
            .from_local_datetime(&midnight)
            .earliest()
            .map_or_else(|| midnight.and_utc(), |t| t.with_timezone(&Utc));
        let approved = self
            .proposals
            .last_decided(proactive::ORIGIN, since)
            .await?;
        Ok(approved.map(|yes| if yes { "sent" } else { "set_aside" }))
    }

    /// The proactive card that runs out first. One whose case has moved on
    /// (its preview is gone) is left to the inbox.
    async fn proposal(
        &self,
        ctx: &Ctx,
        now: DateTime<Utc>,
    ) -> anyhow::Result<Option<BriefProposal>> {
        let item = InboxSource::waiting(&self.proposals, ctx, INBOX_LIMIT)
            .await?
            .into_iter()
            .filter(|i| {
                i.detail["origin"] == proactive::ORIGIN && !i.detail["preview"]["sms"].is_null()
            })
            .min_by(|a, b| a.expires_at.cmp(&b.expires_at));
        let Some(InboxItem {
            id,
            detail,
            approve: Some(approve),
            reject: Some(reject),
            ..
        }) = item
        else {
            return Ok(None);
        };
        let Some(text) = detail["input"]["body"].as_str() else {
            return Ok(None);
        };
        let kind = match detail["command"].as_str() {
            Some("lead.followup.send") => "lead",
            Some("appointment.approve_and_tell") => "booking",
            Some("crm.offer.nudge") => "offer",
            _ => return Ok(None),
        };
        let Receiver { name, phone, days } = self.receiver(kind, &detail, now).await?;
        Ok(Some(BriefProposal {
            id,
            kind,
            channel: "sms",
            days,
            text: text.to_owned(),
            name,
            phone,
            held: detail["preview"]["held"].as_str().map(str::to_owned),
            approve,
            reject,
        }))
    }

    /// The name is the one the command's preview shows; the number and the
    /// date are what the record's own part says of it, by name.
    async fn receiver(
        &self,
        kind: &str,
        detail: &Value,
        now: DateTime<Utc>,
    ) -> anyhow::Result<Receiver> {
        let to = &detail["preview"]["sms"]["to"];
        // A lead's preview names the page too; the others give the name alone.
        let name = to.as_str().or_else(|| to["name"].as_str());
        let input = &detail["input"];
        let (read, narrow) = match kind {
            "lead" => (
                "leads.addressee",
                input["id"].as_str().map(|id| json!({"id": id})),
            ),
            "booking" => (
                "appointments.addressee",
                input["booking"].as_str().map(|id| json!({"id": id})),
            ),
            _ => (
                "crm.addressee",
                input["id"]
                    .as_i64()
                    .map(|id| json!({"id": id, "now": now.to_rfc3339()})),
            ),
        };
        let mut said = Value::Null;
        if let Some(narrow) = narrow {
            let got = self.modules.ask(&self.pool, read, narrow).await;
            let mut got = got
                .map_err(|_| anyhow::anyhow!("whom the {kind} card messages could not be read"))?
                .unwrap_or_default();
            said = got["to"].take();
        }
        let at = said["at"].as_str();
        let days = match kind {
            // Days unanswered.
            "lead" => at
                .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
                .map_or(0, |t| (now - t.with_timezone(&Utc)).num_days()),
            // Days until it.
            "booking" => at
                .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
                .map_or(0, |d| {
                    (d - now.with_timezone(&self.tz).date_naive()).num_days()
                }),
            _ => 0,
        };
        Ok(Receiver {
            name: name.unwrap_or_default().to_owned(),
            phone: said["mobile"].as_str().unwrap_or_default().to_owned(),
            days,
        })
    }
}

/// Whom the card's command would message, and how long its case has been so.
struct Receiver {
    name: String,
    phone: String,
    days: i64,
}
