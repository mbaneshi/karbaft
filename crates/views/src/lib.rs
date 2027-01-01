//! The dashboard's views as Definitions (UI primitives stage 6b-1, ADR
//! 0047; the operator home's views, #804): the view Definitions as data
//! under `views/`, and the dashboard reads they name, each a name for a
//! route that already exists with its own permission checks. Installed at
//! boot, served at `GET /v1/views`.
//! `views_assistant.json` names the views the assistant may place in an
//! answer (stage 6b-3); an offer is not part of a served Definition.

mod addresses;
mod module_reads;
pub use addresses::Views;
pub use module_reads::install_module_read;

use karb_tree::view::{self, Offer, ReadDecl, Shape, ViewDecl};
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

/// `(type, Definition)`, leaves before the layout views that hold them.
pub const DEFINITIONS: [(&str, &str); 52] = [
    ("stat-card", include_str!("views/stat-card.json")),
    ("report-panel", include_str!("views/report-panel.json")),
    ("list-detail", include_str!("views/list-detail.json")),
    ("entity-form", include_str!("views/entity-form.json")),
    ("data-table", include_str!("views/data-table.json")),
    ("line-chart", include_str!("views/line-chart.json")),
    ("bar-chart", include_str!("views/bar-chart.json")),
    ("donut-chart", include_str!("views/donut-chart.json")),
    ("view-stack", include_str!("views/view-stack.json")),
    ("view-grid", include_str!("views/view-grid.json")),
    ("inbox-list", include_str!("views/inbox-list.json")),
    ("host-list", include_str!("views/host-list.json")),
    ("request-list", include_str!("views/request-list.json")),
    ("wallet-figures", include_str!("views/wallet-figures.json")),
    ("view-section", include_str!("views/view-section.json")),
    ("view-tabs", include_str!("views/view-tabs.json")),
    ("follow-status", include_str!("views/follow-status.json")),
    ("view-footnote", include_str!("views/view-footnote.json")),
    ("view-action", include_str!("views/view-action.json")),
    ("view-head", include_str!("views/view-head.json")),
    ("record-view", include_str!("views/record-view.json")),
    ("view-range", include_str!("views/view-range.json")),
    ("view-map", include_str!("views/view-map.json")),
    ("shop-orders", include_str!("views/shop-orders.json")),
    ("files-grid", include_str!("views/files-grid.json")),
    ("shop-products", include_str!("views/shop-products.json")),
    ("modules-list", include_str!("views/modules-list.json")),
    ("studio-list", include_str!("views/studio-list.json")),
    ("plans-board", include_str!("views/plans-board.json")),
    ("site-requests", include_str!("views/site-requests.json")),
    ("site-fleet", include_str!("views/site-fleet.json")),
    ("client-notice", include_str!("views/client-notice.json")),
    (
        "booking-switches",
        include_str!("views/booking-switches.json"),
    ),
    ("colleague-list", include_str!("views/colleague-list.json")),
    ("sales-board", include_str!("views/sales-board.json")),
    ("end-users-list", include_str!("views/end-users-list.json")),
    ("usage-figures", include_str!("views/usage-figures.json")),
    (
        "language-switches",
        include_str!("views/language-switches.json"),
    ),
    ("crm-queue", include_str!("views/crm-queue.json")),
    ("content-week", include_str!("views/content-week.json")),
    (
        "appointments-day",
        include_str!("views/appointments-day.json"),
    ),
    ("crm-pipeline", include_str!("views/crm-pipeline.json")),
    ("charges-setup", include_str!("views/charges-setup.json")),
    ("crm-import", include_str!("views/crm-import.json")),
    ("daftar-query", include_str!("views/daftar-query.json")),
    ("daftar-tables", include_str!("views/daftar-tables.json")),
    (
        "translation-editor",
        include_str!("views/translation-editor.json"),
    ),
    ("outbox-cards", include_str!("views/outbox-cards.json")),
    ("guide-lessons", include_str!("views/guide-lessons.json")),
    ("closing-form", include_str!("views/closing-form.json")),
    (
        "access-key-form",
        include_str!("views/access-key-form.json"),
    ),
    ("wallet-topup", include_str!("views/wallet-topup.json")),
];

/// What the assistant may place in an answer's view (stage 6b-3): each view
/// it is offered, by type, with the read fields that fit each fact prop.
pub const ASSISTANT: &str = include_str!("views_assistant.json");

/// The dashboard reads, as `(owner, read)`: the owner is the name's prefix.
pub fn reads() -> [(&'static str, ReadDecl); 16] {
    [
        (
            "bazdid",
            ReadDecl {
                name: "bazdid.overview",
                label: "نمای کلی بازدید",
                shape: Shape::Scalar,
                filters: &["days", "compare"],
                fields: &[
                    "visitors",
                    "views",
                    "avg_seconds",
                    "bounce_rate",
                    "previous_visitors",
                    "previous_views",
                    "previous_avg_seconds",
                    "previous_bounce_rate",
                    "visitors_by_day",
                    "views_by_day",
                    "days",
                    "ends",
                    "trend",
                ],
                route: "GET /v1/bazdid/overview",
                permission: "analytics:read",
            },
        ),
        (
            "bazdid",
            ReadDecl {
                name: "bazdid.pages",
                label: "صفحه‌های پربازدید",
                shape: Shape::Scalar,
                filters: &["from", "to"],
                fields: &["rows", "more", "entries", "exits"],
                route: "GET /v1/bazdid/pages",
                permission: "analytics:read",
            },
        ),
        (
            "bazdid",
            ReadDecl {
                name: "bazdid.paths",
                label: "مسیرهای بازدید",
                shape: Shape::Scalar,
                filters: &["from", "to"],
                fields: &["sessions", "avg_session_seconds", "flows"],
                route: "GET /v1/bazdid/paths",
                permission: "analytics:read",
            },
        ),
        (
            "bazdid",
            ReadDecl {
                name: "bazdid.clicks",
                label: "کلیک‌های ثبت‌شده",
                shape: Shape::Scalar,
                filters: &["from", "to"],
                fields: &["rows", "more"],
                route: "GET /v1/bazdid/clicks",
                permission: "analytics:read",
            },
        ),
        (
            "bazdid",
            ReadDecl {
                name: "bazdid.devices",
                label: "دستگاه‌های بازدید",
                shape: Shape::Scalar,
                filters: &["from", "to"],
                fields: &["classes", "os", "browsers", "screens"],
                route: "GET /v1/bazdid/devices",
                permission: "analytics:read",
            },
        ),
        (
            "bazdid",
            ReadDecl {
                name: "bazdid.places",
                label: "مکان‌های بازدید",
                shape: Shape::Scalar,
                filters: &["from", "to"],
                fields: &["rows", "more", "countries", "provinces"],
                route: "GET /v1/bazdid/places",
                permission: "analytics:read",
            },
        ),
        (
            "bazdid",
            ReadDecl {
                name: "bazdid.sources",
                label: "مبدأهای بازدید",
                shape: Shape::Scalar,
                filters: &[],
                fields: &["rows", "more", "kinds"],
                route: "GET /v1/bazdid/sources",
                permission: "analytics:read",
            },
        ),
        (
            "bazdid",
            ReadDecl {
                name: "bazdid.live",
                label: "بازدیدکنندگان هم‌اکنون",
                shape: Shape::Scalar,
                filters: &[],
                fields: &["visitors", "last_seen", "at", "pages"],
                route: "GET /v1/bazdid/live",
                permission: "analytics:read",
            },
        ),
        (
            "daftar",
            ReadDecl {
                name: "daftar.browse",
                label: "ردیف‌های یک جدول",
                shape: Shape::Records,
                filters: &["table", "q"],
                fields: &[],
                route: "GET /v1/daftar/tables/{table}/rows",
                permission: "signed in; <type>:read on an entity table, data:read on any other",
            },
        ),
        (
            "daftar",
            ReadDecl {
                name: "daftar.row",
                label: "یک ردیف",
                shape: Shape::Records,
                filters: &["table", "key"],
                fields: &[],
                route: "GET /v1/daftar/tables/{table}/rows/{key}",
                permission: "signed in; <type>:read on an entity table, data:read on any other",
            },
        ),
        // One record type, its list and one row, for a document that names the
        // type: the right, the module's switch, the search and the pages are
        // the route's. Values as stored, so never offered to the assistant,
        // which has `daftar.browse`; a page on that one stays with it. `q` is
        // the search a list starts with: what a person types replaces it.
        (
            "entities",
            ReadDecl {
                name: "entities.list",
                label: "رکوردهای یک نوع",
                shape: Shape::Records,
                filters: &["type", "q"],
                fields: &["id", "version", "updated_at"],
                route: "GET /v1/entities/{type}",
                permission: "<type>:read",
            },
        ),
        (
            "entities",
            ReadDecl {
                name: "entities.row",
                label: "یک رکورد",
                shape: Shape::Records,
                filters: &["type", "key"],
                fields: &["id", "version", "updated_at"],
                route: "GET /v1/entities/{type}/{id}",
                permission: "<type>:read",
            },
        ),
        // The operator home's reads (#804): each one item whose fields the
        // dashboard makes from the route's answer.
        (
            "inbox",
            ReadDecl {
                name: "inbox.waiting",
                label: "منتظر تصمیم",
                shape: Shape::Scalar,
                filters: &[],
                fields: &["entries", "count", "note"],
                route: "GET /v1/inbox",
                permission: "signed in; each source lists only what the person may read",
            },
        ),
        (
            "fleet",
            ReadDecl {
                name: "fleet.status",
                label: "سرورها و سایت‌ها",
                shape: Shape::Scalar,
                filters: &[],
                fields: &["entries", "count"],
                route: "GET /v1/fleet/status",
                permission: "fleet:read, and only on the control room",
            },
        ),
        (
            "fleet",
            ReadDecl {
                name: "fleet.requests",
                label: "درخواست‌های سایت",
                shape: Shape::Scalar,
                filters: &[],
                fields: &["entries", "count"],
                route: "GET /v1/entities/{type}",
                permission: "fleet_site_request:read",
            },
        ),
        (
            "wallet",
            ReadDecl {
                name: "wallet.status",
                label: "کیف پول",
                shape: Shape::Scalar,
                filters: &[],
                fields: &["figures", "note"],
                route: "GET /v1/reads/kernel.wallet",
                permission: "wallet:read",
            },
        ),
    ]
}

/// Registers the reads, then every Definition (owner "server"), then the
/// assistant's offers; the error names the file. The same again is a no-op
/// (a process may boot twice), also at the same moment: one boot registers
/// at a time, or both would find a view missing and add it.
pub fn install() -> anyhow::Result<()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    for (owner, r) in reads() {
        view::register_read(owner, r)?;
    }
    for (type_, json) in DEFINITIONS {
        let file = format!("crates/views/src/views/{type_}.json");
        let v: ViewDecl = serde_json::from_str(json).map_err(|e| anyhow::anyhow!("{file}: {e}"))?;
        anyhow::ensure!(v.type_ == type_, "{file}: its type is {}", v.type_);
        view::register("server", v).map_err(|e| anyhow::anyhow!("{file}: {e}"))?;
    }
    let file = "crates/views/src/views_assistant.json";
    let offers: BTreeMap<String, Offer> =
        serde_json::from_str(ASSISTANT).map_err(|e| anyhow::anyhow!("{file}: {e}"))?;
    for (type_, offer) in offers {
        view::offer("server", &type_, offer).map_err(|e| anyhow::anyhow!("{file}: {e}"))?;
    }
    Ok(())
}
