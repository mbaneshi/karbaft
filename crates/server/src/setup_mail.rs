//! The owner's setup link by e-mail, for a foreign-lane site: `karb user create-owner
//! --setup-link --email <address>`. The site sends it itself with its own Resend key.
//!
//! The link is written nowhere: it is composed, handed to the provider and dropped, and
//! neither it nor the address goes to a log or an event.

use anyhow::Context as _;
use karb_core::config::Config;
use karb_core::types::phone::Country;
use karb_provider_resend::{Mail, Resend, SendError};
use karb_words::wording;
use sha2::{Digest, Sha256};
use std::time::Duration;

/// A send that can be made: everything that can be wrong is checked before there is a link.
pub struct SetupMail {
    resend: Resend,
    from: String,
    to: String,
    subject: String,
    text: String,
    base: String,
}

pub fn prepare(config: &Config, to: &str) -> anyhow::Result<SetupMail> {
    let block = config
        .resend
        .as_ref()
        .context("--email needs a [resend] block in the site config")?;
    let to = to.trim();
    anyhow::ensure!(
        karb_provider_resend::plausible_address(to),
        "--email is not an e-mail address"
    );
    // The error names the file, never what is in it.
    let key = std::fs::read_to_string(&block.key_file).map_err(|e| {
        anyhow::anyhow!(
            "reading [resend] key_file {}: {}",
            block.key_file.display(),
            e.kind()
        )
    })?;
    let base = block
        .api_base
        .clone()
        .unwrap_or_else(karb_provider_resend::default_api_base);
    let resend = Resend::new(key, base, Duration::from_secs(block.timeout_secs))?;
    // The language of the site's dashboard: its first listed one, else by its country.
    let code = match config.dashboard_languages.as_deref() {
        Some([first, ..]) => first.as_str(),
        _ if config.country == Country::Pt => "pt",
        _ => "en",
    };
    let lang = wording::lang_of(code);
    let site = config.base_url.host_str().unwrap_or_default();
    let word = |key| wording::t(lang, key, |_, _| None).replace("{site}", site);
    Ok(SetupMail {
        resend,
        from: block.from.clone(),
        to: to.to_owned(),
        subject: word("setup_mail_subject"),
        text: word("setup_mail_text"),
        base: config.base_url.as_str().trim_end_matches('/').to_owned(),
    })
}

impl SetupMail {
    /// Sends the link holding `token`, once. The idempotency key goes with the token: a new
    /// link is a new message.
    pub async fn send(&self, token: &str) -> Result<(), SendError> {
        let link = format!("{}/admin/setup?token={token}", self.base);
        let text = self.text.replace("{link}", &link);
        let key: String = Sha256::digest(token.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let mail = Mail {
            from: &self.from,
            to: &self.to,
            subject: &self.subject,
            text: &text,
            html: None,
            reply_to: None,
        };
        self.resend.send(&mail, &key).await.map(|_| ())
    }
}
