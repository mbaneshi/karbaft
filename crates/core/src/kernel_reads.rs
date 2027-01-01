//! The kernel's own named reads, asked as a module's are: a closed list. No
//! module asks its neighbours one by one, and none reads a table of the kernel.
//! Each is for a module to ask (`NAMES`) or for a dashboard screen
//! (`screens`, at `/v1/reads/{name}`), never both.

use crate::clock::Clock;
use crate::command::{CommandError, FieldErrors};
use crate::end_user;
use crate::module_db::Read;
use crate::named_read::{Answering, NamedRead, OwnReads};
use crate::public_page::Sitemap;
use crate::wallet::{self, AiModelPrice, CapabilityTotal, HoldView, LedgerEntry, UnitPrice};
use anyhow::anyhow;
use schemars::JsonSchema;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

const NAMES: [&str; 2] = ["kernel.packs", "kernel.sitemap"];

/// What they answer from.
pub(crate) struct KernelReads {
    /// Each module, whose rows its pages show, and what it lists.
    pub sitemaps: Vec<(String, Vec<String>, Vec<Sitemap>)>,
    pub pool: SqlitePool,
    /// `[wallet.prices]` of the site config, if it has them.
    pub prices: Option<wallet::PriceList>,
    /// `feature:<key>` of each thing this build sells.
    pub sold: Vec<String>,
    pub clock: Arc<dyn Clock>,
}

/// The one value of `kernel.members`.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct MembersPage {
    #[schemars(extend("x-label" = "کل اعضا"))]
    total: i64,
    /// The `after` of the next page; none on the last.
    #[schemars(extend("x-label" = "صفحهٔ بعد"))]
    next: Option<String>,
}

/// A member as the dashboard lists them: no number, not even a masked one.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct MemberRow {
    #[schemars(extend("x-label" = "شناسه"))]
    id: String,
    #[schemars(extend("x-label" = "تاریخ ثبت"))]
    created_at: String,
    #[schemars(extend("x-label" = "آخرین ورود"))]
    last_seen_at: String,
    #[schemars(extend("x-label" = "نشست‌های باز"))]
    sessions: i64,
}

/// The one value of `kernel.wallet`.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct WalletShown {
    #[schemars(extend("x-label" = "نوع کیف پول"))]
    mode: String,
    #[schemars(extend("x-label" = "موجودی (ریال)"))]
    balance_rial: i64,
    #[schemars(extend("x-label" = "رزروشده (ریال)"))]
    held_rial: i64,
    #[schemars(extend("x-label" = "در دسترس (ریال)"))]
    available_rial: i64,
    #[schemars(extend("x-label" = "منبع قیمت‌ها"))]
    prices_source: String,
    #[schemars(extend("x-label" = "رزرو هر درخواست هوش مصنوعی (ریال)"))]
    ai_hold_rial: i64,
    #[schemars(extend("x-label" = "کمترین هزینهٔ هر درخواست (ریال)"))]
    min_charge_rial: i64,
    #[schemars(extend("x-label" = "درصد افزوده بر هزینه"))]
    ai_markup_percent: i64,
}

/// The one value of `kernel.wallet_ledger`.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct NextPage {
    /// The `before` of the next page; none on the last.
    #[schemars(extend("x-label" = "صفحهٔ بعد"))]
    next: Option<i64>,
}

/// A number from the address: absent is none, anything else its field's error.
fn number(narrow: &Value, field: &str) -> Result<Option<i64>, CommandError> {
    let Some(text) = narrow[field].as_str() else {
        return Ok(None);
    };
    text.parse().map(Some).map_err(|_| {
        let mut errors = FieldErrors::default();
        errors.insert(
            format!("/{field}"),
            "type".to_owned(),
            "a number is needed".to_owned(),
        );
        CommandError::Invalid(errors)
    })
}

#[async_trait::async_trait]
impl OwnReads for KernelReads {
    fn has(&self, name: &str) -> bool {
        NAMES.contains(&name)
    }

    fn rights(&self) -> &'static [&'static str] {
        &["wallet:read", "end_user:read", "entitlement:purchase"]
    }

    fn screens(&self) -> Vec<NamedRead> {
        vec![
            NamedRead::new("kernel.wallet")
                .value("wallet")
                .of::<WalletShown>()
                .rows("holds")
                .of::<HoldView>()
                .rows("totals")
                .of::<CapabilityTotal>()
                .rows("ai_models")
                .of::<AiModelPrice>()
                .rows("units")
                .of::<UnitPrice>()
                .screen("کیف پول", "wallet:read"),
            NamedRead::new("kernel.wallet_ledger")
                .value("page")
                .of::<NextPage>()
                .rows("entries")
                .of::<LedgerEntry>()
                .narrow_by(&["before", "limit"])
                .screen("گردش کیف پول", "wallet:read"),
            // Whoever may buy a feature sees its price.
            NamedRead::new("kernel.wallet_features")
                .rows("features")
                .of::<UnitPrice>()
                .screen("قیمت امکانات", "entitlement:purchase"),
            NamedRead::new("kernel.members")
                .value("page")
                .of::<MembersPage>()
                .rows("members")
                .of::<MemberRow>()
                .narrow_by(&["after", "limit", "phone"])
                .screen("اعضای سایت", "end_user:read"),
        ]
    }

    async fn answer(
        &self,
        read: &mut Read,
        name: &str,
        narrow: Value,
        on: &Answering,
    ) -> Result<Value, CommandError> {
        match name {
            "kernel.packs" => Ok(json!({ "ids": packs(read).await? })),
            "kernel.sitemap" => Ok(json!({ "entries": self.sitemap(read, on).await })),
            "kernel.members" => self.members(&narrow).await,
            "kernel.wallet" => self.wallet().await,
            "kernel.wallet_ledger" => self.ledger(&narrow).await,
            "kernel.wallet_features" => {
                let (prices, _) = wallet::prices(&self.pool, self.prices.as_ref()).await?;
                let mut features = prices.units;
                features.retain(|u| self.sold.contains(&u.capability));
                Ok(json!({ "features": features }))
            }
            _ => Err(anyhow!("{name}: no such read").into()),
        }
    }
}

/// The ids of the packs this site was made from; nothing of what they brought.
async fn packs(read: &mut Read) -> Result<Vec<String>, CommandError> {
    let ids = sqlx::query_scalar("SELECT DISTINCT pack_id FROM pack_seed ORDER BY 1");
    Ok(ids
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}

impl KernelReads {
    /// A number searches the list (whole, or its last four digits) and is
    /// never in the answer.
    async fn members(&self, narrow: &Value) -> Result<Value, CommandError> {
        let limit = number(narrow, "limit")?.unwrap_or(50).clamp(1, 200);
        let phone = narrow["phone"].as_str().filter(|p| !p.trim().is_empty());
        let after = narrow["after"].as_str();
        let now = self.clock.now();
        let mut items = end_user::list(&self.pool, after, limit + 1, phone, now).await?;
        let more = items.len() as i64 > limit;
        items.truncate(limit as usize);
        let next = items.last().filter(|_| more).map(|u| u.id.clone());
        let total = end_user::count(&self.pool).await?;
        let row = |u: end_user::EndUser| {
            json!({
                "id": u.id,
                "created_at": u.created_at,
                "last_seen_at": u.last_seen_at,
                "sessions": u.sessions,
            })
        };
        let members: Vec<Value> = items.into_iter().map(row).collect();
        Ok(json!({ "page": { "total": total, "next": next }, "members": members }))
    }

    async fn wallet(&self) -> Result<Value, CommandError> {
        let held = wallet::status(&self.pool).await?;
        let (mut prices, source) = wallet::prices(&self.pool, self.prices.as_ref()).await?;
        // A feature's price is `kernel.wallet_features`', under its own right.
        prices
            .units
            .retain(|u| !u.capability.starts_with("feature:"));
        Ok(json!({
            "wallet": {
                "mode": held.mode,
                "balance_rial": held.balance_rial,
                "held_rial": held.held_rial,
                "available_rial": held.available_rial,
                "prices_source": source,
                "ai_hold_rial": prices.ai_hold_rial,
                "min_charge_rial": prices.min_charge_rial,
                "ai_markup_percent": prices.ai_markup_percent,
            },
            "holds": held.holds,
            "totals": held.totals,
            "ai_models": prices.ai_models,
            "units": prices.units,
        }))
    }

    async fn ledger(&self, narrow: &Value) -> Result<Value, CommandError> {
        let before = number(narrow, "before")?;
        let limit = number(narrow, "limit")?.unwrap_or(50).clamp(1, 200);
        let mut items = wallet::ledger(&self.pool, before, limit + 1).await?;
        let more = items.len() as i64 > limit;
        items.truncate(limit as usize);
        let next = items.last().filter(|_| more).map(|e| e.id);
        Ok(json!({ "page": { "next": next }, "entries": items }))
    }

    /// `{path, lastmod}` of what the modules a visitor may see list; one that
    /// fails is logged and left out. They read with nothing of their own.
    async fn sitemap(&self, read: &mut Read, on: &Answering) -> Vec<Value> {
        let mine = std::mem::take(&mut read.hand);
        let mut out = Vec::new();
        for (module, shown, listed) in &self.sitemaps {
            if !on(module, false) || !shown.iter().all(|other| on(other, true)) {
                continue;
            }
            for f in listed {
                match f(read).await {
                    Ok(all) => {
                        let row = |e: crate::public_page::SitemapEntry| json!({"path": e.path, "lastmod": e.lastmod});
                        out.extend(all.into_iter().map(row));
                    }
                    Err(e) => tracing::warn!(error = ?e, "a module's sitemap failed; left out"),
                }
            }
        }
        read.hand = mine;
        out
    }
}
