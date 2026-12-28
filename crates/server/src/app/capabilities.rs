//! The providers and gates a site config gives, read once at start.

use super::*;

/// Providers from the site config: Bale when `[bale]` is present, each
/// `[[sms]]` and then each `[[ai]]` in file order (failover order), then
/// Zibal when `[zibal]` is.
pub fn capabilities(config: &Config) -> anyhow::Result<Capabilities> {
    Ok(capabilities_and_gates(config)?.0)
}

/// [`capabilities`], plus a handle on each smsgate provider for the
/// silent-gateway alarm (`sms_alarm`).
pub fn capabilities_and_gates(
    config: &Config,
) -> anyhow::Result<(Capabilities, Vec<Arc<SmsGate>>)> {
    // A provider may carry the brand's name: the brand is read first.
    crate::brand::install_for(config)?;
    let mut caps = Capabilities::default();
    let mut gates = Vec::new();
    if let Some(b) = &config.bale {
        caps = caps.with_messenger(Arc::new(Bale::new(b.token.clone(), b.api_base.clone())?));
    }
    for s in &config.sms {
        // The secret lives in a file, never in the config; errors name the path only.
        let key = std::fs::read_to_string(&s.key_file).map_err(|e| {
            anyhow::anyhow!(
                "reading [[sms]] key_file {}: {}",
                s.key_file.display(),
                e.kind()
            )
        })?;
        let timeout = Duration::from_secs(s.timeout_secs);
        if s.provider == "smsgate" {
            let d = Limits::default();
            let gate = Arc::new(SmsGate::new(
                s.api_base
                    .clone()
                    .context("[[sms]] smsgate needs api_base")?,
                s.user.clone().context("[[sms]] smsgate needs user")?,
                key,
                Limits {
                    timeout,
                    daily_cap: s.daily_cap.unwrap_or(d.daily_cap),
                    cooldown: s.cooldown_secs.map_or(d.cooldown, Duration::from_secs),
                },
            )?);
            gates.push(gate.clone());
            caps = caps.with_sms(gate);
            continue;
        }
        if s.provider == "mellipayamak" {
            caps = caps.with_sms(Arc::new(MelliPayamak::new(
                s.user.clone().context("[[sms]] mellipayamak needs user")?,
                key,
                s.sender
                    .clone()
                    .context("[[sms]] mellipayamak needs sender (a private line)")?,
                s.api_base
                    .clone()
                    .unwrap_or_else(MelliPayamak::default_api_base),
                Some(timeout),
            )?));
            continue;
        }
        let mut kv = Kavenegar::new(
            key,
            s.api_base
                .clone()
                .unwrap_or_else(Kavenegar::default_api_base),
            s.sender.clone(),
            Some(timeout),
        )?;
        if let Some(t) = &s.template {
            kv = kv.with_template(t.clone());
        }
        caps = caps.with_sms(Arc::new(kv));
    }
    for a in &config.ai {
        caps = caps.with_ai(Arc::new(
            OpenAiCompat::new(
                a.id.clone(),
                a.api_base.clone(),
                a.token.clone(),
                a.model.clone(),
                Duration::from_secs(a.timeout_secs),
            )?
            .local(a.local),
        ));
    }
    let payment_blocks = [
        config.zibal.is_some(),
        config.zarinpal.is_some(),
        config.ifthenpay.is_some(),
        config.stripe.is_some(),
    ];
    anyhow::ensure!(
        payment_blocks.iter().filter(|set| **set).count() <= 1,
        "more than one payment block is set ([zibal], [zarinpal], [ifthenpay], [stripe]): a site has one payment provider"
    );
    // A block that already exists is never refused for its lane (a running site must start again
    // at its next upgrade); it is only said once.
    if config.lane == karb_core::config::Lane::Foreign
        && (config.zibal.is_some() || config.zarinpal.is_some())
    {
        tracing::warn!("a home-market payment gateway block is set on a foreign-lane site");
    }
    if let Some(i) = &config.ifthenpay {
        let key =
            |f: &Option<std::path::PathBuf>, setting: &str| -> anyhow::Result<Option<String>> {
                f.as_ref().map(|p| read_secret(p, setting)).transpose()
            };
        caps = caps.with_payments(Arc::new(Ifthenpay::new(
            karb_provider_ifthenpay::Keys {
                mbway: key(&i.mbway_key_file, "[ifthenpay] mbway_key_file")?,
                multibanco: key(&i.multibanco_key_file, "[ifthenpay] multibanco_key_file")?,
                backoffice: key(&i.backoffice_key_file, "[ifthenpay] backoffice_key_file")?,
                callback: key(&i.callback_key_file, "[ifthenpay] callback_key_file")?,
            },
            i.api_base
                .clone()
                .unwrap_or_else(karb_provider_ifthenpay::default_api_base),
            i.refund_base
                .clone()
                .unwrap_or_else(karb_provider_ifthenpay::default_refund_base),
            Duration::from_secs(i.timeout_secs),
        )?));
    }
    if let Some(st) = &config.stripe {
        caps = caps.with_payments(Arc::new(Stripe::new(
            karb_provider_stripe::Config {
                secret_key: read_secret(&st.secret_key_file, "[stripe] secret_key_file")?,
                webhook_secret: st
                    .webhook_secret_file
                    .as_ref()
                    .map(|p| read_secret(p, "[stripe] webhook_secret_file"))
                    .transpose()?,
                api_version: st.api_version.clone(),
                allow_live: st.allow_live,
            },
            st.api_base
                .clone()
                .unwrap_or_else(karb_provider_stripe::default_api_base),
            Duration::from_secs(st.timeout_secs),
        )?));
    }
    if let Some(z) = &config.zarinpal {
        caps = caps.with_payments(Arc::new(
            Zarinpal::new(
                z.merchant.clone(),
                z.api_base
                    .clone()
                    .unwrap_or_else(karb_provider_zarinpal::default_api_base),
                Duration::from_secs(z.timeout_secs),
            )?
            .named(crate::brand::current().payment_name()),
        ));
    }
    if let Some(z) = &config.zibal {
        caps = caps.with_payments(Arc::new(Zibal::new(
            z.merchant.clone(),
            z.api_base
                .clone()
                .unwrap_or_else(karb_provider_zibal::default_api_base),
            Duration::from_secs(z.timeout_secs),
        )?));
    }
    Ok((caps, gates))
}

/// A secret from its key file, once at start. An error names the setting and the path, never the
/// content; an empty file is refused.
pub(super) fn read_secret(path: &std::path::Path, setting: &str) -> anyhow::Result<String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("reading {setting} {}: {e}", path.display()))?;
    let secret = text.trim().to_owned();
    anyhow::ensure!(!secret.is_empty(), "{setting} {} is empty", path.display());
    Ok(secret)
}

/// A startup warning when the config looks like it sits behind a local
/// reverse proxy (loopback bind) without `trust_proxy`: every visitor would
/// then share the proxy's address, and so one public-form rate limit.
pub fn proxy_warning(config: &Config) -> Option<&'static str> {
    (config.bind.ip().is_loopback() && !config.trust_proxy).then_some(
        "bind is a loopback address but trust_proxy is false: behind a reverse proxy every \
         visitor shares one form rate limit; set trust_proxy = true",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use karb_core::config::BaleConfig;

    fn config(bale: Option<BaleConfig>) -> Config {
        Config {
            bale,
            ..Config::minimal("/tmp/unused")
        }
    }

    #[test]
    fn warns_on_loopback_without_trust_proxy() {
        let mut c = config(None);
        assert!(proxy_warning(&c).is_some());
        c.trust_proxy = true;
        assert!(proxy_warning(&c).is_none());
        c.trust_proxy = false;
        c.bind = "0.0.0.0:8081".parse().unwrap();
        assert!(proxy_warning(&c).is_none());
        c.bind = "[::1]:8081".parse().unwrap();
        assert!(proxy_warning(&c).is_some());
    }

    #[test]
    fn sms_config_gives_the_sms_capability() {
        use karb_core::config::SmsConfig;
        let dir = tempfile::tempdir().unwrap();
        let key_file = dir.path().join("kv.key");
        std::fs::write(&key_file, "SECRETKEY\n").unwrap();
        let mut c = config(None);
        assert!(!capabilities(&c).unwrap().has("sms"));
        c.sms = vec![SmsConfig {
            provider: "kavenegar".into(),
            key_file: key_file.clone(),
            api_base: None,
            sender: None,
            user: None,
            daily_cap: None,
            cooldown_secs: None,
            template: Some("houshkar".into()),
            timeout_secs: 10,
        }];
        let caps = capabilities(&c).unwrap();
        assert!(caps.has("sms"));
        assert!(!format!("{caps:?}").contains("SECRET"));
        c.sms[0].key_file = dir.path().join("missing");
        let e = capabilities(&c).unwrap_err();
        assert!(format!("{e:#}").contains("key_file"));

        // smsgate first, kavenegar second: one gate handle for the alarm
        let gate_key = dir.path().join("sg.key");
        std::fs::write(&gate_key, "SECRETPASS\n").unwrap();
        c.sms[0].key_file = key_file;
        let mut gate = c.sms[0].clone();
        gate.provider = "smsgate".into();
        gate.key_file = gate_key;
        gate.api_base = Some("http://192.0.2.1:8080".parse().unwrap());
        gate.user = Some("u".into());
        c.sms.insert(0, gate);
        let (caps, gates) = capabilities_and_gates(&c).unwrap();
        assert_eq!(gates.len(), 1);
        assert!(!format!("{caps:?} {:?}", gates[0]).contains("SECRET"));
        assert!(format!("{caps:?}").contains("[\"smsgate\", \"kavenegar\"]"));
        // Both can say what became of a message, so the site asks them.
        let asks = |c: &Capabilities| kernel_jobs(c).iter().any(|(_, j)| *j == DELIVERY_JOB);
        assert!(asks(&caps));
        let fake = Arc::new(karb_core::capability::FakeSms::default());
        assert!(!asks(&Capabilities::default().with_sms(fake)));
    }

    #[test]
    fn mellipayamak_joins_failover_in_config_order() {
        use karb_core::config::SmsConfig;
        let dir = tempfile::tempdir().unwrap();
        let kv = dir.path().join("kv.key");
        let mp = dir.path().join("mp.key");
        std::fs::write(&kv, "SECRETKEY\n").unwrap();
        std::fs::write(&mp, "SECRETPASS\n").unwrap();
        let kavenegar = SmsConfig {
            provider: "kavenegar".into(),
            key_file: kv,
            api_base: None,
            sender: None,
            user: None,
            daily_cap: None,
            cooldown_secs: None,
            template: None,
            timeout_secs: 10,
        };
        let mut melli = kavenegar.clone();
        melli.provider = "mellipayamak".into();
        melli.key_file = mp;
        melli.user = Some("u".into());
        melli.sender = Some("5000100".into());
        let mut c = config(None);
        c.sms = vec![kavenegar.clone(), melli.clone()];
        let caps = capabilities(&c).unwrap();
        assert!(!format!("{caps:?}").contains("SECRET"));
        assert!(format!("{caps:?}").contains("[\"kavenegar\", \"mellipayamak\"]"));
        c.sms = vec![melli.clone(), kavenegar];
        let caps = capabilities(&c).unwrap();
        assert!(format!("{caps:?}").contains("[\"mellipayamak\", \"kavenegar\"]"));
        // a private line and a login are both required
        melli.sender = None;
        c.sms = vec![melli.clone()];
        assert!(capabilities(&c).is_err());
        melli.sender = Some("5000100".into());
        melli.user = None;
        c.sms = vec![melli];
        assert!(capabilities(&c).is_err());
    }

    #[test]
    fn bale_config_gives_the_messenger_capability() {
        assert!(!capabilities(&config(None)).unwrap().has("messenger"));
        let caps = capabilities(&config(Some(BaleConfig {
            token: "1:SECRET".into(),
            api_base: "https://tapi.bale.ai/".parse().unwrap(),
        })))
        .unwrap();
        assert!(caps.has("messenger"));
        assert!(!format!("{caps:?}").contains("SECRET"));
    }

    #[test]
    fn zarinpal_config_gives_the_payments_capability_and_excludes_zibal() {
        let mut c = config(None);
        c.zarinpal = Some(karb_core::config::ZarinpalConfig {
            merchant: "m-SECRET".into(),
            api_base: None,
            timeout_secs: 5,
        });
        let caps = capabilities(&c).unwrap();
        assert_eq!(caps.payments().unwrap().id(), "zarinpal");
        assert!(!format!("{caps:?}").contains("SECRET"));
        c.zibal = Some(karb_core::config::ZibalConfig {
            merchant: "m".into(),
            api_base: None,
            timeout_secs: 5,
        });
        assert!(capabilities(&c).is_err());
    }

    #[test]
    fn zibal_config_gives_the_payments_capability() {
        assert!(!capabilities(&config(None)).unwrap().has("payments"));
        let mut c = config(None);
        c.zibal = Some(karb_core::config::ZibalConfig {
            merchant: "m-SECRET".into(),
            api_base: None,
            timeout_secs: 5,
        });
        let caps = capabilities(&c).unwrap();
        assert!(caps.has("payments"));
        assert_eq!(caps.payments().unwrap().id(), "zibal");
        assert!(!format!("{caps:?}").contains("SECRET"));
    }
}
