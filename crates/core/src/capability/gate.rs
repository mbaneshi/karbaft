//! The AI gate: the one door for a model call (ADR 0052). In a fixed order
//! it decides by the site's `ai` setting, redacts, holds the wallet, calls
//! with failover, captures, and writes one `ai_invocation` row. No other
//! code holds the wallet for a model call or writes that row.

use super::{AiRequest, AiResponse, AiSender, CapabilityError, Redactor, RequestRefused};
use crate::agent::telemetry::{self, ErrorCategory, InvStatus, Invocation};
use crate::ctx::Ctx;
use crate::settings::{SettingsGroup, SettingsStore};
use crate::wallet::{self, AI_CAPABILITY, HoldId, PriceList, WalletCtx, WalletError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::sync::Arc;
use std::time::Instant;

/// Where a site's model calls may go. `Off`: nowhere. `Online`: any
/// configured provider, in order. `LocalOnly`: only a provider that says it
/// runs on the site's own machines ([`super::AiProvider::is_local`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["خاموش", "روشن (آنلاین)", "فقط مدل محلی"]))]
pub enum AiMode {
    Off,
    #[default]
    Online,
    LocalOnly,
}

/// The `ai` settings group: the site's switch for every model call. A site
/// that never saved it is `online`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["mode", "pictures"]))]
pub struct AiSettings {
    #[serde(default)]
    #[schemars(extend(
        "x-label" = "هوش مصنوعی",
        "x-hint" = "خاموش: هیچ متنی برای مدل فرستاده نمی‌شود. روشن: متن پس از پوشاندن شماره‌ها و ایمیل‌ها برای سرویس هوش مصنوعی فرستاده می‌شود. فقط مدل محلی: متن فقط به مدلی می‌رسد که روی سرور خود این سایت اجرا می‌شود."
    ))]
    pub mode: AiMode,
    #[serde(default)]
    #[schemars(extend(
        "x-label" = "خواندن تصویر",
        "x-hint" = "تصویری که در گفت‌وگو پیوست می‌کنید همان‌طور که هست برای مدل آنلاین فرستاده می‌شود و نام یا شماره‌ای که داخل آن باشد پوشانده نمی‌شود. با روشن کردن این گزینه این را می‌پذیرید."
    ))]
    pub pictures: bool,
}

/// The price-list unit of one picture in one model call (capability `ai`).
pub const PICTURE_UNIT: &str = "picture";

impl SettingsGroup for AiSettings {
    const GROUP: &'static str = "ai";
    const LABEL: &'static str = "هوش مصنوعی";
    const AUDIT_VALUES: &'static [&'static str] = &["mode", "pictures"];
}

/// One model call.
pub struct AiCall {
    pub request: AiRequest,
    /// The assistant turn or the engine step the call belongs to.
    pub turn_ref: String,
    /// The call's number within `turn_ref`, never used twice (see
    /// [`AiGate::next_index`]). The wallet hold is
    /// `ai:<turn_ref>:<call_index>` and the pair keys the telemetry row.
    pub call_index: i64,
    /// The conversation or the run, for the telemetry row.
    pub conversation_id: String,
    /// The person the agent in `ctx` acts for, for the telemetry row.
    pub owner: String,
}

#[derive(thiserror::Error)]
pub enum AiGateError {
    /// The site's setting is `off`: nothing was held or called.
    #[error("ai is switched off for this site")]
    Off,
    /// The site's setting is `local_only` and no configured provider is
    /// local: nothing was held or called.
    #[error("this site uses a local model only and none is configured")]
    NoLocalModel,
    /// The request carries a picture and `ai.pictures` is off.
    #[error("reading pictures is switched off for this site")]
    PicturesOff,
    /// The request carries a picture and the site is `local_only`.
    #[error("this site uses a local model only and no picture is sent")]
    PicturesLocalOnly,
    /// The model refused a request that carried a picture: it cannot read
    /// pictures, or not this one. The hold was released.
    #[error("the model could not read the picture")]
    PictureUnreadable,
    /// The wallet refused the hold: nothing was called.
    #[error(transparent)]
    Wallet(WalletError),
    /// Every provider failed; the hold was released.
    #[error(transparent)]
    Provider(CapabilityError),
    /// The model answered and the wallet did not take the charge. The
    /// answer comes back, so the caller decides whether it is used.
    #[error("the model call was not charged: {error}")]
    NotCaptured {
        response: Box<AiResponse>,
        #[source]
        error: WalletError,
    },
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

/// The message only: `NotCaptured` holds a model's answer, which must never
/// reach a log.
impl std::fmt::Debug for AiGateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AiGateError({self})")
    }
}

#[derive(Clone)]
pub struct AiGate {
    pool: SqlitePool,
    settings: Arc<SettingsStore>,
    sender: AiSender,
    /// The price list from the site config file, which takes precedence
    /// over the stored list and the defaults (see [`wallet::prices`]).
    config_prices: Option<Arc<PriceList>>,
}

impl AiGate {
    /// `settings` must know the `ai` group ([`AiSettings`]): a gate that
    /// cannot read its switch lets nothing through.
    pub fn new(pool: SqlitePool, settings: Arc<SettingsStore>, sender: AiSender) -> AiGate {
        AiGate {
            pool,
            settings,
            sender,
            config_prices: None,
        }
    }

    pub fn with_config_prices(mut self, prices: Option<PriceList>) -> AiGate {
        self.config_prices = prices.map(Arc::new);
        self
    }

    /// The same gate over another provider chain: the engine routes each
    /// run by its pinned config and hands the chain over.
    pub fn over(&self, sender: AiSender) -> AiGate {
        AiGate {
            sender,
            ..self.clone()
        }
    }

    /// False when no provider is configured (the `ai` capability is missing).
    pub fn has_provider(&self) -> bool {
        self.sender.has_provider()
    }

    /// Whether the site's setting lets a call through right now.
    /// [`AiGate::call`] asks this itself; a caller with work to set up
    /// first can ask before it starts.
    pub async fn check(&self) -> Result<(), AiGateError> {
        self.admitted(false).await.map(drop)
    }

    /// [`AiGate::check`] for a call that carries a picture, asked before
    /// any file is read for it.
    pub async fn check_pictures(&self) -> Result<(), AiGateError> {
        self.admitted(true).await.map(drop)
    }

    /// The decision: the providers a call may reach under the site's setting.
    async fn admitted(&self, pictures: bool) -> Result<AiSender, AiGateError> {
        let settings: AiSettings = self.settings.get_typed().await?;
        match settings.mode {
            AiMode::Off => Err(AiGateError::Off),
            AiMode::LocalOnly if pictures => Err(AiGateError::PicturesLocalOnly),
            AiMode::Online if pictures && !settings.pictures => Err(AiGateError::PicturesOff),
            AiMode::Online => Ok(self.sender.clone()),
            AiMode::LocalOnly => {
                let local = self.sender.local_only();
                if local.has_provider() {
                    Ok(local)
                } else {
                    Err(AiGateError::NoLocalModel)
                }
            }
        }
    }

    /// One model call for the agent in `ctx`. Personal data in the request
    /// is replaced through `r` before any provider sees it and put back in
    /// the answer. Every call that reaches the wallet leaves one
    /// `ai_invocation` row, whether it worked or not.
    pub async fn call(
        &self,
        ctx: &Ctx,
        call: AiCall,
        r: &mut Redactor,
    ) -> Result<AiResponse, AiGateError> {
        // Only a picture with its bytes is sent; a stored one is not.
        let images = call
            .request
            .messages
            .iter()
            .flat_map(|m| &m.pictures)
            .filter(|p| !p.bytes.is_empty())
            .count() as i64;
        let sender = self.admitted(images > 0).await?;
        let AiCall {
            request,
            turn_ref,
            call_index,
            conversation_id,
            owner,
        } = call;
        let failed = |category, latency_ms| Invocation {
            images,
            ..Invocation::failed(
                &turn_ref,
                call_index,
                &conversation_id,
                &owner,
                &ctx.actor.sub,
                category,
                latency_ms,
            )
        };
        let (prices, _) = wallet::prices(&self.pool, self.config_prices.as_deref()).await?;
        let purse = WalletCtx::new(&self.pool, ctx);
        let hold_ref = format!("ai:{turn_ref}:{call_index}");
        let pictures_rial = prices.unit_charge(AI_CAPABILITY, PICTURE_UNIT, images as f64);
        let hold_rial = prices.ai_hold_rial.saturating_add(pictures_rial);
        let held = match wallet::hold(&purse, AI_CAPABILITY, &hold_ref, hold_rial).await {
            Ok(held) => held,
            Err(e) => {
                if matches!(e, WalletError::InsufficientFunds { .. }) {
                    self.note(ctx, &failed(ErrorCategory::InsufficientFunds, None))
                        .await;
                }
                return Err(AiGateError::Wallet(e));
            }
        };
        let offered: Vec<String> = request.tools.iter().map(|t| t.name.clone()).collect();
        let started = Instant::now();
        let resp = match sender.complete(request, r).await {
            Ok(resp) => resp,
            Err(e) => {
                let latency = i64::try_from(started.elapsed().as_millis()).ok();
                // A failed release is not fatal: the expiry job frees the hold.
                if let Err(re) = wallet::release(&purse, held).await {
                    tracing::warn!(error = %re, "wallet hold not released after a failed model call");
                }
                self.note(ctx, &failed(ErrorCategory::from(&e), latency))
                    .await;
                return Err(match e {
                    CapabilityError::Other(o) if images > 0 && o.is::<RequestRefused>() => {
                        AiGateError::PictureUnreadable
                    }
                    e => AiGateError::Provider(e),
                });
            }
        };
        let latency_ms = i64::try_from(started.elapsed().as_millis()).ok();
        let usage = resp.usage.as_ref();
        let list_price_rial = prices.ai_charge(usage).saturating_add(pictures_rial);
        let mut row = Invocation {
            provider: usage.map(|u| u.provider.clone()),
            model: usage.map(|u| u.model.clone()),
            prompt_tokens: usage.map(|u| u.prompt_tokens),
            completion_tokens: usage.map(|u| u.completion_tokens),
            estimated_cost_rial: usage.and_then(|u| u.cost_rial),
            list_price_rial,
            latency_ms,
            status: InvStatus::Ok,
            error_category: None,
            // Only names the call offered: anything else is free text
            // chosen by the model and is kept as "unknown".
            tool_call_names: resp
                .tool_calls
                .iter()
                .map(|c| {
                    if offered.contains(&c.name) {
                        c.name.clone()
                    } else {
                        "unknown".to_owned()
                    }
                })
                .collect(),
            ..failed(ErrorCategory::Other, None)
        };
        let captured = wallet::capture(
            &purse,
            held,
            list_price_rial,
            "token",
            usage.map_or(0.0, |u| (u.prompt_tokens + u.completion_tokens) as f64),
            usage.map_or("", |u| u.provider.as_str()),
        )
        .await;
        if captured.is_err() {
            // The model call happened even though billing failed: keep its row.
            row.status = InvStatus::Error;
            row.error_category = Some(ErrorCategory::Other);
        }
        row.customer_charge_rial = match wallet::charged_for_hold(&self.pool, held).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(error = %e, "charge for ai invocation not read");
                0
            }
        };
        self.note(ctx, &row).await;
        match captured {
            Ok(()) => Ok(resp),
            Err(error) => Err(AiGateError::NotCaptured {
                response: Box::new(resp),
                error,
            }),
        }
    }

    /// The first call number of `turn_ref` that no earlier attempt used:
    /// one past the highest among its holds and its telemetry rows. The
    /// numbering can have gaps (a refused hold uses a number and leaves a
    /// row but no hold), so the holds are read by their highest number,
    /// never counted. A caller that retries a turn starts here, because a
    /// repeated hold reference would hand back the old, settled hold and
    /// the call would go unbilled.
    pub async fn next_index(&self, turn_ref: &str) -> anyhow::Result<i64> {
        // The holds of one turn are the refs that are exactly the prefix
        // `ai:<turn_ref>:` plus digits, so turn `a:1` never sees the holds
        // of turn `a:1:x`.
        let holds: i64 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(CAST(substr(ref, length(?1) + 1) AS INTEGER)) + 1, 0)
             FROM wallet_hold
             WHERE substr(ref, 1, length(?1)) = ?1
               AND substr(ref, length(?1) + 1) <> ''
               AND substr(ref, length(?1) + 1) NOT GLOB '*[^0-9]*'",
        )
        .bind(format!("ai:{turn_ref}:"))
        .fetch_one(&self.pool)
        .await?;
        let rows: i64 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(call_index) + 1, 0) FROM ai_invocation WHERE turn_ref = ?",
        )
        .bind(turn_ref)
        .fetch_one(&self.pool)
        .await?;
        Ok(holds.max(rows))
    }

    /// Releases the holds an earlier attempt of `turn_ref` left open (a
    /// crash between the hold and its capture), so their money does not
    /// block the retry. Only for a caller that knows no call of the turn is
    /// in flight. A hold that cannot be released is left for the expiry job.
    pub async fn release_open(&self, ctx: &Ctx, turn_ref: &str) -> anyhow::Result<()> {
        let open: Vec<i64> = sqlx::query_scalar(
            "SELECT id FROM wallet_hold
             WHERE state = 'open'
               AND substr(ref, 1, length(?1)) = ?1
               AND substr(ref, length(?1) + 1) <> ''
               AND substr(ref, length(?1) + 1) NOT GLOB '*[^0-9]*'",
        )
        .bind(format!("ai:{turn_ref}:"))
        .fetch_all(&self.pool)
        .await?;
        let purse = WalletCtx::new(&self.pool, ctx);
        for id in open {
            if let Err(e) = wallet::release(&purse, HoldId(id)).await {
                tracing::warn!(error = %e, "stale wallet hold not released");
            }
        }
        Ok(())
    }

    /// Records one invocation. Telemetry never fails a call (the ledger is
    /// the truth); the warning carries the error only, never message text.
    async fn note(&self, ctx: &Ctx, row: &Invocation) {
        if let Err(e) = telemetry::record(&self.pool, ctx.clock.as_ref(), row).await {
            tracing::warn!(error = %e, "ai invocation not recorded");
        }
    }
}
