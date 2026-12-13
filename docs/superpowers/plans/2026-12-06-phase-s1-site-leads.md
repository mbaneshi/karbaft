# Phase S1: site model, pages + blog, forms → leads → Bale — Implementation Plan

> **Status: executed, merged in #10.** The checkboxes below were not ticked during execution; the merged PR is the record. Names are from before FD-33 (`ground` → `karb`).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A site seeded from the professional-services starter pack serves real pages and a blog; its contact form works without JavaScript, creates a lead, and sends the owner a Bale message.

**Architecture:** This is item 2 of the Phase S cut list. The site model (pages made of sections and blocks, Markdown posts, theme tokens) is kernel layer 2 and lives in `crates/core/src/site/` as a built-in module. Leads are a normal module (`crates/modules/leads`) built on two new engine features:
- **intake:** an entity whose rows the public may create, through a generated `<type>.intake` command;
- **an on-create hook** that runs inside the create transaction.

The owner is notified through a new `messenger` capability (Bale provider crate) and a small transactional **outbox**, with a worker that retries.

**Tech Stack:** Rust 2024, axum 0.8, sqlx/SQLite, minijinja 3, schemars 1, pulldown-cmark (new, Markdown), reqwest with rustls (new, Bale HTTP), SvelteKit 2 / Svelte 5 dashboard, vitest.

**Spec:** `docs/superpowers/specs/2026-12-06-platform-design.md`: §2 Site model, §4 Modules, §5 Adapters, §6 Business ops (outbox), §7 the platform Bale bot, Build order item 2. Earlier engine plan: `docs/superpowers/plans/2026-12-06-phase-e-engine.md`.

**Phase S split (one plan per cut-list item, in cut order):**
- **S1** (this plan): site model, pages/blog, forms → leads, Bale message.
- **S2:** the agent: business brain, chat panel, changesets with preview and approve, through AvalAI.
- **S3:** SMS-code login and demo provisioning.
- **S4:** export/import.
- **S5:** Connections page and metering.
- **S6:** wildcard certificate and `smsgate` failover.

## Global Constraints

- Iranian providers only at runtime, each behind a capability trait with one contract test suite that every provider passes.
- No foreign runtime dependency in what users load: no CDNs, Google Fonts or analytics. The theme uses the vendored Vazirmatn only.
- Persian-first: RTL, Jalali dates, ZWNJ (U+200C) preserved byte-for-byte through save, render and Markdown.
- Pages work without JavaScript, the contact form included.
- Every write goes through `Commands::run` or an engine transaction that appends to `event_log` inside the same `BEGIN IMMEDIATE` (ADR 0005). Outbox delivery bookkeeping is the one exception (see Ruling S1-R2).
- Lead data is personal data. No AI call exists in S1. Retention is declared per entity (`Entity::RETENTION_DAYS`); the purge job comes with the Phase W scheduler (Ruling S1-R3).
- New problem codes: `intake.rate_limited` (429), `intake.closed` (404). Existing codes unchanged.
- No module may declare a settings group (the Phase E F6 tripwire stays). Kernel groups are fine.
- Licenses: `crates/core`, `crates/server` and `crates/providers/*` are AGPL-3.0. `crates/modules/*` and `themes/*` are Apache-2.0.
- Gate: `just check` passes at every commit.

## Review Focus

1. **A phone typed with Persian or Arabic digits or a `+98` prefix** (e.g. `۰۹۱۲ ۳۴۵ ۶۷۸۹`) is stored as `09123456789`. A non-mobile number re-renders the form with a Persian error under the field, keeps the other values filled in, and creates no lead. Owned by Task 6.
2. **Bale unreachable, no token configured, or no chat linked:** the visitor still sees the thank-you page and the lead is saved. A row waits in the outbox and is retried with backoff. With no chat linked, no outbox row is written. Owned by Tasks 4 and 6.
3. **Spam:**
   - a filled honeypot field returns the normal thank-you page and creates nothing;
   - the 6th submission from one IP within 10 minutes gets a 429 Persian page.

   Owned by Task 6.
4. **A stored page whose block is unknown or invalid,** for example after a restore or a schema change, still renders. The bad block is skipped and logged; the page does not return a 500. Owned by Task 3.
5. **Markdown containing `<script>` or raw HTML** is escaped, never executed. A paragraph mixing Persian, an English word and a number keeps its ZWNJs and renders RTL. Owned by Task 3.

---

### Task 1: Engine — intake entities, on-create hook, revisions, change events

**Files:**
- Modify: `crates/core/src/entity/mod.rs`, `crates/core/src/entity/commands.rs`, `crates/core/src/module.rs` (register intake commands), `crates/core/src/auth.rs` (`ActorKind::Visitor`, `Actor::visitor`), `crates/core/src/eventlog.rs` (serialise `"visitor"`), `crates/core/src/events.rs`
- Modify: `crates/server/src/api/entities.rs` (revisions route)
- Test: `crates/core/tests/entity_intake.rs` (new), `crates/server/tests/entities_api.rs`

**Interfaces:**
- Produces, on `trait Entity` (all with defaults, so `faq` keeps compiling unchanged):
  - `const INTAKE_FIELDS: &'static [&'static str] = &[];` A non-empty list makes the entity an intake entity.
  - `const RETENTION_DAYS: Option<u32> = None;`
  - `fn on_created(_tx: &mut sqlx::SqliteConnection, _ctx: &Ctx, _id: &str, _data: &serde_json::Value) -> impl Future<Output = anyhow::Result<()>> + Send { async { Ok(()) } }`. It runs inside the create transaction, after the event-log append. An `Err` rolls the whole create back.
  - `fn check(_data: &serde_json::Value) -> Vec<(String, String)> { vec![] }`. Extra validation after the JSON Schema check. It returns `(json_pointer_relative_to_data, code)` pairs, which surface exactly like schema errors (`/data<pointer>` in `error_codes`).
- Produces: for an intake entity, a generated command `<type>.intake`, with permission `<type>:intake`, `Autonomy::Auto`, input `{data}`. It keeps only `INTAKE_FIELDS` keys (others dropped), then runs the same create path (validate, check, insert, event log, on_created).
- Produces: `ActorKind::Visitor` and `Actor::visitor(perms: Vec<String>) -> Actor`, with `sub = "visitor"`, `username = "visitor"`, and kind serialised as `"visitor"`. It is never loadable from a session.
- Produces: `ModuleRegistry::intake_perms(&self) -> Vec<String>`, i.e. `["<type>:intake", …]` for every intake entity in an enabled module.
- Produces: `Event::EntityChanged { type_: String, id: String, event: String }`, emitted on the `Bus` after commit for create, update and delete (this closes deferred minor M2.6).
- Produces: `EntityStore::revisions(&self, def: &EntityDef, id: &str) -> anyhow::Result<Vec<Revision>>`, where `Revision { at: String, actor: String, event: String, version: i64, data: Option<Value> }`. It is read from `event_log` (`after` of each row, newest first). Exposed as `GET /v1/entities/{type}/{id}/revisions`, with permission `<type>:read`, the disabled-module 404, and the unknown-type 404 handled the same way as the other entity routes.

- [ ] **Step 1: Write failing tests** in `crates/core/tests/entity_intake.rs`, using an in-test `Ticket { name: String, phone: String, #[serde(default)] status: String }` entity with `INTAKE_FIELDS = &["name","phone"]`, an `on_created` that inserts into a test table, and a `check` that flags `/phone` with code `phone` when the phone is not 11 digits:
  - `intake_command_generated`: `commands.list()` contains `ticket.intake`, with permission `ticket:intake` and autonomy Auto.
  - `intake_drops_non_intake_fields`: a visitor sends `{"name":"علی","phone":"09120000000","status":"won"}`, and the stored `status` is `""`.
  - `visitor_cannot_create_or_read`: `Actor::visitor(vec!["ticket:intake".into()])` running `ticket.create` gets `Forbidden`.
  - `on_created_runs_in_tx`: a hook that returns `Err` leaves no ticket row, no event_log row and no hook-table row.
  - `check_errors_surface_as_field_errors`: phone `"123"` gives `Validation` with `error_codes["/data/phone"] == "phone"`.
  - `entity_changed_emitted_after_commit`: a bus subscriber sees `EntityChanged{type_:"ticket", event:"created"}`, but none when the hook fails.
  - `revisions_newest_first`: create, then update twice, gives 3 revisions with versions `[3,2,1]`, each with its `data`.
- [ ] **Step 2: Run** `cargo test -p ground-core --test entity_intake`. Expected: FAIL (compile errors on the missing items).
- [ ] **Step 3: Implement.** `intake_perms` reads enabled entities from the registry cache.
- [ ] **Step 4: Server test.** In `crates/server/tests/entities_api.rs`, add `revisions_route`: create a note and update it, then `GET …/revisions` returns 200 and 2 items. An unknown type returns 404 `entity.not_found`.
- [ ] **Step 5: Run** `just check`. Expected: PASS.
- [ ] **Step 6: Commit** `feat(core): intake entities, on-create hook, revisions, change events`.

### Task 2: Site model — blocks, pages, posts, theme tokens

**Files:**
- Create: `crates/core/src/site/mod.rs` (`SiteModule`), `crates/core/src/site/blocks.rs`, `crates/core/src/site/page.rs`, `crates/core/src/site/post.rs`, `crates/core/src/site/theme.rs`, `crates/core/src/site/module.toml`
- Modify: `crates/core/src/lib.rs`, `crates/server/src/app.rs` (register `SiteModule` ahead of `ground_modules::all()`)
- Test: `crates/core/tests/site.rs` (new)

**Interfaces:**
- Produces: `module.toml` with `id = "site"`, `label = "سایت"`, `requires = []`.
- Produces: `pub struct BlockDef { pub type_: &'static str, pub label: &'static str, pub schema: Value, pub template: &'static str }` and `pub fn builtin_blocks() -> &'static [BlockDef]`. Exactly four blocks; `template` is the theme file name:

  | type | label | props (all strings unless noted) | template |
  |---|---|---|---|
  | `hero` | سربرگ | `title` (required, 1..=120), `subtitle?`, `cta_label?`, `cta_href?` | `blocks/hero.html` |
  | `text` | متن | `markdown` (required) | `blocks/text.html` |
  | `cards` | کارت‌ها | `title?`, `items: [{title (required), body?}]` (1..=12) | `blocks/cards.html` |
  | `form` | فرم | `title?`, `target` (required: an intake entity type), `submit_label` (default `ارسال`) | `blocks/form.html` |

- Produces: `PageDoc { sections: Vec<Section> }`, `Section { blocks: Vec<Block> }`, `Block { id: String, type_: String (serde rename "type"), props: Value }`. `id` is a short string unique within the page. The form submission route uses it.
- Produces: the entity `Page { slug: String, title: String, doc: PageDoc, published: bool }` with:
  - `TYPE = "page"`, `TITLE_FIELD = "title"`, label `صفحه`, plural `صفحه‌ها`;
  - `doc` carries `x-widget: "blocks"`;
  - `check` rejects:
    - an unknown block type, with code `block.unknown` at `/doc/sections/<i>/blocks/<j>/type`;
    - props invalid for the block schema, with the schema keyword code at `/doc/sections/<i>/blocks/<j>/props<ptr>`;
    - a duplicate block id, with code `block.duplicate_id`;
    - a slug that doesn't match `^[a-z0-9-]{1,60}$` or is reserved (`admin`, `v1`, `static`, `blog`, `f`, `healthz`), with code `slug`;
    - a duplicate slug among pages, with code `slug.taken`. This needs a DB read; do it in `on_created`, and for updates add a unique index on `json_extract(data,'$.slug')` in the site migration (see below).
- Produces: the entity `Post { slug, title, body: String (x-widget "markdown"), published: bool, published_at: Option<String> }` with `TYPE = "post"`, `TITLE_FIELD = "title"`, label `نوشته`, plural `نوشته‌ها`. The same slug rules apply (reserved words do not apply to posts).
- Produces: the kernel settings group `theme`, `ThemeTokens { primary: String = "#16235A", accent: String = "#C8553D", radius: u8 = 8, scale: f32 = 1.0 }`, each with a Persian `x-label`. Colors must match `^#[0-9A-Fa-f]{6}$`.
- Migration: `crates/core/migrations/0005_site.sql` adds unique indexes on the slug for the `site_page` and `site_post` tables (the table names come from the entity engine's `<module>_<type>` rule). Indexes only, no new tables.
- [ ] **Step 1: Write failing tests** in `crates/core/tests/site.rs`:
  - `builtin_blocks_are_four` checks the types are `["hero","text","cards","form"]`.
  - `page_rejects_unknown_block` and `page_rejects_bad_props` (a hero without a title gives `required` at `/data/doc/sections/0/blocks/0/props/title`).
  - `page_rejects_reserved_and_duplicate_slug`.
  - `post_round_trips_zwnj`: a body containing `می‌خواهم` comes back byte-identical.
  - `theme_rejects_bad_color`.
- [ ] **Step 2: Run** `cargo test -p ground-core --test site`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `just check`. Expected: PASS. The `faq` exit test still passes, and the dashboard nav now shows صفحه‌ها and نوشته‌ها.
- [ ] **Step 5: Commit** `feat(core): site model — blocks, pages, posts, theme tokens`.

### Task 3: Public rendering — pages, blog, theme tokens, Markdown

**Files:**
- Create: `themes/default/page.html`, `themes/default/post.html`, `themes/default/blog.html`, `themes/default/not_found.html`, `themes/default/blocks/{hero,text,cards,form}.html`, `crates/server/src/markdown.rs`
- Modify: `crates/server/src/render.rs` (load `blocks/*.html`), `crates/server/src/public.rs`, `themes/default/base.html` (token CSS variables), `crates/server/Cargo.toml` (`pulldown-cmark`, default features off)
- Test: `crates/server/tests/public_site.rs` (new)

**Interfaces:**
- Consumes: `Page`, `Post`, `PageDoc`, `builtin_blocks()`, `ThemeTokens` (Task 2); `EntityStore` (Phase E).
- Produces: routes
  - `GET /`: the published page with slug `home`, or the existing `home.html` when there is none;
  - `GET /{slug}`: a published page;
  - `GET /blog`: published posts, newest `published_at` first;
  - `GET /blog/{slug}`;
  - unknown or unpublished → 404 rendered with `not_found.html`.
- Produces: `pub fn markdown_to_html(md: &str) -> String` in `crates/server/src/markdown.rs`. It is CommonMark plus tables, and it drops `Event::Html` and `Event::InlineHtml` (raw HTML is escaped as text).
- Produces: the block render context `{ block: {id, type, props}, page: {slug, title}, sent: bool, errors: {field: message}, values: {field: value} }`. Task 6 passes `sent`, `errors` and `values` for form re-renders. Each block renders through its own template; a render error or an unknown or invalid block is skipped with `tracing::warn!` (Review Focus 4).
- `base.html` writes `:root{--primary:…;--accent:…;--radius:…px;--scale:…}` from `theme` settings; templates use only these variables.
- [ ] **Step 1: Write failing tests** in `public_site.rs`, using `build_app` and creating pages and posts through `/v1/entities` as admin:
  - `home_page_renders_blocks`: a `home` page with hero "دفتر مهندسی نقشه‌برداری" gives `GET /` 200 containing that text and `--primary:#16235A`.
  - `unpublished_is_404`.
  - `unknown_slug_is_404_persian`: the body contains `صفحه پیدا نشد`.
  - `bad_block_is_skipped_not_500`: insert a page row directly via SQL with a block `{type:"nope"}` next to a valid hero; the response is 200 and contains the hero title.
  - `markdown_escapes_html`: a text block `<script>alert(1)</script>` has no `<script>` in the body.
  - `zwnj_survives_render`: `می‌خواهم` appears byte-identical in the HTML.
  - `blog_lists_newest_first`.
- [ ] **Step 2: Run** `cargo test -p ground-server --test public_site`. Expected: FAIL.
- [ ] **Step 3: Implement.** In `blocks/form.html`:
  - a plain `<form method="post" action="/f/{{ page.slug }}/{{ block.id }}">`;
  - fields name, phone and message with Persian labels;
  - a hidden honeypot field `website` inside an element styled `position:absolute;left:-10000px`, with `tabindex="-1"` and `autocomplete="off"`;
  - when `sent` is true, the thank-you text `پیام شما رسید؛ به‌زودی تماس می‌گیریم.` instead of the form.
- [ ] **Step 4: Run** `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(server): public pages, blog and theme tokens from the site model`.

### Task 4: Messenger capability, Bale provider, outbox

**Files:**
- Create: `crates/core/src/capability/messenger.rs`, `crates/core/src/outbox.rs`, `crates/core/migrations/0006_outbox.sql`, `crates/providers/bale/{Cargo.toml,src/lib.rs,tests/contract.rs}`
- Modify: `crates/core/src/capability/mod.rs` (`with_messenger`, `messenger()`, `has("messenger")`), `crates/core/src/capability/contract.rs` (the messenger suite), root `Cargo.toml` (add `"crates/providers/*"` to `members`), `crates/core/src/config.rs` (optional `[bale]`), `crates/server/src/app.rs` (wire the provider and spawn the worker)
- Test: `crates/core/tests/outbox.rs` (new), `crates/providers/bale/tests/contract.rs`

**Interfaces:**
- Produces: the trait `MessengerProvider: Send + Sync` with:
  - `fn id(&self) -> &str`
  - `async fn send(&self, chat_id: &str, text: &str) -> Result<String, CapabilityError>`
  - `async fn updates(&self, offset: i64) -> Result<Vec<Update>, CapabilityError>`
  
  where `Update { update_id: i64, chat_id: String, text: String }`. `MessengerSender` gives ordered failover like `SmsSender`. `FakeMessenger` lives next to `FakeSms`.
- Produces: the contract suite `contract::messenger_suite(p: &dyn MessengerProvider, valid_chat: &str)`.
- Produces: the crate `ground-provider-bale` (AGPL-3.0, `reqwest` with `rustls-tls` and `json`, default features off). `Bale { token: String, api_base: url::Url }` calls:
  - `POST {api_base}/bot{token}/sendMessage` with `{chat_id, text}`;
  - `GET {api_base}/bot{token}/getUpdates?offset=N&timeout=0`.
  
  The default `api_base` is `https://tapi.bale.ai/`. Error mapping: an HTTP 401/403 or `ok:false` with code 401 → `Other` (bad token, no failover); 429 → `Quota`; 5xx, timeout or connect error → `Unavailable`; 400 `chat not found` → `InvalidRecipient`. The timeout is 10 s. The token is never logged.
- Produces: config `[bale] token = "…", api_base = "…"` (optional). When it is present, `Capabilities` gets `with_messenger(Arc::new(Bale{…}))`.
- Produces: the table `outbox(id TEXT PK, channel TEXT, recipient TEXT, body TEXT, status TEXT CHECK(status IN ('pending','sent','failed')), attempts INT, next_at TEXT, last_error TEXT, created_at TEXT, sent_at TEXT)`, plus:
  - `outbox::enqueue(tx: &mut SqliteConnection, ctx: &Ctx, channel: &str, recipient: &str, body: &str) -> anyhow::Result<String>`;
  - `outbox::run_due(pool: &SqlitePool, caps: &Capabilities, clock: &dyn Clock, limit: u32) -> anyhow::Result<usize>`. Backoff after attempt n is `[30s, 2m, 10m, 1h, 6h]`; after 6 attempts → `failed`. `InvalidRecipient` or `Other` → `failed` at once. `last_error` is truncated to 300 characters and never contains the token.
- The server spawns a worker: every 5 s it calls `run_due(…, limit 20)`, and it is a no-op when no messenger is configured.
- [ ] **Step 1: Write failing tests:**
  - In `crates/core/tests/outbox.rs`, with `FakeMessenger` and a fake clock:
    - `enqueue_is_part_of_caller_tx`: a rollback leaves no row.
    - `run_due_sends_and_marks_sent`.
    - `unavailable_backs_off_30s_then_2m`.
    - `six_failures_mark_failed`.
    - `invalid_recipient_fails_immediately`.
    - `no_messenger_leaves_pending`.
  - In `crates/providers/bale/tests/contract.rs`, start an axum fake Bale server on 127.0.0.1:0 implementing the two endpoints, and run `messenger_suite` against `Bale{api_base: fake}`. Also add `status_mapping`: 429 → Quota, 502 → Unavailable, 401 → Other.
- [ ] **Step 2: Run** `cargo test -p ground-core --test outbox` and `cargo test -p ground-provider-bale`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat: messenger capability, Bale provider, transactional outbox`.

### Task 5: Owner notifications — link the platform bot, notify inside a transaction

**Files:**
- Create: `crates/core/src/notify.rs`, `crates/core/migrations/0007_notify.sql`
- Modify: `crates/core/src/lib.rs`, `crates/server/src/app.rs` (register the `notify` settings group and the commands; spawn the link poller)
- Test: `crates/core/tests/notify.rs` (new)

**Interfaces:**
- Consumes: `outbox::enqueue`, `MessengerProvider::updates` (Task 4).
- Produces: the kernel settings group `notify`, `NotifySettings { bale_chat_id: Option<String> }`, with `x-label` `گفتگوی بله` and `x-widget: "bale_link"`.
- Produces: the command `notify.link_code`, with permission `notify:write`, autonomy `Ask`, input `{}`. It returns `{code: "<6 digits>", expires_at}` and stores the code in table `notify_link_codes(code TEXT PK, expires_at TEXT, used_at TEXT)`. It lives 10 minutes, and a new code invalidates earlier unused ones.
- Produces: `notify::poll_links(pool, caps, clock, offset: &mut i64) -> anyhow::Result<usize>`. It reads `updates(offset)`. For a message whose trimmed text (Persian digits normalised) equals a live code, it sets `notify.bale_chat_id` inside `BEGIN IMMEDIATE`, with an event_log row by `Actor::system()` (event `linked`), marks the code used, and enqueues `گفتگوی بله به سایت {site.name} وصل شد.` to that chat. The offset advances past every update it sees.
- Produces: `notify::owner(tx: &mut SqliteConnection, ctx: &Ctx, text: &str) -> anyhow::Result<bool>`. It reads the stored `notify` value inside `tx`; if a chat is linked it enqueues `("bale", chat_id, text)` and returns `true`; otherwise it returns `false` and writes nothing.
- The server spawns a poller every 3 s only while some code is live (it checks the table first), so an idle site makes no Bale calls.
- [ ] **Step 1: Write failing tests** in `crates/core/tests/notify.rs`:
  - `link_code_is_six_digits_and_expires`.
  - `poll_links_matches_code_and_stores_chat`: `FakeMessenger.updates` returns `[{update_id:5, chat_id:"777", text:" ۱۲۳۴۵۶ "}]` for code `123456`. The settings value becomes `"777"`, the offset becomes 6, the event_log has `linked`, and the outbox has the confirmation.
  - `expired_or_used_code_ignored`.
  - `owner_without_link_writes_nothing`.
  - `owner_with_link_enqueues_in_tx`.
- [ ] **Step 2: Run** `cargo test -p ground-core --test notify`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(core): owner notifications via the platform Bale bot`.

### Task 6: Leads module and the public form submission

**Files:**
- Create: `crates/modules/leads/{Cargo.toml,module.toml,src/lib.rs}`, `crates/server/src/forms.rs`
- Modify: `crates/modules/all/{Cargo.toml,src/lib.rs}`, `crates/server/src/public.rs` (mount `/f/{slug}/{block_id}`)
- Test: `crates/server/tests/forms.rs` (new)

**Interfaces:**
- Consumes: intake, `on_created`, `check`, `RETENTION_DAYS`, `Actor::visitor`, `intake_perms` (Task 1); `Page`, `PageDoc` and the form block (Tasks 2 and 3); `notify::owner` (Task 5); `normalize_ir_mobile` (Phase E).
- Produces: `module.toml` with `id = "leads"`, `label = "سرنخ‌ها"`, `requires = []`.
- Produces: the entity `Lead { name: String (1..=80), phone: String, message: String (0..=2000), page: String, status: LeadStatus (default New) }` with:
  - `TYPE = "lead"`, `TITLE_FIELD = "name"`, label `سرنخ`, plural `سرنخ‌ها`;
  - `INTAKE_FIELDS = &["name","phone","message","page"]`;
  - `RETENTION_DAYS = Some(730)`;
  - `LeadStatus` is the enum `new|contacted|won|lost` with x-labels `جدید|تماس گرفته شد|موفق|ناموفق`.
- `Lead::check`: the phone must already be normalised `^09\d{9}$`, otherwise code `phone`.
- `Lead::on_created`: calls `notify::owner(tx, ctx, text)` with the text below (`{page}` is the page slug):

  ```
  سرنخ تازه از {page}
  نام: {name}
  تلفن: {phone}
  {message}
  ```
- Produces: `POST /f/{slug}/{block_id}` (form-urlencoded), in this order:
  1. Look up the published page and the form block by id; if either is missing → 404 `intake.closed` (Persian HTML).
  2. If the honeypot `website` is non-empty → 303 to `/{slug}?sent=1`, creating nothing.
  3. Apply the per-IP limit: 5 submissions per 10 minutes (every POST that gets past the honeypot counts, valid or not), kept in memory, keyed by the peer IP (`X-Forwarded-For` first hop only when config `trust_proxy = true`). The 6th gets 429 `intake.rate_limited`, a Persian HTML page.
  4. Normalise the phone with `normalize_ir_mobile`. `None` → re-render the page (200) with `errors.phone = "شمارهٔ موبایل درست نیست."` and `values` refilled.
  5. Run `<target>.intake` through `Commands::run` with `Actor::visitor(state.modules.intake_perms())` and `page = slug`. A `Validation` error → re-render with each field's Persian message from the existing validation messages.
  6. On success → 303 to `/{slug}?sent=1` (POST/redirect/GET). `GET /{slug}?sent=1` renders the form block with `sent = true`.
- [ ] **Step 1: Write failing tests** in `crates/server/tests/forms.rs`, using `build_app_with` with `FakeMessenger`, a home page holding a form block `{id:"contact", target:"lead"}`, and the owner chat linked by setting `notify` directly:
  - `submit_creates_lead_and_redirects`: 303 to `/home?sent=1`; one lead with phone `09123456789` from input `۰۹۱۲ ۳۴۵ ۶۷۸۹`; the outbox has one row for chat `777` whose body contains `سرنخ تازه`.
  - `bad_phone_rerenders_with_error`: 200, the body has `شمارهٔ موبایل درست نیست.` and the typed name; no lead.
  - `honeypot_pretends_success`: 303, no lead, no outbox row.
  - `sixth_submission_is_429`.
  - `no_chat_linked_still_succeeds`: 303, a lead, no outbox row.
  - `unknown_block_is_404`.
  - `visitor_cannot_set_status`: an extra `status=won` field is stored as `new`.
  - `lead_list_admin_only`: a user without `lead:read` gets 403 on `GET /v1/entities/lead`.
- [ ] **Step 2: Run** `cargo test -p ground-server --test forms`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(modules): leads — public form intake with owner notification`.

### Task 7: Dashboard — block editor, Markdown field, revisions, Bale link

**Files:**
- Create: `web/dashboard/src/lib/widgets/Blocks.svelte`, `web/dashboard/src/lib/widgets/Markdown.svelte`, `web/dashboard/src/lib/widgets/BaleLink.svelte`, `web/dashboard/src/lib/Revisions.svelte`, plus a `*.test.ts` beside each
- Modify: `web/dashboard/src/lib/SchemaForm.svelte` (widget dispatch for `blocks`, `markdown`, `bale_link`), `web/dashboard/src/routes/e/[type]/[id]/+page.svelte` (revisions panel), `web/dashboard/src/lib/api.ts` (`revisions(type,id)`, `runCommand(name,input)`), `web/dashboard/src/lib/messages.ts`
- Test: the vitest files above

**Interfaces:**
- Consumes:
  - `GET /v1/entities/{type}/{id}/revisions` (Task 1);
  - the block list, from the page entity schema's `$defs`; if the schema doesn't enumerate types, add `GET /v1/site/blocks` returning `[{type,label,schema}]` in `crates/server/src/api/` and say so in the report;
  - `POST /v1/commands/notify.link_code` (Task 5).
- **Blocks widget:**
  - a list of sections; each section is a list of blocks;
  - per block: a type label, a nested `SchemaForm` for `props`, and move up, move down and remove buttons;
  - "add block" with a type select; new blocks get id `b-<8 random lowercase alnum>`;
  - "add section".
  - All copy comes from `messages.ts`.
  - Error pointers `/doc/sections/i/blocks/j/props/x` are routed to the right nested form.
- **Markdown widget:** a `<textarea dir="auto">` with a monospace-free Vazirmatn font and a live preview toggle that shows escaped text only (no HTML rendering in the dashboard).
- **Revisions panel:** a list with Jalali time, actor and event. "Restore" loads that revision's `data` into the form unsaved and marks it with a notice; the user saves normally, and the version check still applies.
- **BaleLink widget:**
  - when `bale_chat_id` is set, it shows `وصل است` and an "unlink" control that sets it to null;
  - otherwise a button `دریافت کد اتصال` calls the command and shows the code with `این کد را برای ربات بله بفرستید` and a countdown to `expires_at`.
- [ ] **Step 1: Write failing tests:**
  - `Blocks.test.ts`: add a hero, which shows the title field; moving down swaps the order; remove deletes; an error at `/doc/sections/0/blocks/0/props/title` shows under that block's title field.
  - `Markdown.test.ts`: `<b>x</b>` in the preview shows as text.
  - `Revisions.test.ts`: lists 3 items; restore calls `onrestore` with that data.
  - `BaleLink.test.ts`: the button calls `runCommand('notify.link_code',{})` and shows the 6 digits.
  - The `messages.test.ts` coverage extends to the new keys.
- [ ] **Step 2: Run** `pnpm -C web/dashboard test`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `just check`. Expected: PASS.
- [ ] **Step 5: Commit** `feat(dashboard): block editor, Markdown field, revisions, Bale link`.

### Task 8: Professional-services starter pack and the S1 exit test

**Files:**
- Create: `packs/professional/pack.json`, `crates/server/src/pack.rs`
- Modify: `crates/server/src/main.rs` (subcommand `pack apply --config <path> --pack <name> [--dry-run]`)
- Test: `crates/server/tests/s1_exit.rs` (new)

**Interfaces:**
- Consumes: everything above.
- Produces: the pack format `{ "id": "professional", "version": 1, "theme": ThemeTokens, "pages": [Page…], "posts": [Post…] }`, embedded with `include_str!`. Content, all in Persian and generic (no real business name; the owner changes it):
  - `home`:
    - hero: title `دفتر خدمات مهندسی`, subtitle `مشاوره، نقشه‌برداری و پیگیری پرونده‌های ملکی`, CTA `درخواست مشاوره` → `#contact`;
    - cards titled `خدمات ما`: `نقشه‌برداری`, `مشاوره ملکی`, `پیگیری سند`;
    - text: a two-sentence about paragraph containing a ZWNJ;
    - a form with id `contact`, target `lead`, title `درخواست مشاوره`.
  - `about` (a text block) and `contact` (a form block with id `contact`, target `lead`).
  - One post, slug `welcome`, published.
- Produces: `pack::apply(state_pool…, pack, dry_run) -> Vec<PackChange>` where `PackChange = Added{kind,slug} | Kept{kind,slug}`. It is idempotent: an existing slug is kept, never overwritten. It runs through `Commands::run` as `Actor::system()` with a one-off grant of `page:write`, `post:write` and `settings:write`, so every write is logged as `system`. The CLI prints one line per change, `+ page home` or `= page about`.
- [ ] **Step 1: Write failing tests** in `crates/server/tests/s1_exit.rs` (the exit test, using `build_app_with` with `FakeMessenger`):
  - `pack_apply_is_idempotent`: the first run gives 3 `Added` pages and 1 `Added` post; the second gives all `Kept`; the page count is unchanged.
  - `north_star_slice`:
    1. apply the pack;
    2. link the owner chat through `notify.link_code` and a fake update;
    3. `GET /` contains `دفتر خدمات مهندسی`;
    4. POST `/f/home/contact` with name `مریم`, phone `+98 912 000 1122` and a message;
    5. expect 303;
    6. `GET /v1/entities/lead` as admin lists `مریم` with `09120001122`;
    7. run `outbox::run_due` once;
    8. `FakeMessenger.sent` contains chat `777` and `سرنخ تازه`;
    9. `event_log` has `lead.created` with actor_kind `visitor`;
    10. `ground_core::eventlog::verify` passes.
  - `blog_post_from_pack_renders`: `GET /blog/welcome` is 200.
- [ ] **Step 2: Run** `cargo test -p ground-server --test s1_exit`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Manual smoke.** Run `ground pack apply --pack professional` on a temp data dir, then `ground serve`. Submit the contact form in a browser with JavaScript disabled, and see the lead in the dashboard under سرنخ‌ها. With a real `[bale]` token and a linked chat, the message arrives in Bale. Paste the output into the report.
- [ ] **Step 5: Run** `just check`. Expected: PASS.
- [ ] **Step 6: Commit** `feat: professional-services starter pack and the S1 exit test`. Then, in a separate commit, update `KERNEL.md`: the site model, intake, outbox and messenger capability go in as Candidates with their consumers so far.

## Rulings made while planning (check these)

- **S1-R1: the site model is kernel, not a module.** It lives in `crates/core/src/site` and is registered as the built-in module `site`. Spec layer 2 is separate from layer 4, and the public renderer needs it. *Cost if wrong:* moving it into a crate later is mechanical.
- **S1-R2: outbox delivery bookkeeping is not event-logged.** `enqueue` is written inside the business transaction, which is logged. The attempt, sent and failed updates touch only the outbox row, which is operational state like `sessions`. *Cost if wrong:* adding event rows later.
- **S1-R3: lead retention.** S1 declares `RETENTION_DAYS = 730`. The purge job lands with the Phase W scheduler (spec row 10) and is listed in `PARKING.md` with the date. *Cost if wrong:* nothing is purged before Phase W. There are no real leads before go-live, so the cost is low.
- **S1-R4: the site holds the Bale token in its config file** (the bring-your-own path) until the provider gateway ships in S5. The platform bot is linked per site by polling `getUpdates`, which is valid while one site uses the bot token. Routing through the control plane comes in S3/S5. *Cost if wrong:* the demo can't have two sites sharing the platform bot until S3.
  *Amendment (2026-12-09, FD-30):* the shared platform bot is now the default through a thin hub. The per-site `[bale]` token stays for a business's own bot. The official site must not set `[bale]` with the platform bot's token (two pollers).
- **S1-R5: spam protection is a honeypot plus a per-IP limit.** The self-hosted ALTCHA proof-of-work from the wave-0 spec moves to Phase W. *Cost if wrong:* a determined bot can post 5 leads per IP every 10 minutes.
