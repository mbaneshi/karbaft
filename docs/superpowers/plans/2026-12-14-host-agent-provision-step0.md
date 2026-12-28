# Host agent: provision, job, suspend, resume (step 0, code only) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The control room can ask a host to create a site from `{site, pack, release?, business name, city}`, follow the job to `ready`, send the owner a one-time setup link, and suspend or resume a site it created, with no production change.

**Architecture:** The agent (unprivileged) validates a signed request and writes a job file plus a separate free-text file into a spool. A root systemd path unit starts a bash job runner that re-validates the file, runs a preflight, allocates name and port under a lock, and drives `karb-ctl` and `karb` as the site's user, writing a state file the agent's `job` verb reads. The control room (the `fleet` module in karbaft.ir) records requests, waits for the founder's accept, posts the job, polls it and sends the setup link by SMS.

**Tech Stack:** Rust (axum, serde, ring via `karb-fleet-proto`), bash for root (`#!/usr/bin/bash -p`, like `deploy/karb-agent-ops`), systemd path/service units, SQLite.

**Spec:** `docs/superpowers/specs/2026-12-11-host-agent-wireguard-rfc.md` §10, with the founder's answers in §10.8 (FD-48). Protocol: §9 of the same file.

## Global Constraints

- The agent gains **no sudo right**: `deploy/karb-agent.sudoers` stays byte-for-byte as it is (one line, `… karb-agent-ops status`).
- Root never reads free text. Business name and city live only in the vars file, read by `karb pack apply --vars` running as the site's user.
- Job file keys and patterns (runner and agent both enforce): `id` `^[0-9a-f]{32}$`; `verb` one of `provision|suspend|resume`; `site` `^[a-z][a-z0-9-]{2,30}$` and not in the reserved list; `pack` `^[a-z][a-z0-9-]{1,30}$` and a directory `$PACKS_DIR/<pack>` exists; `release` (optional) `^[a-z0-9][a-z0-9.-]{0,31}$` and `$RELEASES_DIR/<release>` exists. Unknown key, repeated key, or a value that does not match: refuse the whole job.
- Job file checks: regular file, not a symlink, link count 1, owner = the agent's uid, size ≤ 1024 bytes. Vars file: same checks, ≤ 2048 bytes.
- The caller never supplies host, port, path or zone. Port: lowest free in `PROVISION_PORT_MIN..PROVISION_PORT_MAX`; address `<site>.<PROVISION_ZONE>`; both from root-owned `/etc/karb/ctl.env`.
- Host limits in `ctl.env`: `PROVISION_MAX_SITES`, `PROVISION_MIN_FREE_MB`, `PROVISION_MAX_JOBS_PER_HOUR`, `PROVISION_MAX_JOBS_PER_DAY`, `SPOOL_MAX_FILES`. One job at a time (`flock` on `/var/lib/karb-agent/runner.lock`).
- Steps reported, in order: `queued`, `allocated`, `provisioned`, `pack_applied`, `owner_created`, `ready`; or `failed` with the step name. The state file holds no personal data and no token.
- Preflight runs before anything changes; a failure after preflight stops, keeps everything, never retries, never deletes.
- `suspend`/`resume` act only on sites listed in `/var/lib/karb-agent/provisioned` (sites the runner created). Nothing is deleted.
- The setup token is a credential: never logged, never in the state file, returned once by `job` and then removed; the phone number never reaches the host.
- The free-subdomain throttle lives in the control room: at most 1 request per phone number per 24 h.
- Kernel = `crates/core/src` and `crates/core/migrations` (`.github/workflows/core-change.yml`). Only Task 6 touches it: its PR needs the founder's `core-change` label. F20 budget is 24,500 lines with about 40 left (FD-44): Task 6 must report its line count before merging.

## Review Focus

1. **Two requests with the same job id** (a retry after a timeout) must give one job and one site, not two: agent returns `202` with the existing id; runner skips an id that already has a state file. Test in Tasks 2 and 4.
2. **A job file appearing while the runner is busy** must not be lost: the service loops until the spool is empty. Test in Task 4 (`two jobs queued, both done in order`).
3. **A Persian business name with quotes, `$`, backticks or `{{city}}`** must land in the site's text exactly and never reach a shell (a newline is refused at the agent). Test in Task 5 (`vars_text_is_data`) and Task 4 (runner never reads the vars file: grep test on the script).
4. **Suspending a hand-provisioned customer site** (sample-customer-4) must be refused. Test in Task 4.
5. **The setup-link SMS fails to send**: the token must not be stored anywhere; the site is marked `link_failed` for a person to handle. Test in Task 8.

---

### Task 1: Protocol types for the four verbs

**Files:**
- Modify: `crates/fleet-proto/src/types.rs`, `crates/fleet-proto/src/lib.rs`
- Test: `crates/fleet-proto/tests/types.rs` (create)

**Interfaces:**
- Produces:
  - `pub struct ProvisionRequest { job_id: String, site: String, pack: String, release: Option<String>, business_name: String, city: String }`
  - `pub struct SiteJobRequest { job_id: String, site: String }` (suspend and resume)
  - `pub struct JobAccepted { job_id: String }`
  - `pub struct JobState { job_id: String, verb: String, steps: Vec<String>, failed_step: Option<String>, setup_token: Option<String> }`
  - `pub fn valid_job_id(s: &str) -> bool`, `pub fn valid_site(s: &str) -> bool`, `pub fn valid_pack(s: &str) -> bool`, `pub fn valid_release(s: &str) -> bool` (patterns from Global Constraints)
  - `pub const MAX_FREE_TEXT: usize = 100` (chars, business name and city)

- [ ] **Step 1: Write failing tests** `patterns_match_the_rfc` (accepts `sample-customer-6`, `sample-customer-4-clinic`; refuses `ab`, `-x`, `A1`, 31+ chars, `../x`), `job_state_round_trips`, `setup_token_absent_serialises_without_field` (`#[serde(skip_serializing_if = "Option::is_none")]`).
- [ ] **Step 2: Run** `cargo test -p karb-fleet-proto` → FAIL (missing items).
- [ ] **Step 3: Implement** the types (derive `Debug, Clone, PartialEq, Serialize, Deserialize`; unknown fields tolerated as in the existing types) and the four validators (plain byte checks, no regex crate).
- [ ] **Step 4: Run** `cargo test -p karb-fleet-proto` → PASS.
- [ ] **Step 5: Commit** `feat(fleet-proto): provision, job, suspend and resume types (#191)`.

### Task 2: Agent verbs and the spool

**Files:**
- Create: `crates/agent/src/spool.rs`
- Modify: `crates/agent/src/verbs.rs`, `crates/agent/src/lib.rs`, `crates/agent/src/config.rs`, `deploy/agent.toml.example`
- Test: `crates/agent/tests/spool.rs` (create), existing router tests

**Interfaces:**
- Consumes: Task 1 types and validators.
- Produces:
  - Verbs in `VERBS`: `provision` (`POST /v1/provision`, `Lifecycle`), `suspend` (`POST /v1/suspend`, `Lifecycle`), `resume` (`POST /v1/resume`, `Lifecycle`), `job` (`GET /v1/job?id=`, `Read`). Routes exist only when listed in `allowed_verbs`.
  - `Config` gains `spool_dir: PathBuf` (default `/var/lib/karb-agent/jobs`), `state_dir: PathBuf` (default `/var/lib/karb-agent/state`), `result_dir: PathBuf` (default `/var/lib/karb-agent/results`).
  - `pub struct Spool { dir, state_dir, result_dir }` with `fn submit(&self, verb: &str, req) -> Result<String, SpoolError>` and `fn read(&self, job_id: &str) -> Result<Option<JobState>, SpoolError>`.
  - `SpoolError::{Invalid, Full, Io}` → `422`, `503`, `502` (problem+json, no detail).
- [ ] **Step 1: Write failing tests**: `provision_writes_job_and_vars_files` (files `<id>.job` and `<id>.vars`, mode 0600, exact `key=value` lines in fixed order); `same_job_id_twice_is_one_job` (second call returns 202, files unchanged); `invalid_site_is_422_and_writes_nothing`; `free_text_over_100_chars_is_422`; `free_text_with_newline_is_422` (vars values are single-line); `job_returns_token_once` (state `ready` + result file → token in body; second `job` call → no token, result file gone); `job_unknown_id_is_404`; `registry_has_lifecycle_verbs` (replaces the "all verbs are reads" assertion in `verbs.rs`).
- [ ] **Step 2: Run** `cargo test -p karb-agent` → FAIL.
- [ ] **Step 3: Implement** `Spool::submit`: write to `.<id>.tmp` with `O_CREAT|O_EXCL`, `fsync`, rename to final name (vars file first, job file last, so the runner never sees a job without its vars). Refuse with `Full` when the spool holds ≥ 64 files (agent-side mirror of `SPOOL_MAX_FILES`). `read`: parse the runner's state file (`key=value`: `verb`, `steps` comma list, `failed`), attach and then delete `<result_dir>/<id>.token` if present.
- [ ] **Step 4: Run** `cargo test -p karb-agent` and `cargo clippy -p karb-agent --all-targets -- -D warnings` → PASS.
- [ ] **Step 5: Commit** `feat(agent): provision, suspend, resume and job verbs through a spool (#191)`.

### Task 3: karb-ctl suspend and resume

**Files:**
- Modify: `deploy/karb-ctl` (new `cmd_suspend`, `cmd_resume`; usage text), `deploy/traefik/` (add `paused.html` and its route template if a static page needs one)
- Test: `deploy/test-ctl.sh`

**Interfaces:**
- Produces: `karb-ctl suspend <site>`: stop `karb@<site>`, replace the site's route file with one that serves the static paused page (same `Host()` rule); `karb-ctl resume <site>`: restore the route written by `write_route`, start the unit, `wait_ready`. Both refuse a site not in `instances` or not provisioned. Neither touches the database or backups.
- [ ] **Step 1: Write failing checks** in `test-ctl.sh`: `suspend stops the unit and serves the paused route`, `resume restores the route and starts the unit`, `suspend of an unknown site fails`, `suspend leaves the data dir untouched`.
- [ ] **Step 2: Run** `bash deploy/test-ctl.sh` → FAIL.
- [ ] **Step 3: Implement**, reusing `lookup`, `route_file`, `write_route`, `wait_ready`.
- [ ] **Step 4: Run** `bash deploy/test-ctl.sh` and `shellcheck deploy/karb-ctl` → PASS.
- [ ] **Step 5: Commit** `feat(deploy): karb-ctl suspend and resume, data untouched (#191)`.

### Task 4: The root job runner and its refusal suite

**Files:**
- Create: `deploy/karb-job-runner` (bash, root, `#!/usr/bin/bash -p`, install constants as in `karb-agent-ops`), `deploy/karb-job-runner.path`, `deploy/karb-job-runner.service`, `deploy/test-job-runner.sh`
- Modify: `deploy/README.md` (install section; the `ctl.env` keys of Global Constraints), `.github/workflows/ci.yml` (add `bash deploy/test-job-runner.sh` and the new files to `shellcheck`, in the `deploy` job)

**Interfaces:**
- Consumes: Task 2 file formats; Task 3 `karb-ctl suspend|resume`; Task 5 `karb pack apply --vars`; Task 6 `karb user create-owner --setup-link`.
- Produces: state file `<state_dir>/<id>` (`verb=…`, `steps=queued,allocated,…`, `failed=<step>`), owned by root, mode 0644; token file `<result_dir>/<id>.token`, chowned to the agent user, mode 0600; `/var/lib/karb-agent/provisioned` (one site per line).
- Flow for `provision`, in this order: file checks → strict parse → preflight (name not in `instances` and not reserved, port free in range, `$PACKS_DIR/<pack>` exists, release pointer exists (`$RELEASES_DIR/<release>` or `$RELEASES_DIR/new-sites`), free disk ≥ `PROVISION_MIN_FREE_MB`, site count < `PROVISION_MAX_SITES`, jobs in the last hour/day under the caps) → under `flock`: append `site site.<zone> port` to `instances` (`allocated`) → `karb-ctl provision` (`provisioned`) → `karb pack apply <pack> --vars <vars file>` as the site user (`pack_applied`) → `karb user create-owner owner --setup-link` as the site user, token to the result file (`owner_created`) → readiness (`ready`) → append to `provisioned`, delete the job and vars files.
- [ ] **Step 1: Write failing checks** in `test-job-runner.sh` (temporary root, stub `karb-ctl`, stub `karb`, as `test-agent-ops.sh` does): wrong owner; symlink; hard link; 1025-byte file; unknown key; repeated key; bad site; reserved site; taken site; unknown pack; unknown release; host full (`PROVISION_MAX_SITES`); low disk; rate limit (hour and day); spool over `SPOOL_MAX_FILES`; `suspend` on a site not in `provisioned` refused; `same id twice → one site`; `two jobs queued, both done in order`; `failure after preflight leaves inventory and unit, writes failed=<step>, no retry`; `runner never reads the vars file` (`grep` the script: the vars path appears only as an argument to `karb pack apply`); shipped-file checks (shebang, `R=''`, uid 0, no `eval`, sudoers file unchanged).
- [ ] **Step 2: Run** `bash deploy/test-job-runner.sh` → FAIL.
- [ ] **Step 3: Implement** the runner and the units: `.path` with `PathChanged=/var/lib/karb-agent/jobs` and `MakeDirectory=no`; `.service` `Type=oneshot`, runs the runner, which loops `while a *.job file exists` taking the oldest first.
- [ ] **Step 4: Run** `bash deploy/test-job-runner.sh`, `shellcheck deploy/karb-job-runner deploy/test-job-runner.sh`, `systemd-analyze verify deploy/karb-job-runner.*` (if available) → PASS.
- [ ] **Step 5: Commit** `feat(deploy): root job runner with preflight and refusal suite (#191)`.

### Task 5: `karb pack apply --vars`

**Files:**
- Modify: `crates/server/src/main.rs` (`PackCommand::Apply` gains `--vars <path>`), `crates/server/src/pack.rs` (`apply` takes `vars: &PackVars`)
- Test: `crates/server/tests/pack_vars.rs` (create)

**Interfaces:**
- Produces: `pub struct PackVars { business_name: Option<String>, city: Option<String> }`, `pub fn PackVars::from_file(path: &Path) -> anyhow::Result<PackVars>` (only these two keys; each ≤ 100 chars, no control characters, refusing anything else); placeholders `{{business_name}}` and `{{city}}` replaced in pack page and post text before apply; without `--vars`, or with a key missing, a placeholder is replaced by the empty string, so packs must read well either way (default-value syntax is out of scope).
- [ ] **Step 1: Write failing tests**: `vars_fill_placeholders`; `vars_text_is_data` (a name containing `'`, `"`, `` ` ``, `$(x)`, `{{city}}` lands verbatim and is not re-expanded); `unknown_key_is_refused`; `over_100_chars_is_refused`; `dry_run_shows_filled_text`.
- [ ] **Step 2: Run** `cargo test -p karb-server --test pack_vars` → FAIL.
- [ ] **Step 3: Implement** a single-pass replacement (no recursive expansion).
- [ ] **Step 4: Run** the test and the existing `pack_targets` tests → PASS.
- [ ] **Step 5: Commit** `feat(server): pack apply --vars fills the business name and city (#201)`.

### Task 6: One-time owner setup link (kernel, needs `core-change`)

**Files:**
- Create: `crates/core/migrations/<next>_setup_link.sql` (number = next free on `dev` when the task starts; #211 adds one)
- Modify: `crates/core/src/auth.rs`, `crates/server/src/main.rs` (`user create-owner`), `crates/server/src/api/auth.rs` (`POST /v1/auth/setup`), dashboard route `web/dashboard/src/routes/setup/+page.svelte`
- Test: `crates/core/tests/setup_link.rs`, `crates/server/tests/setup_link_api.rs`, a dashboard e2e screenshot pair

**Interfaces:**
- Produces: table `setup_link(token_hash TEXT PRIMARY KEY, user_id TEXT NOT NULL, expires_at TEXT NOT NULL)`; `pub async fn issue_setup_link(pool, user_id: &str, ttl: Duration) -> anyhow::Result<String>` (returns the token; stores only its hash); `pub async fn redeem_setup_link(pool, token: &str, new_password: &str) -> Result<(), AuthError>` (one use, expired → `AuthError::Expired`); CLI `karb user create-owner <username> --setup-link` prints the token on stdout and nothing else; TTL 72 hours.
- [ ] **Step 1: Write failing tests**: `link_works_once`, `expired_link_is_refused`, `token_is_stored_hashed`, `api_setup_sets_password_then_login_works`, `token_never_in_event_log` (K-style probe on `event_log` and `audit`).
- [ ] **Step 2: Run** the tests → FAIL.
- [ ] **Step 3: Implement**, reusing `PasswordGate` and the session token hashing already in `auth.rs`.
- [ ] **Step 4: Run** `cargo test -p karb-core --test setup_link`, `cargo test -p karb-server --test setup_link_api`, `cargo test -p karb-core --test architecture` (F20) → PASS. If F20 fails, stop and ask the founder: raise the budget, or move code out.
- [ ] **Step 5: Commit** `feat(auth): one-time owner setup link (#201)`; the PR body explains why this is kernel and asks for `core-change`.

### Task 7: Signed POST in the control room's transport

**Files:**
- Modify: `crates/server/src/fleet/transport.rs`
- Test: existing transport tests in the same file

**Interfaces:**
- Produces: `async fn post(&self, host: &FleetHost, path: &str, body: &[u8]) -> Result<Vec<u8>, TransportError>` on `Transport`; the body is covered by the signature (`string_to_sign` already hashes it); `202` counts as success.
- [ ] **Step 1: Write failing test** `post_signs_the_body` (agent-side `verify` accepts it; a changed body is refused).
- [ ] **Step 2: Run** `cargo test -p karb-server fleet::transport` → FAIL.
- [ ] **Step 3: Implement** alongside `get`, sharing its signing helper.
- [ ] **Step 4: Run** → PASS.
- [ ] **Step 5: Commit** `feat(control-room): signed POST to the host agent (#191)`.

### Task 8: Site requests in the control room

**Files:**
- Modify: `crates/modules/fleet/src/lib.rs` (new entity), `crates/modules/fleet/src/store.rs`
- Create: `crates/modules/fleet/src/request.rs` (commands), `crates/server/src/fleet/jobs.rs` (the job follower, run by the existing poller task)
- Test: `crates/modules/fleet/src/tests.rs`, `crates/server/tests/fleet_jobs.rs`

**Interfaces:**
- Consumes: Task 7 `post`; Task 1 types; the `sms` capability (`notify` path already used for owner alerts).
- Produces:
  - Entity `SiteRequest` (`fleet_site_request`): `site`, `pack`, `release: Option`, `business_name`, `city`, `phone`, `consent: bool`, `host_id`, `state` (`requested|accepted|provisioning|ready|failed|link_failed|suspended`), `job_id: Option`, `failed_step: Option`. `phone` and `business_name` are personal data: listed in retention like leads.
  - Commands: `fleet.site.request` (refuses a second request for the same phone within 24 h; refuses `consent = false`); `fleet.site.accept` (founder only, `Ask` for agents; generates the job id, posts `/v1/provision`, sets `accepted`); `fleet.site.suspend` / `fleet.site.resume` (only for requests in `ready`/`suspended`).
  - Job follower: for each request in `accepted|provisioning`, `GET /v1/job?id=`; on `ready` with a token, send the link `https://<site>.<zone>/setup?token=…` by SMS **directly**, never storing the token; on send failure set `link_failed`.
- [ ] **Step 1: Write failing tests**: `second_request_same_phone_within_24h_is_refused`; `request_without_consent_is_refused`; `accept_posts_provision_once` (a repeated accept reuses the job id); `ready_sends_link_and_stores_no_token` (scan every table for the token string); `sms_failure_sets_link_failed`; `failed_job_records_the_step`.
- [ ] **Step 2: Run** the tests → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p karb-module-fleet` and `cargo test -p karb-server --test fleet_jobs` → PASS.
- [ ] **Step 5: Commit** `feat(control-room): site requests, accept, and the setup link (#201)`.

### Task 9: "Make demo" in the dashboard

**Files:**
- Create: `web/dashboard/src/routes/fleet/requests/+page.svelte`
- Modify: dashboard menu (control-room section), `web/dashboard/src/lib/messages.ts`
- Test: `web/dashboard/e2e/fleet-requests.spec.ts` (screenshots 360/1280, light/dark, axe)

**Interfaces:**
- Consumes: Task 8 commands through `/v1/commands`.
- Produces: a form («ساخت دمو»: site name, pack, business name, city, phone, consent tick) that calls `fleet.site.request`; a list of requests with state, failed step, and «تأیید» (`fleet.site.accept`), «توقف» / «ادامه» (suspend, resume) buttons; Persian copy only, from the kit's components.
- [ ] **Step 1: Write the failing e2e spec** with API fixtures for each state.
- [ ] **Step 2: Run** `pnpm -C web/dashboard e2e:docker fleet-requests` → FAIL.
- [ ] **Step 3: Implement** with existing kit components.
- [ ] **Step 4: Run** `pnpm -C web/dashboard check && pnpm -C web/dashboard e2e:update` (Docker) and look at every new screenshot → PASS.
- [ ] **Step 5: Commit** `feat(dashboard): make a demo site from the control room (#194, #201)`.

## Out of scope

Installing anything on a host (tunnel, agent release, runner, units, the new `ctl.env` keys on the host) is RFC §10.6 steps 1–2 and needs the founder's go, step by step.

## Pull requests

1. Tasks 1–2 (`karb-fleet-proto`, `karb-agent`).
2. Tasks 3–4 (deploy scripts and units).
3. Task 5 (`karb pack apply --vars`).
4. Task 6 (kernel; `core-change`).
5. Tasks 7–9 (control room and dashboard).

PRs 1, 2, 3 and 4 are independent; 5 needs 1. Nothing is installed on a host by any of them.
