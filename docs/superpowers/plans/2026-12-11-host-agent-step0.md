# Host agent + fleet status (RFC step 0) Implementation Plan

> **Status: executed, merged in #206.** The checkboxes below were not ticked during execution; the merged PR is the record.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Code (no production change) for a signed, read-only control channel. The control room (karbaft.ir) polls a `karb-agent` on each site host and shows every customer site's status in the dashboard.

**Architecture:** Three replaceable layers (RFC §8):
1. A shared `karb-fleet-proto` crate holds the message types and Ed25519 request signing.
2. `karb-agent` (an unprivileged HTTP listener) verifies signatures and dispatches a verb registry. Verbs reach root only through the `karb-agent-ops` wrapper, which runs `karb-ctl`.
3. In the control room, a `fleet` module (entity + storage) and a server poller over a `Transport` trait, enabled only by a `[control_room]` config section.

**Tech Stack:** Rust 2024 workspace (axum 0.8, reqwest 0.12 rustls, ring 0.17, serde, sqlx sqlite, tokio, clap), bash (wrapper, `karb-ctl`), SvelteKit dashboard (Svelte 5 runes, vitest).

**Spec:** `docs/superpowers/specs/2026-12-11-host-agent-wireguard-rfc.md` (§7, §8; where they conflict, §8 wins).

## Global Constraints

- **v1 verbs only:** `ping`, `status`, `capabilities`. All side-effect class `read`. No verb deletes, runs a shell, or reads site data.
- **Status carries no personal data:** site id, domain, unit state, version label, readiness, backup timestamps, disk free.
- **Signing.** The string to sign is exactly
  `KARB-FLEET-V1\n{METHOD}\n{path}\n{hex(sha256(body))}\n{timestamp}\n{nonce}`.
  Headers: `x-karb-key-id`, `x-karb-timestamp` (unix seconds), `x-karb-nonce` (32 lowercase hex), `x-karb-signature` (base64 standard, Ed25519).
  The key id is the first 16 hex characters of `sha256(raw 32-byte public key)`.
- **Replay protection:** reject when `|now − timestamp| > 60 s`; reject a nonce seen in the last 120 s. Every auth failure is a bare `401`, with no body detail.
- **Compatibility:** API path prefix `/v1`. The control room accepts agent protocol `v1`. Verbs carry `version: u32`, starting at 1.
- **Licences:** `karb-fleet-proto` is Apache-2.0 (SDK/API), `karb-agent` is AGPL-3.0-only, and the `fleet` module is Apache-2.0, like `crm`.
- **No new crypto crate:** Ed25519 and SHA-256 come from `ring` 0.17 (already in `Cargo.lock`); base64 from `base64` 0.22.
- **Static binary:** `karb-agent` builds in `deploy/Dockerfile` next to `karb` and `karb-hub`, reporting `env!("KARB_VERSION")` like the hub (`build.rs`).
- **Secrets:** the control room's signing key is a file in the site's credential dir, never logged; `Debug` for config redacts key paths' contents (follow `crates/hub/src/config.rs`).
- **Persian UI copy:** for the dashboard page, see the exact strings in Task 8.

## Review Focus

1. **A clock-skewed host** (agent clock 2 min off) → the poller records the host as `unreachable: auth`, not as "all sites down"; the dashboard shows the host error, not red sites. *(Test: Task 7, `skewed_agent_is_host_error`.)*
2. **The agent's `karb-ctl` call fails or returns malformed JSON** → `status` returns 502 problem+json `ops_failed`, never a partial or empty site list that would read as "no sites". *(Test: Task 4, `ops_failure_is_502`.)*
3. **A body larger than the cap, or a path with `..`** → 413/404 before signature work. The body cap is 64 KiB. *(Test: Task 4, `oversized_body_rejected`.)*
4. **A site removed from a host** → it disappears from the dashboard on the next successful poll. It isn't kept forever as "last known ready". *(Test: Task 6, `report_replaces_previous_sites`.)*
5. **A host never reported, or the last report is older than 15 min** → the dashboard marks it «بی‌خبر» ("no recent report") with the age, distinct from not-ready. *(Test: Task 8, `stale host shows silence label`.)*

---

### Task 1: `karb-fleet-proto`: types, signing, test vectors

**Files:**
- Create: `crates/fleet-proto/Cargo.toml`, `crates/fleet-proto/src/lib.rs`, `crates/fleet-proto/src/sign.rs`, `crates/fleet-proto/src/types.rs`, `crates/fleet-proto/tests/vectors.rs`
- Modify: `Cargo.toml` (workspace `members` += `"crates/fleet-proto"`)

**Interfaces:**
- Produces:
  - `pub const PROTOCOL: &str = "v1";`
  - `pub fn string_to_sign(method: &str, path: &str, body: &[u8], timestamp: i64, nonce: &str) -> String`
  - `pub struct SigningKey` with `from_pkcs8(bytes: &[u8]) -> Result<Self, ProtoError>`, `public_key(&self) -> PublicKey` and `sign_request(&self, method, path, body, timestamp, nonce) -> SignedHeaders`
  - `pub struct PublicKey([u8; 32])` with `from_base64(&str)`, `to_base64()` and `key_id() -> String` (16 hex)
  - `pub struct SignedHeaders { key_id, timestamp: i64, nonce: String, signature: String }` with `fn apply(&self, h: &mut http::HeaderMap)` and `fn from_headers(&http::HeaderMap) -> Result<Self, ProtoError>`
  - `pub fn verify(keys: &[PublicKey], method, path, body, h: &SignedHeaders) -> Result<(), ProtoError>` (signature only; time and nonce are the agent's job)
  - `pub fn new_nonce() -> String`
  - Types (serde, `deny_unknown_fields` on requests only):
    - `StatusReport { protocol: String, agent_version: String, host_id: String, generated_at: String, disk_free_bytes: u64, sites: Vec<SiteStatus>, offsite: Option<OffsiteStatus> }`
    - `SiteStatus { site: String, domain: String, unit: String, version: Option<String>, ready: bool, newest_backup_at: Option<String> }`
    - `OffsiteStatus { sent_at: String, sites: Vec<String> }`
    - `Capabilities { protocol: String, agent_version: String, host_id: String, verbs: Vec<VerbInfo>, transports: Vec<String> }`
    - `VerbInfo { name: String, version: u32, class: SideEffect }`
    - `enum SideEffect { Read, Lifecycle }`, serialized lowercase
    - `Pong { host_id: String, agent_version: String }`
  - `ProtoError` (thiserror-style enum; no secret in `Display`).

- [ ] **Step 1: Write failing tests** in `tests/vectors.rs`:
  - `string_to_sign_is_exact`:
    ```rust
    assert_eq!(string_to_sign("GET", "/v1/status", b"", 1765400000, "00112233445566778899aabbccddeeff"),
      "KARB-FLEET-V1\nGET\n/v1/status\ne3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\n1765400000\n00112233445566778899aabbccddeeff");
    ```
  - `sign_then_verify_roundtrip` (generate a key with `ring::signature::Ed25519KeyPair::generate_pkcs8`)
  - `verify_rejects_tampered_path`, `verify_rejects_tampered_body`, `verify_rejects_unknown_key_id`
  - `fixed_vector`: a checked-in PKCS#8 test key (hex constant in the test) signs the string above, and the base64 signature equals a constant. Generate it once in Step 3, then freeze it; Ed25519 is deterministic.
  - `status_report_roundtrips_json`
- [ ] **Step 2:** Run `cargo test -p karb-fleet-proto`. Expected: compile errors / FAIL.
- [ ] **Step 3:** Implement `sign.rs` with `ring::signature::{Ed25519KeyPair, UnparsedPublicKey, ED25519}` and `ring::digest::SHA256`, and `types.rs` with serde derives. Freeze the vector constant.
- [ ] **Step 4:** Run `cargo test -p karb-fleet-proto` and `cargo clippy -p karb-fleet-proto --all-targets -- -D warnings`. Expected: PASS, no warnings.
- [ ] **Step 5:** Commit: `feat(fleet-proto): signed request envelope and status types (#191)`.

### Task 2: `karb-ctl status --json`

**Files:**
- Modify: `deploy/karb-ctl` (`cmd_status`, the usage block lines 2–15)
- Test: `deploy/test-ctl.sh` (after line 190)

**Interfaces:**
- Produces: `karb-ctl status --json [site]` prints one JSON array, `[{"site","domain","unit","version","ready","newest_backup"}]`:
  - `version` and `newest_backup` are basenames or `null`;
  - `ready` is a boolean (ready code `200`);
  - `newest_backup` is the file name `karb-<UTC>.db`.

  Built with `jq -n`. Fails (non-zero) if `jq` is missing.

- [ ] **Step 1:** Add tests to `test-ctl.sh`:
  - `check "status --json" run status --json`
  - `check "json lists alpha ready on karb-v1" jq -e '.[] | select(.site=="alpha") | .ready==true and .version=="karb-v1" and .domain=="alpha.example"' "$T/out"`
  - `check "json is one array" jq -e 'type=="array"' "$T/out"`
- [ ] **Step 2:** Run `bash deploy/test-ctl.sh`. Expected: the new checks FAIL.
- [ ] **Step 3:** In `cmd_status`, a leading `--json` switches to accumulating objects with `jq -nc --arg …` and printing `jq -s .` at the end. The table output is unchanged.
- [ ] **Step 4:** Run `bash deploy/test-ctl.sh && shellcheck deploy/karb-ctl`. Expected: all pass.
- [ ] **Step 5:** Commit: `feat(karb-ctl): status --json for the host agent (#191)`.

### Task 3: `karb-agent-ops` root wrapper

**Files:**
- Create: `deploy/karb-agent-ops`, `deploy/test-agent-ops.sh`, `deploy/karb-agent.sudoers`
- Modify: `.github/workflows/ci.yml` (the shellcheck list += `deploy/karb-agent-ops`; a new step `bash deploy/test-agent-ops.sh` after `karb-offsite`)

**Interfaces:**
- Produces: `karb-agent-ops status`, which runs `${KARB_CTL:-/usr/local/sbin/karb-ctl} status --json` and passes its stdout through. Any other verb, or any extra argument, exits 2 with `karb-agent-ops: refused` on stderr. It refuses unless the effective uid is 0 (the env `REQUIRE_ROOT=0` disables this for tests, as in `karb-ctl`).
- `deploy/karb-agent.sudoers` contains exactly:
  `karb-agent ALL=(root) NOPASSWD: /usr/local/sbin/karb-agent-ops status`
  The argument is fixed in sudoers *and* re-checked by the wrapper.

- [ ] **Step 1:** Write `test-agent-ops.sh` with a stub `karb-ctl` that echoes `[]`. Cases:
  - `status` → exit 0 and output `[]`;
  - `status extra` → exit 2;
  - `provision x` → exit 2;
  - `''` → exit 2;
  - `status;id` as one argument → exit 2;
  - not root with `REQUIRE_ROOT` unset → exit 2.
- [ ] **Step 2:** Run `bash deploy/test-agent-ops.sh`. Expected: FAIL (no wrapper).
- [ ] **Step 3:** Write the wrapper:
  - `set -euo pipefail`;
  - `PATH=/usr/sbin:/usr/bin:/sbin:/bin`;
  - a `case "$#:$1"` with only `1:status`;
  - `exec "$KARB_CTL" status --json`.
- [ ] **Step 4:** Run `bash deploy/test-agent-ops.sh && shellcheck deploy/karb-agent-ops deploy/test-agent-ops.sh`. Expected: pass.
- [ ] **Step 5:** Commit: `feat(deploy): karb-agent-ops root wrapper, v1 status only (#191)`.

### Task 4: `karb-agent`: config, verification, verb registry, ping/status/capabilities

**Files:**
- Create:
  - `crates/agent/Cargo.toml` and `crates/agent/build.rs` (copy `crates/hub/build.rs`)
  - `crates/agent/src/main.rs`, `config.rs`, `verify.rs`, `verbs.rs`, `lib.rs`
  - `crates/agent/tests/http.rs`
- Modify: `Cargo.toml` (members += `"crates/agent"`)

**Interfaces:**
- Consumes (Task 1): `verify`, `SignedHeaders::from_headers`, `PublicKey::from_base64`, and the types.
- Produces:
  - `Config` (TOML, `deny_unknown_fields`):
    - `host_id: String` (`^[a-z0-9-]{1,32}$`);
    - `listen: SocketAddr`;
    - `trusted_keys: Vec<String>` (base64 public keys, at least 1);
    - `allowed_verbs: Vec<String>` (default: all v1 verbs);
    - `ops_command: Vec<String>` (default `["sudo","-n","/usr/local/sbin/karb-agent-ops"]`);
    - `offsite_status: Option<PathBuf>` (default `/var/lib/karb-offsite/offsite-status.json`);
    - `disk_path: PathBuf` (default `/var/lib`).
  - `pub fn router(state: AgentState) -> axum::Router`
  - `pub struct AgentState { cfg: Arc<Config>, keys: Vec<PublicKey>, nonces: Arc<Mutex<NonceCache>>, ops: Arc<dyn Ops>, clock: Arc<dyn Fn() -> i64 + Send + Sync> }`
  - `#[async_trait] pub trait Ops: Send + Sync { async fn status_json(&self) -> anyhow::Result<Vec<u8>>; }`, with `CommandOps` (runs `ops_command` + `status`, timeout 20 s) and a test fake.
  - Verb registry: `struct Verb { name: &'static str, version: u32, class: SideEffect, method: Method, path: &'static str }`, with `const VERBS: &[Verb]` = `ping GET /v1/ping`, `status GET /v1/status`, `capabilities GET /v1/capabilities`. A verb not in `allowed_verbs` → 404 (the same as unknown).
  - CLI (clap):
    - `karb-agent --config <path>` serves;
    - `karb-agent --config <path> self-test` checks: config parses, keys decode, `ops_command[0]` exists, the listen address is not `0.0.0.0` or `::` (refused: the agent must bind a tunnel address); it prints one line per check and exits non-zero on the first failure.

- [ ] **Step 1:** Write the failing tests in `tests/http.rs`, using `tower::ServiceExt::oneshot`, a generated key, a fixed clock and a fake `Ops`:
  - `signed_ping_is_200` (body is `Pong`)
  - `unsigned_is_401`, `wrong_key_is_401`
  - `stale_timestamp_is_401` (clock + 61 s), `future_timestamp_is_401`
  - `replayed_nonce_is_401` (the same signed request twice → the second is 401)
  - `status_merges_ops_and_offsite` (the fake ops returns the karb-ctl JSON for 2 sites; a temp offsite file → `StatusReport` with 2 sites, `offsite.sites` = 2)
  - `ops_failure_is_502` (the fake returns `Err` → 502, `type` ends `ops_failed`)
  - `malformed_ops_json_is_502`
  - `capabilities_lists_allowed_verbs_only` (`allowed_verbs = ["ping","capabilities"]` → no `status`; and `GET /v1/status` → 404)
  - `oversized_body_rejected` (65 KiB body → 413)
  - `self_test_refuses_wildcard_listen` (call the self-test fn with `listen = 0.0.0.0:7700` → Err)
- [ ] **Step 2:** Run `cargo test -p karb-agent`. Expected: FAIL.
- [ ] **Step 3:** Implement:
  - `verify.rs` as an axum middleware. Order: size cap (`DefaultBodyLimit::max(65536)`), then header parse, then a time window of 60 s, then `fleet_proto::verify`, then the nonce cache (`HashMap<String, i64>`, pruned of entries older than 120 s on each insert).
  - `verbs.rs` handlers. `status` maps the karb-ctl JSON `newest_backup` (`karb-YYYYMMDDTHHMMSSZ.db`) to RFC 3339 `newest_backup_at`. `disk_free_bytes` comes from `nix`-free `libc::statvfs` (add `libc`). It reads the offsite JSON (`{sent_at, sites:[{site}]}`) if present.
  - Logs are structured JSON via `tracing-subscriber` `.json()`.
- [ ] **Step 4:** Run `cargo test -p karb-agent && cargo clippy -p karb-agent --all-targets -- -D warnings`. Expected: PASS.
- [ ] **Step 5:** Commit: `feat(agent): karb-agent v1: signed ping/status/capabilities, verb registry, self-test (#191)`.

### Task 5: Packaging: unit, Dockerfile, docs

**Files:**
- Create: `deploy/karb-agent.service`, `deploy/agent.toml.example`
- Modify: `deploy/Dockerfile` (line 88: `--bin karb-agent`; copy to `/karb-agent`), `deploy/README.md` (a new section "Host agent (#191)" after "Off-site copy"), and `~/.local/share/karbaft-ops/ship-karb.sh` (private, not in the repo: also stage `karb-agent`)

**Interfaces:**
- The unit runs:
  - `User=karb-agent`;
  - `ExecStart=/usr/local/bin/karb-agent --config /etc/karb-agent/agent.toml`;
  - `NoNewPrivileges=false` (sudo needs it; say why in a comment);
  - `ProtectSystem=strict`, `ProtectHome=true`, `PrivateTmp=true`;
  - `ReadOnlyPaths=/var/lib/karb-offsite`;
  - `RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX`;
  - `MemoryMax=64M`, `TasksMax=32`;
  - `Restart=on-failure`.
- The README section: install, keys (`openssl genpkey -algorithm ed25519`, then convert the public key to raw base64; give the exact commands), `self-test`, and firewall notes (bind the tunnel address only).

- [ ] **Step 1:** Write the files. Add a CI check `systemd-analyze verify deploy/karb-agent.service` if `systemd-analyze` is available in CI (it is on ubuntu-latest).
- [ ] **Step 2:** Run `docker buildx build --platform linux/amd64 -f deploy/Dockerfile --output type=local,dest=/tmp/out .` and then `/tmp/out/karb-agent --version`. Expected: it prints the version. (Optional locally if slow; CI covers the Dockerfile.)
- [ ] **Step 3:** Commit: `feat(deploy): karb-agent unit, example config, docs; built in the release image (#191)`.

### Task 6: `fleet` module: entity + storage

**Files:**
- Create: `crates/modules/fleet/{Cargo.toml,module.toml,src/lib.rs,src/store.rs,src/tests.rs}`
- Modify: `crates/modules/all/Cargo.toml` and `crates/modules/all/src/lib.rs` (push `karb_module_fleet::Fleet` after `Crm`)

**Interfaces:**
- Consumes (Task 1): `StatusReport`.
- Produces:
  - Entity `CustomerSite` (`TYPE = "fleet_customer_site"`; `x-section` same as CRM, label «سایت‌های مشتری»). Fields:
    - `site_id: String` (the `karb-ctl` id);
    - `host_id: String`;
    - `business_id: Option<String>` (a link to `crm_business`, the same widget CRM uses for `business_id`);
    - `brand: Brand` (enum `karbaft|houshkar|aiautobiz`, labels «کاربافت», «هوشکار», «ای‌آی‌اتوبیز»);
    - `domain: String`;
    - `notes: Option<String>`.

    No personal data fields.
  - Table via `m.setup(sql)`: `fleet_host_report(host_id TEXT PRIMARY KEY, received_at TEXT NOT NULL, ok INTEGER NOT NULL, error TEXT, report_json TEXT)`.
  - `#[async_trait] pub trait FleetStore: Send + Sync { async fn record_ok(&self, host_id: &str, at: &str, report: &StatusReport) -> anyhow::Result<()>; async fn record_err(&self, host_id: &str, at: &str, error: &str) -> anyhow::Result<()>; async fn latest(&self) -> anyhow::Result<Vec<HostRow>>; }`
  - `pub struct HostRow { host_id, received_at, ok: bool, error: Option<String>, report: Option<StatusReport>, last_ok_at: Option<String> }`
  - `SqliteFleetStore::new(pool)`. `record_err` keeps the previous `report_json` and `last_ok_at`, so the UI can show "last seen".

- [ ] **Step 1:** Failing tests in `src/tests.rs` (testkit, as in CRM):
  - `entity_registers`
  - `record_ok_then_latest`
  - `report_replaces_previous_sites` (report A with sites x,y; then report B with x only → latest has x only)
  - `record_err_keeps_last_ok` (ok then err → `ok=false`, `error` set, `report` still the last ok, `last_ok_at` = the first time)
- [ ] **Step 2:** Run `cargo test -p karb-module-fleet`. Expected: FAIL.
- [ ] **Step 3:** Implement, following `crates/modules/crm/src/lib.rs` for the entity and registration.
- [ ] **Step 4:** Run `cargo test -p karb-module-fleet && cargo test -p karb-server --locked` (module wiring). Expected: PASS.
- [ ] **Step 5:** Commit: `feat(fleet): customer_site entity and host-report store (#190)`.

### Task 7: Control-room config, transport, poller, API

**Files:**
- Modify: `crates/core/src/config.rs` (`pub control_room: Option<ControlRoomConfig>`), `crates/server/src/app.rs` (spawn the poller when configured, like `bale-link-poller` at line 197), `crates/server/src/api/mod.rs` (a `fleet` group)
- Create: `crates/server/src/fleet/{mod.rs,transport.rs,poller.rs}`, `crates/server/src/api/fleet.rs`, `crates/server/tests/fleet.rs`

**Interfaces:**
- Consumes: Task 1 (`SigningKey`, types), Task 6 (`FleetStore`, `SqliteFleetStore`).
- Produces:
  - `ControlRoomConfig`:
    - `signing_key_file: PathBuf` (PKCS#8 DER; relative paths resolve against `$CREDENTIALS_DIRECTORY` when set);
    - `poll_secs: u64` (default 300, min 30);
    - `stale_after_secs: u64` (default 900);
    - `hosts: Vec<FleetHost { id: String, base_url: url::Url, transport: String }>`, where `transport` is only `"http"` in v1, and anything else is refused at load with a message naming the host.
  - `#[async_trait] pub trait Transport: Send + Sync { async fn get(&self, host: &FleetHost, path: &str) -> Result<Vec<u8>, TransportError>; }` with `TransportError::{Unreachable(String), Auth, Status(u16), Decode(String)}`
  - `HttpTransport` (reqwest, 10 s timeout, signs each request with `fleet_proto`).
  - `pub async fn poll_once(t: &dyn Transport, store: &dyn FleetStore, hosts: &[FleetHost], now: &str)`: for each host, call `GET /v1/status`, then `record_ok` or `record_err` with the error kind (`unreachable`, `auth`, `http <code>`, `decode`).
  - The supervised task `"fleet-poller"` calls `poll_once` every `poll_secs`.
  - API: `GET /v1/fleet/status` (permission `fleet:read`, as admin has `*:*`) returns `{ stale_after_secs, hosts: [HostRow…] }`.

- [ ] **Step 1:** Failing tests in `crates/server/tests/fleet.rs`, with a fake `Transport`:
  - `poll_records_ok`
  - `unreachable_host_records_error_keeps_last_ok`
  - `skewed_agent_is_host_error` (the fake returns `Auth` → the row has `error = "auth"`, the sites are untouched)
  - `config_refuses_unknown_transport`
  - `config_without_control_room_spawns_no_poller` (no `fleet-poller` in the task board)
  - `fleet_status_requires_login` (401 without a session)
  - An end-to-end test `http_transport_against_real_agent`: start the `karb-agent` router (dev-dependency on `karb-agent`) on `127.0.0.1:0`, with a fake `Ops`; `HttpTransport` with the matching key → `record_ok` with 2 sites.
- [ ] **Step 2:** Run `cargo test -p karb-server --test fleet`. Expected: FAIL.
- [ ] **Step 3:** Implement. The signing key is read once at startup; a failure to read it refuses to start (error names the config key, not the path's content).
- [ ] **Step 4:** Run `cargo test -p karb-server --locked && cargo test -p karb-server --locked --no-default-features && cargo clippy --workspace --all-targets -- -D warnings`. Expected: PASS.
- [ ] **Step 5:** Commit: `feat(server): control-room fleet poller over a signed transport, /v1/fleet/status (#190)`.

### Task 8: Dashboard page «سایت‌های مشتری»

**Files:**
- Create: `web/dashboard/src/routes/fleet/{+page.svelte,menu.ts,fleet.test.ts}`, `web/dashboard/src/lib/api/fleet.ts`, `web/dashboard/src/lib/messages/fleet.ts`
- Modify: the menu registry the other `menu.ts` files feed (follow `routes/outbox/menu.ts`).

**Interfaces:**
- Consumes (Task 7): `GET /v1/fleet/status`.
- Produces: page `/admin/fleet`:
  - one card per host: the host id, a «آخرین گزارش» relative time, and an error badge if `!ok`;
  - a table of its sites: site, domain, «نسخه», «آماده» (`آماده` / `آماده نیست`), «آخرین پشتیبان» (Jalali + age), «آخرین نسخهٔ بیرون از سرور».
  - A host is stale when `now − last_ok_at > stale_after_secs`: label «بی‌خبر» plus the age.
  - Empty state «هنوز سروری گزارش نداده است.»
  - Menu label «سایت‌های مشتری», in the same section as CRM.

- [ ] **Step 1:** Failing vitest tests in `fleet.test.ts` (follow `outbox.test.ts`):
  - `renders sites per host`
  - `stale host shows silence label` (last_ok 20 min ago, `stale_after_secs` 900 → «بی‌خبر»)
  - `host error shows badge not red sites` (ok=false, error "auth" → badge; site rows from the last ok report, dimmed)
  - `empty state`
- [ ] **Step 2:** Run `pnpm -C web/dashboard test fleet`. Expected: FAIL.
- [ ] **Step 3:** Implement with the existing components (`PageHeader`, `Badge`, `EmptyState`, `ErrorPanel`, `Skeleton`, `Ltr`, `jalali`, `faDigits`).
- [ ] **Step 4:** Run `pnpm -C web/dashboard test && pnpm -C web/dashboard check`. Expected: PASS.
- [ ] **Step 5:** Commit: `feat(dashboard): customer sites page from fleet status (#190)`.

---

**PR grouping:**
- PR A: Tasks 1–5 (agent side).
- PR B: Tasks 6–8 (control room).

Each PR is merged after green CI. Production steps 1–4 of the RFC are **not** in this plan; each needs the founder's go.
