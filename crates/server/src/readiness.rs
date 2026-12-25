//! What a module's owner still has to fill in before its public pages open
//! to visitors, for a module the site's price list sells. Such a module may
//! be bought while it holds no rows: until it does, its pages say so, no menu
//! leads to them, and `/v1/modules` names the panel screen of the first
//! missing step. A module that is not sold here is not asked, and neither is
//! one the site holds from the upgrade: a price takes nothing from a visitor.

use crate::app::AppState;
use karb_core::entitlement::Gate;
use karb_core::wallet;
use serde_json::{Value, json};
use sqlx::SqlitePool;

/// The first missing step of a module. `path` is the dashboard screen it is
/// filled on; `None` when the panel has none (the operator loads the data).
pub struct Missing {
    pub path: Option<&'static str>,
}

/// The modules with a public page that shows the owner's own rows.
pub(crate) const MODULES: [&str; 4] = ["appointments", "shop", "licenses", "journeys"];

macro_rules! active {
    ($row:literal) => {
        concat!("coalesce(json_extract(", $row, ".data, '$.active'), 1) = 1")
    };
}

/// A service a visitor can find a time for: with a provider who has hours,
/// or, needing none, a resource that has hours.
const BOOKABLE: &str = concat!(
    "SELECT EXISTS(SELECT 1 FROM appointments_service s WHERE ",
    active!("s"),
    " AND CASE WHEN coalesce(json_extract(s.data, '$.needs_provider'), 1) = 1
       THEN EXISTS(SELECT 1 FROM appointments_provider_service l
         JOIN appointments_provider p ON p.id = json_extract(l.data, '$.provider')
         WHERE json_extract(l.data, '$.service') = s.id AND ",
    active!("p"),
    " AND (EXISTS(SELECT 1 FROM appointments_availability_rule r
             WHERE json_extract(r.data, '$.provider') = p.id)
           OR EXISTS(SELECT 1 FROM appointments_availability_override o
             WHERE json_extract(o.data, '$.kind') = 'open'
               AND coalesce(json_extract(o.data, '$.provider'), p.id) = p.id)))
       ELSE EXISTS(SELECT 1 FROM appointments_availability_rule r
         WHERE json_extract(r.data, '$.unit') IS NOT NULL) END)"
);

/// Each step's test, in the order the owner fills them.
const BOOKING_STEPS: [(&str, &str); 4] = [
    (
        "SELECT EXISTS(SELECT 1 FROM appointments_location)",
        "/e/location",
    ),
    (
        concat!(
            "SELECT EXISTS(SELECT 1 FROM appointments_service s WHERE ",
            active!("s"),
            ")"
        ),
        "/e/service",
    ),
    (
        concat!(
            "SELECT EXISTS(SELECT 1 FROM appointments_service s
             WHERE coalesce(json_extract(s.data, '$.needs_provider'), 1) = 0)
             OR EXISTS(SELECT 1 FROM appointments_provider p WHERE ",
            active!("p"),
            ")"
        ),
        "/e/provider",
    ),
    (
        "SELECT EXISTS(SELECT 1 FROM appointments_service s
         WHERE coalesce(json_extract(s.data, '$.needs_provider'), 1) = 0)
         OR EXISTS(SELECT 1 FROM appointments_provider_service)",
        "/e/provider_service",
    ),
];

const PRODUCT: &str = "SELECT EXISTS(SELECT 1 FROM shop_shop_product p
     JOIN shop_shop_category c ON c.id = json_extract(p.data, '$.category')
     WHERE json_extract(p.data, '$.published') = 1
       AND json_extract(c.data, '$.published') = 1)";

const CATEGORY: &str = "SELECT EXISTS(SELECT 1 FROM shop_shop_category
     WHERE json_extract(data, '$.published') = 1)";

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

/// Which of [`MODULES`] the site's price list sells and does not already hold
/// from the upgrade.
async fn sold(state: &AppState) -> Vec<&'static str> {
    let held = from_upgrade(state).await;
    let config = state.config.wallet.as_ref().and_then(|w| w.prices.as_ref());
    match wallet::prices(&state.read_pool, config).await {
        Ok((list, _)) => MODULES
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

async fn step(state: &AppState, module: &str) -> sqlx::Result<Option<Missing>> {
    let at = |path| Some(Missing { path });
    Ok(match module {
        "appointments" => {
            if holds(state, BOOKABLE).await? {
                return Ok(None);
            }
            for (done, path) in BOOKING_STEPS {
                if !holds(state, done).await? {
                    return Ok(at(Some(path)));
                }
            }
            at(Some("/appointments/settings"))
        }
        "shop" if holds(state, PRODUCT).await? => None,
        "shop" if holds(state, CATEGORY).await? => at(Some("/e/shop_product")),
        "shop" => at(Some("/e/shop_category")),
        "licenses" | "journeys" if !holds(state, LICENCES).await? => at(None),
        _ => None,
    })
}

/// What the sheet says too, where the panel has no screen for the data.
const NOT_LOADED: &str = "فهرست مجوزها هنوز روی این سایت بارگذاری نشده و از پنل وارد نمی‌شود؛ تا مدیر فنی آن را بارگذاری نکند، فعال‌سازی ممکن نیست.";

/// The control room's module has no use on another site.
const NOT_A_CONTROL_ROOM: &str = "این بخش فقط روی سایت اتاق کنترل کار می‌کند و اینجا فروخته نمی‌شود.";

/// A purchase is refused where paying could not be followed by filling the
/// module in (no rows, and no panel screen for them), and for the control
/// room's module on a site that is not one. A failed read refuses too, since
/// money is at stake.
pub(crate) fn refuse_unfillable(gate: &Gate, pool: SqlitePool, control_room: bool) {
    gate.refuse_sale_when(Box::new(move |feature| {
        let pool = pool.clone();
        Box::pin(async move {
            if !control_room && feature == format!("module:{}", crate::pack::FLEET_MODULE) {
                return Ok(Some(NOT_A_CONTROL_ROOM.to_owned()));
            }
            let needs_licences = matches!(feature.as_str(), "module:licenses" | "module:journeys");
            let empty = needs_licences
                && !sqlx::query_scalar::<_, bool>(LICENCES)
                    .fetch_one(&pool)
                    .await?;
            Ok(empty.then(|| NOT_LOADED.to_owned()))
        })
    }));
}

/// A demo's made-up licences ([`crate::pack_demo::DEMO_LICENCE_PREFIX`]) are
/// not loaded licences.
const LICENCES: &str =
    "SELECT EXISTS(SELECT 1 FROM licenses_license WHERE id NOT LIKE 'nemooneh-%')";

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
    if !sold(state).await.contains(&module) {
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
        if sold.contains(&id.as_str())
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
        if state.modules.is_enabled(module) && lacks(state, module).await.is_some() {
            waits.push(module);
        }
    }
    let mut out: Vec<String> = state
        .modules
        .public_pages()
        .into_iter()
        .filter(|(module, _)| waits.contains(&module.as_str()) || state.modules.withheld(module))
        .filter_map(|(_, page)| page.path.split("/{").next().map(str::to_owned))
        .collect();
    if waits.contains(&crate::booking::MODULE) {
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
