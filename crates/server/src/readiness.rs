//! What a module's owner still has to fill in before its public pages open
//! to visitors, for a module the site's price list sells. Such a module may
//! be bought while it holds no rows: until it does, its pages say so, no menu
//! leads to them, and `/v1/modules` names the panel screen of the first
//! missing step. A module that is not sold here is not asked, and neither is
//! one the site holds from the upgrade: a price takes nothing from a visitor.

use crate::app::AppState;
use karb_core::entitlement::Gate;
use karb_core::owner_work::{OwnerWork, Setup};
use karb_core::text::Lang;
use karb_core::wallet;
use serde_json::{Value, json};
use std::sync::Arc;

/// The first missing step of a module. `path` is the dashboard screen it is
/// filled on; `None` when the panel has none (the operator loads the data).
pub struct Missing {
    pub path: Option<&'static str>,
}

/// The modules that can say what they lack (`OwnerWork::first_missing`).
fn modules(state: &AppState) -> Vec<String> {
    state
        .modules
        .owner_work()
        .into_iter()
        .map(|(id, _)| id)
        .collect()
}

/// The modules the site was given for what it already had on.
async fn from_upgrade(state: &AppState) -> Vec<String> {
    let held = sqlx::query_scalar(
        "SELECT substr(feature, 8) FROM site_entitlement
         WHERE source = 'grant' AND ref = 'upgrade' AND revoked_at IS NULL",
    );
    held.fetch_all(&state.read_pool).await.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "upgrade grants unreadable for the setup check");
        Vec::new()
    })
}

/// Which of [`modules`] the site's price list sells and does not already hold
/// from the upgrade.
async fn sold(state: &AppState) -> Vec<String> {
    let held = from_upgrade(state).await;
    let config = state.config.wallet.as_ref().and_then(|w| w.prices.as_ref());
    match wallet::prices(&state.read_pool, config).await {
        Ok((list, _)) => modules(state)
            .into_iter()
            .filter(|m| !held.iter().any(|h| h == m))
            .filter(|m| {
                let name = format!("feature:module:{m}");
                list.units.iter().any(|u| u.capability == name)
            })
            .collect(),
        Err(e) => {
            tracing::warn!(error = %e, "price list unreadable for the setup check");
            Vec::new()
        }
    }
}

async fn holds(state: &AppState, sql: &'static str) -> sqlx::Result<bool> {
    sqlx::query_scalar(sql).fetch_one(&state.read_pool).await
}

/// What `module` says it lacks; nothing for a module that cannot say.
async fn step(state: &AppState, module: &str) -> anyhow::Result<Option<Missing>> {
    let work = state
        .modules
        .owner_work()
        .into_iter()
        .find(|(id, _)| id == module);
    let Some((_, work)) = work else {
        return Ok(None);
    };
    Ok(match work.first_missing().await? {
        Setup::Ready => None,
        Setup::Step(path) => Some(Missing { path: Some(path) }),
        Setup::NotOnPanel(_) => Some(Missing { path: None }),
    })
}

/// The control room's module has no use on another site.
const NOT_A_CONTROL_ROOM: &str = "این بخش فقط روی سایت اتاق کنترل کار می‌کند و اینجا فروخته نمی‌شود.";

/// A purchase is refused where paying could not be followed by filling the
/// module in: it lacks something no panel screen fills (`Setup::NotOnPanel`;
/// today the licences and the journeys made of them), said in the module's
/// own words, in Persian as the purchase's other refusals are. Asked
/// of the module whether it is switched on or not: a sale comes first. Also
/// refused: the control room's module on a site that is not one. A failed
/// read refuses too, since money is at stake.
pub(crate) fn refuse_unfillable(
    gate: &Gate,
    work: Vec<(String, Arc<dyn OwnerWork>)>,
    control_room: bool,
) {
    let work = Arc::new(work);
    gate.refuse_sale_when(Box::new(move |feature| {
        let work = work.clone();
        Box::pin(async move {
            if !control_room && feature == format!("module:{}", crate::pack::FLEET_MODULE) {
                return Ok(Some(NOT_A_CONTROL_ROOM.to_owned()));
            }
            let module = feature.strip_prefix("module:").unwrap_or_default();
            let Some((_, answers)) = work.iter().find(|(id, _)| id == module) else {
                return Ok(None);
            };
            Ok(match answers.first_missing().await? {
                Setup::NotOnPanel(key) => Some(crate::wording::t(Lang::Fa, key).to_owned()),
                Setup::Ready | Setup::Step(_) => None,
            })
        })
    }));
}

/// Whether `module` waits for licences and holds only a demo's samples.
pub(crate) async fn only_samples(state: &AppState, module: &str) -> bool {
    matches!(module, "licenses" | "journeys")
        && holds(state, "SELECT EXISTS(SELECT 1 FROM licenses_license)")
            .await
            .unwrap_or(false)
}

/// What `module`, sold here, still lacks. A failed read leaves it as open as
/// it was.
async fn lacks(state: &AppState, module: &str) -> Option<Missing> {
    step(state, module).await.unwrap_or_else(|e| {
        tracing::warn!(module, error = %e, "setup check failed");
        None
    })
}

/// What `module` still lacks, whether it is on or off.
pub(crate) async fn missing(state: &AppState, module: &str) -> Option<Missing> {
    if !sold(state).await.iter().any(|m| m == module) {
        return None;
    }
    lacks(state, module).await
}

/// Whether `module` is on and has nothing to show yet.
pub(crate) async fn waiting(state: &AppState, module: &str) -> bool {
    state.modules.is_enabled(module) && missing(state, module).await.is_some()
}

/// `setup: {path}` on every listed module that lacks something.
pub async fn describe(state: &AppState, modules: &mut Value) {
    let sold = sold(state).await;
    for m in modules.as_array_mut().into_iter().flatten() {
        let id = m["id"].as_str().unwrap_or_default().to_owned();
        if sold.contains(&id)
            && let Some(missing) = lacks(state, &id).await
        {
            m["setup"] = json!({"path": missing.path});
        }
    }
}

/// The addresses no menu shows for now: the public pages of every module
/// still waiting or withheld, and a waiting module's booking pages.
pub(crate) async fn closed_addresses(state: &AppState) -> Vec<String> {
    let mut waits = Vec::new();
    for module in sold(state).await {
        if state.modules.is_enabled(&module) && lacks(state, &module).await.is_some() {
            waits.push(module);
        }
    }
    let mut out: Vec<String> = state
        .modules
        .public_pages()
        .into_iter()
        .filter(|(module, _)| waits.contains(module) || state.modules.withheld(module))
        .filter_map(|(_, page)| page.path.split("/{").next().map(str::to_owned))
        .collect();
    if waits.iter().any(|m| m == crate::booking::MODULE) {
        // The home page stays listed whatever it holds.
        let slugs: Result<Vec<String>, _> = sqlx::query_scalar(
            "SELECT DISTINCT json_extract(p.data, '$.slug') FROM site_page p, json_tree(p.data) t
             WHERE t.key = 'type' AND t.value = 'booking'
               AND json_extract(p.data, '$.slug') <> 'home'",
        )
        .fetch_all(&state.read_pool)
        .await;
        match slugs {
            Ok(slugs) => out.extend(slugs.into_iter().map(|s| format!("/{s}"))),
            Err(e) => tracing::warn!(error = %e, "booking pages failed to load"),
        }
    }
    out
}

/// Whether the link `href` leads to one of `closed`, under the language
/// prefix or not.
pub(crate) fn leads_to(closed: &[String], prefix: &str, href: &str) -> bool {
    let path = href.split(['?', '#']).next().unwrap_or_default();
    let path = path.strip_prefix(prefix).unwrap_or(path);
    let path = path.trim_matches('/');
    closed.iter().any(|c| {
        let c = c.trim_matches('/');
        path == c || path.strip_prefix(c).is_some_and(|r| r.starts_with('/'))
    })
}
