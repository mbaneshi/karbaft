# Writing a new Karb

A **Karb** is a module: one crate under `crates/modules/<name>` that declares
entities (and later commands) against the engine. It uses the engine only
through `karb_core::sdk`; `crates/core/tests/sdk_boundary.rs` fails CI if it
reaches anywhere else. The dashboard needs no edit: lists, forms, the menu
entry and Daftar come from the entity's schema.

## 1. Scaffold

```sh
just new-karb crm          # or: scripts/new-karb crm
cargo test -p karb-module-crm
```

This creates `crates/modules/crm/` (manifest, one entity `crm_item`, a test
on the test kit) and adds one line each to `crates/modules/all/Cargo.toml`
and `crates/modules/all/src/lib.rs`. Run `just serve` and the new entry is
in the dashboard menu. Those two lines are enough to build and to pass your
own tests; the whole suite asks for more outside your folder (below).

### What the whole suite asks for outside your folder

Run `cargo test --workspace` early: these guards are outside your crate. Add
only the rows your module has something for, and expect no number to rise.

| File | What goes there | Guard |
|---|---|---|
| `crates/modules/all/Cargo.toml`, `src/lib.rs`, `Cargo.lock` | the module, behind a feature of its own name | `debt_guard` (modules no build can leave out) |
| `crates/server/Cargo.toml` | a feature of the same name, and in `default` if the module ships: without it `karb` is built without your module | `features` in `crates/modules/all/tests` |
| `crates/server/tests/kernel_invariants.rs` | sample data for each type, a fixture for each command | `kernel_invariants` |
| `crates/server/tests/names.txt` | each command's name, right and autonomy | `command_list` |
| `web/dashboard/src/lib/messages/en/server-names.json` | English for each served name | `english_names` |
| `web/dashboard/src/lib/messages/pt/server-names.json` | the same names in European Portuguese | `serverNames.pt.test.ts` |
| `crates/server/tests/h0_safety.rs` | what a visitor sees of each type; each public page | `h0_safety` |
| `docs/architecture/TABLES.md` | one line for each table | `h0_safety` |
| `docs/architecture/SYSTEM_MAP.md` | regenerated: `KARB_UPDATE_MAP=1 cargo test -p karb-modules --test system_map` | `system_map` |
| `crates/packs/src/home.rs` (`RECORD_TYPES`), or `WITHHELD_TYPES` in `crates/server/tests/home_export.rs` | one of the two for each type | `home_export` |
| `crates/server/tests/ready_roles.txt` | each right your `[roles]` gives, by hand | `ready_roles`, `roles`, `staff` |
| `web/dashboard/src/lib/roles.json` | the same rights, in the same order | `roles` |
| `crates/core/tests/debt_guard.rs`, `NAMED_READS` only | each named read with its fields | `debt_guard` |
| `packs/showcase` | rows for your module | `pack_demo` |
| `web/dashboard/src/lib/pack-previews.json`, `web/dashboard/static/pack-previews` | after a change to a pack: its pictures, taken with `scripts/pack-previews.mjs` in the image its header names; keep only that pack's | `previews.test.ts` |
| `crates/server/tests/fixtures/golden/catalogue.json` | only with a public form: its `<type>.intake` joins the actions a page block may use. Refresh with `UPDATE_GOLDEN=1 cargo test -p karb-server --test catalogue_snapshots` and say so in the pull request | `catalogue_snapshots` |

## 2. Declare entities

```rust
use karb_core::sdk::{Entity, Module, ModuleBuilder};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["title", "contact", "stage"],   // form order
    "x-icon" = "chart",                           // menu icon (design/icons)
    "x-section" = "audience",                     // menu section; default content
    "x-description" = "فرصت‌های فروش و مرحلهٔ هر کدام."  // Daftar line
))]
pub struct Deal {
    #[schemars(length(min = 1, max = 200), extend("x-label" = "عنوان"))]
    pub title: String,
    #[schemars(extend("x-label" = "مخاطب", "x-ref" = "contact"))]
    pub contact: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "مرحله"))]
    pub stage: Stage,                              // enum + x-labels = a select
}

impl Entity for Deal {
    const TYPE: &'static str = "deal";            // global: table crm_deal, commands deal.*
    const LABEL: &'static str = "فرصت";
    const LABEL_PLURAL: &'static str = "فرصت‌ها";
    const TITLE_FIELD: &'static str = "title";
    const AUDIT_VALUES: &'static [&'static str] = &["title", "stage"];
}
```

Each entity gets a table `<module>_<type>`, validation from its schema, an
optimistic lock and the commands `<type>.create|update|delete` (agents need
approval for each). Field annotations are listed in the `karb_core::sdk`
module doc: `x-label`, `x-widget`, `x-hint`, `x-hidden`, `x-show-when`,
`x-labels`, `x-type` (`phone`), `x-ref`.

Rules of thumb:
- **Personal data** (names, phones, messages): leave it out of
  `AUDIT_VALUES` (the event log then records only that something changed),
  set `RETENTION_DAYS`, and an `<type>.erase` command appears for the owner.
- **Optional phone**: `Option<String>`. An `x-type = phone` field refuses an
  empty string.
- **Public form intake**: list the visitor-settable fields in
  `INTAKE_FIELDS`; `<type>.intake` keeps only those.
- **Hooks**: `on_created` runs inside the create transaction (an `Err`
  rolls everything back); `notify::owner` queues a Bale message there.
- **Extra checks**: `check` returns `(pointer, code)` pairs beyond the schema.

## 3. References (`x-ref`)

A field annotated `"x-ref" = "<type>"` holds the id of a row of that type
(`String` = required, `Option<String>` = optional). The engine refuses a
missing target (field error code `ref`) and refuses to delete a row that is
still referenced (409 `entity.referenced`). The dashboard shows a searchable
picker and the target's title in lists. Single references only, no
cascades; erasure and retention purge are never blocked by a reference.

## 4. Retention

`RETENTION_DAYS = Some(n)` purges rows created more than `n` days ago, daily,
as the system actor with cause `retention` (event `<type>.purged`, no
values). To keep rows that are still active, add `RETENTION_WHERE`: an SQL
condition ANDed onto the sweep, with `t` = the row and `?1` = the cutoff:

```rust
const RETENTION_DAYS: Option<u32> = Some(730);
// Gone only when untouched for 24 months and no deal of theirs moved since.
const RETENTION_WHERE: Option<&'static str> = Some(
    "t.updated_at < ?1 AND NOT EXISTS (SELECT 1 FROM crm_deal d \
     WHERE json_extract(d.data, '$.contact') = t.id AND d.updated_at >= ?1)",
);
```

The condition is compiled at boot: a typo or unknown column stops the boot.
`debt_guard` counts such lines (`json_extract` is SQLite-only SQL): a number
that rises needs a reason for each line, as a `Raises:` line in the commit
message.

## 5. Side tables, hooks and custom commands

**Side tables (setup DDL).** For data that is not an entity (a search
index, a counter), declare idempotent DDL; it runs at every boot after your
entity tables exist:

```rust
m.setup("
  CREATE VIRTUAL TABLE IF NOT EXISTS kn_fts USING fts5(id UNINDEXED, title, body);
  CREATE TRIGGER IF NOT EXISTS kn_doc_ai AFTER INSERT ON kn_doc BEGIN
    INSERT INTO kn_fts (id, title, body)
    VALUES (new.id, json_extract(new.data, '$.title'), json_extract(new.data, '$.body'));
  END;
");
```

Every object is named `<module>_...` and created `IF NOT EXISTS`; indexes
and triggers sit on your tables; triggers write only your tables; no
`PRAGMA`/`ATTACH`. Anything else stops the boot with the reason. No core
migration is involved. Side tables holding personal data need their own
cleanup: do it in `on_deleted` (it also runs on erase and retention purge).

**Hooks.** `on_created(tx, ctx, id, data)`, `on_updated(tx, ctx, id, data)`
and `on_deleted(tx, ctx, id)` run inside the write transaction, after the
event is logged. An `Err` rolls back the row, the event and the hook's own
writes.

**Custom commands.** A command that does more than one entity write (e.g.
"log an activity and schedule its follow-up") gets a `Db`:

```rust
use karb_core::sdk::{Audit, Autonomy, Command, CommandError, Ctx, Db, Value, anyhow, async_trait, json, sqlx};

pub struct LogActivity { db: Db }

#[async_trait]
impl Command for LogActivity {
    const NAME: &'static str = "crm.log_activity";
    const DESCRIPTION: &'static str = "Log an activity and its follow-up.";
    const PERMISSION: &'static str = "activity:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = LogIn;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: LogIn) -> Result<Value, CommandError> {
        let mut tx = self.db.write(Self::NAME).await?;           // BEGIN IMMEDIATE
        let (a, _) = tx.create(ctx, "activity", i.activity).await?;
        let (f, _) = tx.create(ctx, "follow_up", i.follow_up).await?;
        sqlx::query("UPDATE crm_counter SET n = n + 1").execute(tx.conn()).await
            .map_err(anyhow::Error::from)?;
        tx.audit(ctx, Audit { entity_type: "contact", entity_id: &i.contact,
                              event: "contact.touched", changed: &["last_activity"] }).await?;
        tx.commit().await?;                                       // all or nothing
        Ok(json!({ "activity": a, "follow_up": f }))
    }
}

// in register():
m.command_with(|db| LogActivity { db });
```

Rules: `tx.create/update/delete` are your own entity types only and behave
exactly like the generated commands (validation, `x-ref` checks, events,
hooks). Writes through `tx.conn()` must be covered by `tx.audit` (field
names, never values) or an entity write in the same transaction:
`commit` refuses a transaction that changed rows without an event, which
keeps the K1 invariant true for your command. Dropping `tx` rolls back.
Never call a provider while holding `tx`; queue effects (e.g.
`notify::owner(tx.conn(), ctx, text)`) instead. For reads, `db.get`,
`db.list`, or `db.read()` (a snapshot that is always rolled back). A new
command needs a fixture in `crates/server/tests/kernel_invariants.rs`
(`prepare()`), or K1 fails and tells you so.

## 6. Public pages (optional)

A module can serve its own pages on the public site (ADR 0026). Declare
each page, ship its templates and list its addresses for the sitemap:

```rust
use karb_core::sdk::{PageFuture, PageInput, PublicPage, Read, SitemapFuture};

m.address(PublicPage {
    path: "/products/{slug}",       // the first segment is your public prefix
    load: product_page,             // read-only; its output is the template's `data`
    template: "shop/product.html",  // `<module id>/...`
    intake: Some("shop_request"),   // a POST to the same address runs `shop_request.intake`
});
m.templates(&[("shop/product.html", include_str!("../templates/product.html"))]);
m.sitemap(addresses);               // `[SitemapEntry { path, lastmod }]` while enabled

fn product_page(read: &mut Read, input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let slug = input.params.get("slug").cloned().unwrap_or_default();
        Ok(load_product(read.conn(), &slug).await?) // CommandError::NotFound -> not-found page
    })
}
```

- A loader is a plain read on a `query_only` connection, never a command: a
  page view writes nothing. Put the query in a function your read command
  wraps too, so a page and a tool show the same thing.
- A template extends `base.html` and gets `site`, `theme`, `data`,
  `page.path` and the form state (`sent`, `errors`, `values`); the filters
  `toman` (rials to toman in Persian digits) and `fa_digits` are there. A
  site replaces it with `<data dir>/themes/active/<module>/<name>.html`.
- A form posts to the page's own address with a `website` honeypot; only
  the intake entity's `INTAKE_FIELDS` are passed (and `page` = the address).
- The boot refuses a prefix the kernel or another module owns, a template
  outside `<module id>/`, a page without its template, or an `intake` that
  is not an intake entity of your module. Your prefix can never be an
  owner's page slug, even while the module is off.
- Add the page to `REVIEWED_PUBLIC_PAGES` in
  `crates/server/tests/h0_safety.rs` with a reason; the test fails until
  you do.

## 7. Test on the kit

```rust
use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::json;

#[tokio::test]
async fn a_deal_needs_a_contact() {
    let site = TestSite::new(vec![Box::new(Crm)]).await;   // temp db + owner
    let c = site.create("contact", json!({"name": "علی"})).await.unwrap();
    site.create("deal", json!({"title": "سایت", "contact": c})).await.unwrap();
    assert_eq!(site.list("deal").await.len(), 1);
}
```

`TestSite` also gives `run`/`run_as` (any command, any actor), `visitor()`,
`agent()`, `get`, `set_enabled`, `link_owner_chat` + `outbox()` for
notifications, `events(id)` for the audit trail, and `pool()` for anything
else. Enable it with the dev-dependency
`karb-core = { path = "../../core", features = ["testkit"] }`.

## 8. Before the PR

- `cargo test --workspace` (the boundary test and your tests), clippy, fmt.
- Files outside `crates/modules/<name>/`: those in the table under section 1.
  Anything else (a crate's `src`, the dashboard) goes under "Shared files
  touched" with a reason.
- Need something the SDK does not offer (domain error codes, jobs, agent
  tools for your commands)? Ask the SDK owner; do not import around it.
