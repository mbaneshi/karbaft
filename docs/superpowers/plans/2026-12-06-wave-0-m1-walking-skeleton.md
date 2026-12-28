# Wave 0 / Milestone 1: Walking Skeleton Implementation Plan

> **Status: executed, merged in #4.** The checkboxes below were not ticked during execution; the merged PR is the record. Names are from before FD-33 (`ground` → `karb`).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** One Rust binary serves a public page and an embedded Svelte dashboard. An admin logs in, renames the site in a schema-generated form, and the public page shows the new name without a restart, with the change recorded in the audit log.

**Architecture:** A Cargo workspace with two crates. `core` holds config, the database, auth, the settings registry and the event bus, with no HTTP. `server` holds the axum routes, the minijinja renderer, the live config and the CLI. The SvelteKit SPA in `web/dashboard` is built with the static adapter and embedded with `rust-embed`. The settings schema comes from Rust structs through `schemars`, and the dashboard renders its forms from that schema.

**Tech Stack:** Rust 1.99 (edition 2024), tokio, axum 0.8, sqlx 0.8 (SQLite), schemars 1.x, jsonschema, minijinja 2.x, arc-swap, argon2, uuid (v7), rust-embed, tracing, clap. SvelteKit with adapter-static and pnpm.

**Spec:** [`docs/superpowers/specs/2026-12-06-wave-0-core-cms-design.md`](../specs/2026-12-06-wave-0-core-cms-design.md)

## Milestones of wave 0 (one plan each)

1. **M1 Walking skeleton (this plan).** Workspace, config, DB, auth, the settings registry with live reload, the minijinja public page, the dashboard shell with a generic form, deploy, and a RAM baseline. Covers acceptance test 1, the settings half of test 4, and the method for test 7.
2. **M2 Content and hooks.** Pages, posts, media (`Blob` port with local and Arvan S3 adapters), menus, revisions UI, the generic `List`/`Detail` components, the rich-text editor (passing the RTL/ZWNJ test), Persian SEO (sitemap, RSS, JSON-LD, OG), themes, and the **minimal plugin hook set**. Covers tests 3 and 5.
3. **M3 Analytics plugin.** The first real plugin: server-side page views, no cookies, no foreign scripts, with a dashboard view. Replaces Umami.
4. **M4 Secrets, SMS and OTP.** Encrypted write-only secrets, `rotate-key`, the `Sms` port with Kavenegar, the integrations page with a test SMS, optional SMS OTP login, and the log/audit viewer. Covers test 2 and the rest of test 4.
5. **M5 Request form.** The `requests` collection, a Svelte island form, honeypot, rate limiting and ALTCHA.
6. **M6 Migration and rollout.** First the **cost inventory script** (per server: app, RAM, CPU, deps from `docker stats` and compose files). Then the importers (`import mdx`, `import directus`), the `redirects` table, the old-sitemap URL test, `export md` and `backup`. Sites move in order of savings: the project site, sample customer 1 and sample customer 2, then the new surveying office site. Each stays on its current host, with the old stack running in parallel until sign-off. Covers tests 6 and 7.

## Global Constraints

- Working names (Claude's call, rename freely): binary `ground`, crates `ground-core` and `ground-server`.
- No Node at runtime. No foreign CDN, fonts or analytics in anything served. Vazirmatn is vendored.
- Persian-first: the dashboard is `dir="rtl"` and `lang="fa"`, and labels come from the schema's `x-label`.
- Money is `i64` minor units plus a currency, never a float. (Not used in M1, but no float money may be introduced.)
- Store times in UTC. IDs are UUIDv7 strings.
- No single-site assumptions: the data directory, bind address and base URL come from config. No `static` mutable state.
- Permission names are `collection:action`, for example `settings:write`.
- Errors are `application/problem+json` (RFC 9457) with `type`, `title`, `status` and `detail`, plus `errors` (field path → message) for validation failures.
- Every render has a minijinja fuel limit of `50_000`.
- Settings writes use optimistic locking: a `PUT` carries `version`, and a mismatch returns `409`.
- **Deploy target for M1:** the existing ArvanCloud VM (6 vCPU / 11 GB, under 1 GB in use). Infra is right-sized after M1's RAM is measured there.
- **Guardrail:** if M1 takes more than two weeks from its first commit, stop and fall back to hand-built dashboard pages (spec, "Guardrail").
- Quality gate for every task: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` all pass.

## Review Focus

1. **Two dashboard tabs save the same group.** The second save gets `409` and the stored value is the first save's. → Task 4 test `put_with_stale_version_conflicts`.
2. **Invalid values** (empty name, wrong type, unknown field) return `422` with a field path, and nothing is stored and no event is emitted. → Task 4 test `put_invalid_is_rejected_without_side_effects`.
3. **Persian text with ZWNJ and an embedded English word** round-trips byte-exact through the API, the DB and the HTML-escaped page. → Task 6 test `persian_name_roundtrips_to_page`.
4. **A forged, expired or logged-out session cookie** returns `401`, never `500`. → Task 3 test `logout_invalidates_session` and Task 5 test `bad_cookie_is_401`.
5. **A runaway template** fails that one render with a `500` problem page, and the next request still renders. → Task 6 test `runaway_template_hits_fuel_limit`.

---

### Task 1: Workspace, config and database

**Files:**
- Create: `Cargo.toml` (workspace), `rust-toolchain.toml` (channel `1.99`), `crates/core/Cargo.toml`, `crates/core/src/lib.rs`, `crates/core/src/config.rs`, `crates/core/src/db.rs`, `crates/core/src/ids.rs`, `crates/core/migrations/0001_init.sql`
- Test: `crates/core/tests/db.rs`

**Interfaces:**
- Produces:
  - `pub struct Config { pub data_dir: PathBuf, pub bind: SocketAddr, pub base_url: url::Url, pub key_file: Option<PathBuf> }`
  - `Config::load(path: &Path) -> anyhow::Result<Config>` reads TOML.
  - `pub async fn open(data_dir: &Path) -> anyhow::Result<SqlitePool>` creates the directory, opens `ground.db` with WAL, `busy_timeout = 5s` and `foreign_keys = on`, and runs the migrations.
  - `pub fn new_id() -> String` returns a UUIDv7.
  - Tables in `0001_init.sql`:
    - `users(id TEXT PK, username TEXT UNIQUE NOT NULL, password_hash TEXT NOT NULL, created_at TEXT NOT NULL)`
    - `roles(id TEXT PK, name TEXT UNIQUE NOT NULL, perms TEXT NOT NULL /* JSON array */)`
    - `user_roles(user_id, role_id, PK(user_id, role_id))`
    - `sessions(token_hash TEXT PK, user_id TEXT NOT NULL, created_at TEXT, expires_at TEXT NOT NULL)`
    - `settings("group" TEXT PK, value TEXT NOT NULL, version INTEGER NOT NULL, updated_by TEXT, updated_at TEXT)`
    - `revisions(id TEXT PK, entity TEXT, entity_id TEXT, version INTEGER, value TEXT, author TEXT, at TEXT)`
    - `audit(id TEXT PK, actor TEXT, action TEXT, entity TEXT, entity_id TEXT, at TEXT, detail TEXT)`
  - A seed row: role `admin` with perms `["*:*"]`.

- [ ] **Step 1: Write failing tests** in `crates/core/tests/db.rs`:
  - `open_creates_db_and_runs_migrations`: `open(tempdir)` succeeds, `SELECT count(*) FROM roles WHERE name='admin'` returns 1, and `PRAGMA journal_mode` returns `"wal"`.
  - `open_is_idempotent`: calling `open` twice on the same directory succeeds.
  - `config_loads_toml`: parsing `data_dir="/tmp/x"\nbind="127.0.0.1:8080"\nbase_url="https://example.ir/"` matches the fields.
  - `ids_are_v7_and_sortable`: two `new_id()` calls parse as UUID version 7, and the first is lexically less than the second.
- [ ] **Step 2: Run** `cargo test -p ground-core`. Expected: compile failure.
- [ ] **Step 3: Implement** the workspace, the config, `open` (using `sqlx::migrate!("./migrations")`), `new_id`, and the migration with the seed role.
- [ ] **Step 4: Run** `cargo test -p ground-core`. Expected: 4 passed.
- [ ] **Step 5: Commit:** `feat(core): workspace, config, sqlite with migrations`

### Task 2: Event bus

**Files:**
- Create: `crates/core/src/events.rs`
- Test: `crates/core/tests/events.rs`

**Interfaces:**
- Produces:
  - `#[derive(Clone, Debug, PartialEq)] pub enum Event { SettingsChanged { group: String } }`
  - `#[derive(Clone)] pub struct Bus` wrapping `tokio::sync::broadcast::Sender<Event>` with capacity 256.
  - `Bus::new() -> Bus`
  - `Bus::emit(&self, e: Event)` never errors when there are no subscribers.
  - `Bus::subscribe(&self) -> broadcast::Receiver<Event>`

- [ ] **Step 1: Write failing tests:**
  - `subscriber_receives_event`: subscribe, emit `SettingsChanged{group:"site"}`, and `recv` equals it.
  - `emit_without_subscribers_is_ok`: emit on a fresh bus without panicking.
- [ ] **Step 2: Run** `cargo test -p ground-core --test events`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** it again. Expected: PASS.
- [ ] **Step 5: Commit:** `feat(core): in-process event bus`

### Task 3: Users, passwords and sessions

**Files:**
- Create: `crates/core/src/auth.rs`
- Test: `crates/core/tests/auth.rs`

**Interfaces:**
- Consumes: `open`, `new_id` (Task 1).
- Produces:
  - `pub struct User { pub sub: String, pub username: String, pub perms: Vec<String> }`
  - `User::can(&self, perm: &str) -> bool`, where `"*:*"` matches all, `"settings:*"` matches any settings action, and anything else is an exact match.
  - `pub async fn create_user(pool: &SqlitePool, username: &str, password: &str, role: &str) -> anyhow::Result<User>`, with argon2id and default params.
  - `pub async fn login(pool: &SqlitePool, username: &str, password: &str) -> Result<String /* raw token */, AuthError>`. The token is 32 random bytes, base64url. The DB stores its SHA-256 as `token_hash`, and it expires after 30 days.
  - `pub async fn session_user(pool: &SqlitePool, token: &str) -> anyhow::Result<Option<User>>` returns `None` for an unknown or expired token.
  - `pub async fn logout(pool: &SqlitePool, token: &str) -> anyhow::Result<()>`
  - `#[derive(Debug, thiserror::Error)] pub enum AuthError { #[error("invalid credentials")] InvalidCredentials, #[error(transparent)] Other(#[from] anyhow::Error) }`

- [ ] **Step 1: Write failing tests:**
  - `login_roundtrip`: `create_user("admin","pw-123456","admin")`, then `login` gives a token, and `session_user(token)` returns `Some(u)` with `u.username=="admin"` and `u.can("settings:write")`.
  - `wrong_password_is_invalid_credentials`: matches `Err(AuthError::InvalidCredentials)`.
  - `unknown_user_is_invalid_credentials`: same error, so usernames can't be enumerated.
  - `logout_invalidates_session`: after `logout(token)`, `session_user(token)` is `None`.
  - `expired_session_is_none`: set `expires_at` in the past with SQL, and the result is `None`.
  - `perm_matching`: with perms `["settings:*"]`, `can("settings:write")` is true and `can("posts:write")` is false.
- [ ] **Step 2: Run** `cargo test -p ground-core --test auth`. Expected: FAIL.
- [ ] **Step 3: Implement.** Store only the hash of the token, never the raw token.
- [ ] **Step 4: Run** it again. Expected: 6 passed.
- [ ] **Step 5: Commit:** `feat(core): users, argon2 passwords, hashed session tokens`

### Task 4: Settings registry, schema and store

**Files:**
- Create: `crates/core/src/settings/mod.rs`, `crates/core/src/settings/site.rs`
- Test: `crates/core/tests/settings.rs`

**Interfaces:**
- Consumes: `Bus`/`Event` (Task 2), `User` (Task 3), `new_id` (Task 1).
- Produces:
  - `pub trait SettingsGroup: Serialize + DeserializeOwned + JsonSchema + Default + Send + Sync + 'static { const GROUP: &'static str; const LABEL: &'static str; }`
  - `SiteSettings` (`GROUP = "site"`, `LABEL = "تنظیمات سایت"`) with these fields. Each field gets schemars `extend` metadata `x-label` (Persian) and `x-widget`.
    - `name: String`: label `نام سایت`, widget `text`, `minLength 1`, `maxLength 120`
    - `tagline: String`: label `شعار`, widget `text`, `maxLength 200`
    - `primary_color: String`: label `رنگ اصلی`, widget `text`, pattern `^#[0-9a-fA-F]{6}$`
    - `show_tagline: bool`: label `نمایش شعار`, widget `boolean`
    - Default: `name = "سایت من"`, `tagline = ""`, `primary_color = "#16235A"`, `show_tagline = true`
    - Unknown fields are rejected (`#[serde(deny_unknown_fields)]`).
  - `pub struct Registry`
    - `Registry::new() -> Registry`
    - `Registry::register::<G: SettingsGroup>(&mut self)`
    - `Registry::schemas(&self) -> serde_json::Value`: `{ "groups": [ { "group", "label", "schema" } ] }`
  - `pub struct SettingsStore { pool, registry: Arc<Registry>, bus: Bus }`
    - `SettingsStore::get(&self, group: &str) -> Result<(Value, i64), SettingsError>` returns the default at version 0 when no row exists.
    - `SettingsStore::get_typed::<G: SettingsGroup>(&self) -> anyhow::Result<G>`
    - `SettingsStore::put(&self, actor: &User, group: &str, value: Value, expected_version: i64) -> Result<i64 /* new version */, SettingsError>`. It validates against the JSON Schema and deserializes into the typed struct. In **one transaction** it upserts `settings` with `version + 1`, inserts `revisions`, and inserts an `audit` row with action `settings.update` and `actor = user.sub`. After commit it emits `Event::SettingsChanged`. It requires `actor.can("settings:write")`.
  - `#[derive(Debug, thiserror::Error)] pub enum SettingsError { UnknownGroup, Forbidden, Conflict { current: i64 }, Invalid(BTreeMap<String, String> /* json pointer → message */), Other(anyhow::Error) }`

- [ ] **Step 1: Write failing tests:**
  - `get_unknown_group`: returns `Err(UnknownGroup)`.
  - `get_default_is_version_0`: `get("site")` returns `("سایت من" in name, 0)`.
  - `put_then_get`: `put(admin, "site", {..name:"دفتر نقشه‌برداری"..}, 0)` returns 1, and `get` returns that value at version 1.
  - `put_with_stale_version_conflicts`: two puts both using `expected_version` 0. The second returns `Conflict{current:1}`, and the stored name is the first put's.
  - `put_invalid_is_rejected_without_side_effects`: `name:""` → `Invalid` with key `/name`. `primary_color:"red"` → `Invalid` with key `/primary_color`. An unknown field `foo` → `Invalid`. In every case the `settings`, `revisions` and `audit` counts don't change, and a subscriber receives nothing (`try_recv` is `Empty`).
  - `put_requires_permission`: a user with perms `["posts:*"]` gets `Forbidden`.
  - `put_writes_audit_and_revision`: after one put, there's one `audit` row with `actor = admin.sub` and `action = 'settings.update'`, and one `revisions` row at version 1.
  - `put_emits_event_after_commit`: a subscriber receives `SettingsChanged{group:"site"}`.
  - `schemas_expose_ui_metadata`: in `registry.schemas()`, `groups[0].schema.properties.name["x-widget"] == "text"` and `["x-label"] == "نام سایت"`.
- [ ] **Step 2: Run** `cargo test -p ground-core --test settings`. Expected: FAIL.
- [ ] **Step 3: Implement.** Use the `jsonschema` crate for validation, mapping each error's instance path to a JSON pointer. The optimistic lock is `UPDATE … WHERE "group"=? AND version=?`; zero rows affected with an existing row means `Conflict`. A missing row is inserted only when `expected_version == 0`.
- [ ] **Step 4: Run** it again. Expected: 9 passed.
- [ ] **Step 5: Commit:** `feat(core): schema-driven settings with optimistic locking, audit, revisions`

### Task 5: HTTP API, auth middleware and problem+json

**Files:**
- Create: `crates/server/Cargo.toml`, `crates/server/src/lib.rs`, `crates/server/src/app.rs`, `crates/server/src/problem.rs`, `crates/server/src/api/mod.rs`, `crates/server/src/api/auth.rs`, `crates/server/src/api/settings.rs`
- Test: `crates/server/tests/api.rs`

**Interfaces:**
- Consumes: Tasks 1–4.
- Produces:
  - `pub struct AppState { pub pool: SqlitePool, pub settings: Arc<SettingsStore>, pub registry: Arc<Registry>, pub bus: Bus, pub live: Arc<Live> /* Task 6 */, pub config: Arc<Config> }`. Task 6 adds `live`, so stub it as `()` first if needed.
  - `pub async fn build_app(config: Config) -> anyhow::Result<(Router, AppState)>`
  - Routes:
    - `POST /v1/auth/login {username,password}` → `204` and sets the cookie `ground_session` (`HttpOnly; Secure` when `base_url` is https; `SameSite=Lax; Path=/`).
    - `POST /v1/auth/logout` → `204`.
    - `GET /v1/auth/me` → `{sub, username, perms}`.
    - `GET /v1/schema` → `registry.schemas()`.
    - `GET /v1/settings/{group}` → `{value, version}`.
    - `PUT /v1/settings/{group} {value, version}` → `{version}`.
  - Every `/v1/*` route except login requires a valid session (`401` problem otherwise). Settings routes check `settings:read` or `settings:write` (`403`).
  - `problem.rs` maps errors to status codes: `InvalidCredentials`→401, `UnknownGroup`→404, `Forbidden`→403, `Conflict`→409 (body includes `current_version`), `Invalid`→422 (body includes `errors`), anything else → 500 (logged, with a generic detail).

- [ ] **Step 1: Write failing tests** using `tower::ServiceExt::oneshot` against `build_app` with a tempdir config:
  - `login_sets_cookie_and_me_works`
  - `bad_cookie_is_401`: a forged cookie, a cookie after logout, and no cookie all return `401` with `content-type: application/problem+json`.
  - `schema_endpoint_lists_site_group`
  - `settings_put_get_roundtrip`
  - `settings_conflict_is_409_with_current_version`
  - `settings_invalid_is_422_with_field_errors`: `errors["/name"]` exists.
- [ ] **Step 2: Run** `cargo test -p ground-server --test api`. Expected: FAIL.
- [ ] **Step 3: Implement.** Session extraction is an axum extractor `CurrentUser(User)` that rejects with a 401 problem.
- [ ] **Step 4: Run** it again. Expected: 6 passed.
- [ ] **Step 5: Commit:** `feat(server): auth and settings API with problem+json`

### Task 6: Live config and the public page (minijinja)

**Files:**
- Create: `crates/server/src/live.rs`, `crates/server/src/render.rs`, `crates/server/src/public.rs`, `themes/default/base.html`, `themes/default/home.html`, `themes/default/error.html`, `themes/default/static/vazirmatn.woff2` (vendored)
- Test: `crates/server/tests/public.rs`

**Interfaces:**
- Consumes: `Bus`, `SettingsStore::get_typed` (Task 4), `AppState` (Task 5).
- Produces:
  - `pub struct Live { site: ArcSwap<SiteSettings> }`
    - `Live::load(store: &SettingsStore) -> anyhow::Result<Arc<Live>>`
    - `Live::site(&self) -> Arc<SiteSettings>`
  - `pub fn spawn_reloader(live: Arc<Live>, store: Arc<SettingsStore>, bus: &Bus)` runs a tokio task. On `SettingsChanged{group:"site"}` it calls `get_typed` and `store`s the result. If the receiver lags, it reloads anyway.
  - `pub struct Renderer { env: minijinja::Environment<'static> }`
    - `Renderer::new(theme_override: Option<PathBuf>) -> Renderer` loads templates from the theme directory embedded with `rust-embed`, unless `data_dir/themes/active/<name>` exists. It sets fuel to `Some(50_000)` and auto-escapes `.html`.
    - `Renderer::render(&self, name: &str, ctx: minijinja::Value) -> Result<String, minijinja::Error>`
  - `GET /` renders `home.html` with `site` (the current `Live::site()`) and `dir="rtl" lang="fa"`. The page `<title>` and `<h1>` contain `site.name`. `GET /static/*` serves theme static files. A render error returns `500` with `error.html` (no fuel, plain).

- [ ] **Step 1: Write failing tests:**
  - `home_shows_default_name`: `GET /` returns 200 and the body contains `سایت من`.
  - `rename_updates_page_without_restart`: log in, `PUT /v1/settings/site` with name `دفتر نقشه‌برداری` at version 0, wait for the reloader (poll `GET /` up to 1 s), and the body contains the new name. Same router instance, no rebuild.
  - `persian_name_roundtrips_to_page`: the name `سامانهٔ تست‌ها for Shiraz ۱۴۰۵ <b>` round-trips through `PUT`, `GET /v1/settings/site` (byte-exact, ZWNJ `\u{200C}` preserved) and the page (contains `تست‌ها`, `Shiraz` and `&lt;b&gt;`, and no raw `<b>`).
  - `runaway_template_hits_fuel_limit`: a `Renderer` with an override template `{% for i in range(1000000) %}{{ i }}{% endfor %}` returns `Err`. A route using it returns `500`, and a following `GET /` with the default template returns `200`.
  - `no_foreign_hosts_in_page`: the body of `GET /` contains no `http://` or `https://` origin other than `base_url`.
- [ ] **Step 2: Run** `cargo test -p ground-server --test public`. Expected: FAIL.
- [ ] **Step 3: Implement.** The home template uses `{{ site.primary_color }}` as the CSS variable `--primary`, and shows the tagline only when `site.show_tagline`.
- [ ] **Step 4: Run** it again. Expected: 5 passed.
- [ ] **Step 5: Commit:** `feat(server): live-reloaded settings and minijinja public page with fuel limit`

### Task 7: Dashboard shell and generic schema form

**Files:**
- Create: `web/dashboard/` (SvelteKit with `@sveltejs/adapter-static`, `fallback: 'index.html'`, `paths.base: '/admin'`), `web/dashboard/src/lib/api.ts`, `web/dashboard/src/lib/SchemaForm.svelte`, `web/dashboard/src/lib/widgets/{Text,Number,Boolean,Select}.svelte`, `web/dashboard/src/routes/+layout.svelte`, `web/dashboard/src/routes/login/+page.svelte`, `web/dashboard/src/routes/settings/[group]/+page.svelte`, `web/dashboard/static/fonts/Vazirmatn.woff2`
- Create: `crates/server/src/admin.rs` (serves the embedded build at `/admin/*` with SPA fallback)
- Test: `web/dashboard/src/lib/SchemaForm.test.ts` (vitest + @testing-library/svelte), `crates/server/tests/admin.rs`

**Interfaces:**
- Consumes: the Task 5 API.
- Produces:
  - `api.ts`: `login(u,p)`, `logout()`, `me()`, `schema()`, `getSettings(group)`, `putSettings(group, value, version)`. Every function throws a `Problem` with `{status, title, detail, errors?}` on non-2xx.
  - `<SchemaForm schema value errors on:submit>` renders one widget per property by `x-widget`, labels from `x-label`, and shows `errors[pointer]` under each field. It maps `text`→Text, `number`→Number, `boolean`→Boolean and `select`→Select (from `enum`). An unknown widget falls back to Text.
  - Layout: `dir="rtl" lang="fa"`, Vazirmatn from `/admin/fonts/`. The sidebar is built from `schema().groups`, with an entry per group labelled with its `label`. Logged-out users are redirected to `/admin/login`.
  - Settings page: on `409` it shows `این تنظیمات در جای دیگری تغییر کرده. صفحه را تازه کنید.` (copy fixed by this plan) and keeps the user's edits in the form. On `422` it shows the field errors. On success it shows `ذخیره شد`.
  - The server build embeds `web/dashboard/build` with `rust-embed`, and `build.rs` fails with a clear message if the directory is missing.

- [ ] **Step 1: Write failing tests:**
  - `SchemaForm.test.ts`:
    - `renders a field per property with Persian label`: the `site` schema shows `نام سایت`.
    - `shows field error under the field`: given `errors={"/name":"..."}`, the error appears.
    - `boolean renders checkbox`
  - `admin.rs`: `GET /admin/` returns 200 HTML containing `dir="rtl"`. `GET /admin/settings/site` returns the same `index.html` (SPA fallback).
- [ ] **Step 2: Run** `pnpm -C web/dashboard test` and `cargo test -p ground-server --test admin`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `pnpm -C web/dashboard build && pnpm -C web/dashboard test && cargo test -p ground-server --test admin`. Expected: all pass.
- [ ] **Step 5: Commit:** `feat(dashboard): RTL shell, login, generic schema form, embedded in binary`

### Task 8: CLI, deploy and CI

**Files:**
- Create: `crates/server/src/main.rs` (clap), `deploy/Dockerfile` (multi-stage: pnpm build, then `cargo build --release --target x86_64-unknown-linux-musl`, then a `scratch` or distroless image), `deploy/Caddyfile.example` (one block per domain → `reverse_proxy 127.0.0.1:<port>`), `deploy/ground.service` (systemd unit, `--config /etc/ground/<site>.toml`), `deploy/deploy.sh` (`deploy.sh cloud <site>` | `deploy.sh onprem <site>`), `deploy/README.md`, `.github/workflows/ci.yml`, `justfile`
- Test: `crates/server/tests/cli.rs`

**Interfaces:**
- Produces:
  - `ground serve --config <path>`
  - `ground migrate --config <path>`
  - `ground user add --config <path> --username <u> --role admin` reads the password from stdin.
  - CI runs on PRs to `dev`: fmt, clippy `-D warnings`, `cargo test`, and dashboard test + build. The dashboard is built before the cargo steps.

- [ ] **Step 1: Write failing tests** (`assert_cmd`):
  - `migrate_then_user_add_then_login`: run `migrate`, then `user add` with the password on stdin. Then `build_app` with the same config and `login` succeed.
  - `serve_refuses_missing_config`: exits non-zero with a message containing the path.
- [ ] **Step 2: Run** `cargo test -p ground-server --test cli`. Expected: FAIL.
- [ ] **Step 3: Implement** the CLI, the deploy files and CI. In `deploy.sh`, `cloud` builds and pushes the image and restarts the container on the VM over SSH. `onprem` copies the static binary and the unit, then runs `systemctl restart ground@<site>`. Both read the host from `deploy/<site>.env` (gitignored, with a `.env.example` committed).
- [ ] **Step 4: Run** `cargo test --workspace` and `docker build -f deploy/Dockerfile .`. Expected: tests pass and the image builds.
- [ ] **Step 5: Commit:** `feat: ground CLI, docker/systemd deploy, CI`

### Task 9: Milestone acceptance

- [ ] **Step 1: Run locally:**
  ```
  ground migrate --config dev.toml
  ground user add --config dev.toml --username admin --role admin
  ground serve --config dev.toml
  ```
- [ ] **Step 2: Check the rename.** Open `/admin`, log in, change the site name to a Persian name with a ZWNJ, and save. Open `/` in another tab: it shows the new name, and the server was never restarted.
- [ ] **Step 3: Check the audit row.** `sqlite3 <data_dir>/ground.db "select actor, action from audit_view"` shows the admin's `sub` with `settings.updated`. (The old `audit` table is deprecated and stays empty; the event log is the source, ADR 0005.)
- [ ] **Step 4: Check the conflict.** Open the settings page in two tabs and save in both. The second shows the conflict message and keeps its edits.
- [ ] **Step 5: Record RAM.** Note the idle RSS after 60 s with `ps -o rss= -p <pid>`. Then run light load for 60 s, `oha -z 60s -q 20 http://127.0.0.1:<port>/` (any HTTP load tool will do), and note the peak RSS. Write both into `docs/metrics.md` as a table with columns: date, site/build, idle RSS (MB), RSS under 20 req/s (MB), old-stack RAM (MB, filled in during M6).
- [ ] **Step 6:** Record any primitive that M1 actually needed in `KERNEL.md` under **Proposed** (CMS core): settings registry, event bus, auth/session, audit. Commit: `docs: M1 RAM baseline and kernel candidates`.
