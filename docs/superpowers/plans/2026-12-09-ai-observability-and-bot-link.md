# AI observability and bot link (site side) Implementation Plan

> **Status: executed, merged in #127.** The checkboxes below were not ticked during execution; the merged PR is the record. Names are from before FD-33 (`ground` → `karb`).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Every AI call on a site leaves an inspectable, content-free telemetry row; a signed-in user can link a chat identity to the site and talk to the agent through a bot-only token, replay-safe and wallet-gated.

**Architecture:** Engine-neutral additions to `ground-core` (`ai_invocation`, `bot_turn`, `chat_link` tables; `agent::telemetry`, `bot_link` modules; `run_bot_turn`) and a new `/v1/bot/*` route group plus `/v1/ai/invocations` in `ground-server`, with two small dashboard sections. The hub (separate plan, PR 2) is the only client of the bot routes.

**Tech Stack:** Rust 2024, sqlx/SQLite, axum, SvelteKit 5 + vitest.

**Spec:** `docs/superpowers/specs/2026-12-09-bale-hub-and-ai-observability-design.md` (§3, §5, §7, §8, §10). Sibling plans: `2026-12-09-bale-hub.md` (consumes this PR's routes), `2026-12-09-brand-identity-v1.md` (independent).

## Global Constraints

- Engine stays neutral (FD-24): no "Karbaft", no "Bale" in `ground-core` or `ground-server` types, names or comments; the link stores an opaque `external_ref`.
- Telemetry holds **no prompt or reply content**; content stays in `agent_message` (90-day retention, S2-R4).
- The bot token authorises only `POST /v1/bot/chat`. The actor is `Actor::agent_for(linked user)`: it never holds `changeset:*`, and approval stays on the dashboard (ADR 0016).
- Secrets (bot token, provider keys, link codes) never appear in logs, errors, events or API responses other than the one-time redeem response. Store only `token_hash`/`code_hash` (same hashing as `auth::token_hash`).
- Money is integer rials; the ledger stays the financial truth. `customer_charge_rial` is what the wallet **actually debited**; `list_price_rial` is `prices.ai_charge(usage)`.
- Migrations: next free numbers after 0018 are `0019` and `0020`; renumber if `dev` moved, and refresh `docs/upgrade-fixture.md` seed rows for every new table (H0-15).
- `(turn_ref, call_index)` is unique. Telemetry retention 400 days; `bot_turn` swept at 90 days with `agent_message`.
- Link codes: `<site>-<6 digits>`, 10 minutes, single use; redeem misses are rate-limited (5 per `external_ref` and 20 per site per 10 min, `RateLimiter` from `forms.rs`). Links expire in 30 days, one active link per user and per `external_ref`; re-redeem replaces the old link and rotates the token.
- Bot routes accept requests with neither `Origin` nor `Sec-Fetch-Site` (server-to-server); do not weaken `origin::same_origin`.
- `[bot] require_wallet` (default true): `chat` answers 409 `wallet_required` when there is no wallet row.

## Review Focus

- A `turn_ref` replayed by a **different** user: must not return the first user's reply (key is `owner_sub:turn_ref`).
- A turn that crashed mid-way (`running` row, no reply): the retry with a new ref must work; a failed turn must delete its own `running` row.
- Telemetry/log leakage: a prompt containing a phone number or token-like string must appear in no `ai_invocation` column and no captured log line.
- Two links to one site user, or one `external_ref` redeeming two users' codes: the old link must die, never coexist.
- A revoked, expired or password-reset link used on `chat`: 401, no model call, no charge.
- Wallet with less than `ai_hold_rial`: `insufficient_funds` row written, balance unchanged and never negative.

---

### Task 0: Issue, worktree, branch

**Files:** none.

- [ ] **Step 1:** File the issue with `claude-issue new ai-observability-bot-link` then `claude-issue file ai-observability-bot-link` (read `~/.claude/docs/claude-issue.md` first); body links the spec and this plan.
- [ ] **Step 2:** Create worktree `.worktrees/feat-ai-observability` off `dev`, branch `feat/ai-observability-bot-link`; copy `.sid-identity` and `.envrc`, run `direnv allow .`.
- [ ] **Step 3:** Copy the two docs (`spec`, `this plan`) in as the first commit of the branch: `docs: spec and plan for AI observability and bot link`.

### Task 1: Telemetry and replay tables

**Files:**
- Create: `crates/core/migrations/0019_ai_observability.sql`
- Modify: `crates/core/tests/upgrade_fixture.rs` (add rows for both tables to `ROWS`), `crates/core/tests/fixtures/upgrade_seed.sql` (regenerate), `crates/core/src/retention.rs`
- Test: `crates/core/tests/ai_observability.rs` (new)

**Interfaces:**
- Produces: tables `ai_invocation(id, at, turn_ref, call_index, conversation_id, actor_sub, agent_sub, provider NULL, model NULL, prompt_tokens NULL, completion_tokens NULL, cached_tokens NULL, reasoning_tokens NULL, estimated_cost_rial NULL, actual_cost_rial NULL, list_price_rial, customer_charge_rial, currency DEFAULT 'IRR', latency_ms NULL, status CHECK ok|error, error_category NULL, tool_call_names JSON, UNIQUE(turn_ref, call_index))` with update/delete triggers like `ledger_entry`; `bot_turn(key PK, conversation_id, state CHECK running|done, reply_seq NULL, changeset_id NULL, at)`.

- [ ] **Step 1: Write failing tests** in `ai_observability.rs`: `ai_invocation_is_append_only` (UPDATE and DELETE abort with "append-only"); `ai_invocation_turn_call_unique`; `retention_sweeps_bot_turn_after_90_days`.
- [ ] **Step 2:** Run `cargo test -p ground-core --test ai_observability` — expect FAIL (no table).
- [ ] **Step 3:** Write the migration. The UPDATE trigger always aborts. The DELETE trigger aborts unless the row is older than 400 days, compared as text in the exact format `clock::to_db` writes (check that format first; a `datetime('now')` comparison would mis-order the `T`/space separator). Extend `retention::sweep` and its report with `bot_turns: u64` (delete `bot_turn` older than `AGENT_MESSAGE_DAYS`) and `ai_invocations: u64` (delete rows older than 400 days). Add `telemetry_older_than_400_days_can_be_swept` and `telemetry_younger_than_400_days_cannot_be_deleted`.
- [ ] **Step 4:** Update fixture rows and regenerate: `cargo test -p ground-core --test upgrade_fixture -- --ignored regenerate`; run `cargo test -p ground-core` — PASS.
- [ ] **Step 5: Commit** `feat(core): ai_invocation and bot_turn tables with retention`.

### Task 2: Record every invocation in `run_turn`

**Files:**
- Create: `crates/core/src/agent/telemetry.rs`
- Modify: `crates/core/src/agent/mod.rs`, `crates/core/src/agent/turn.rs` (call sites near the hold/complete/capture block), `crates/core/src/wallet.rs`
- Test: `crates/core/tests/agent_turn.rs` (extend)

**Interfaces:**
- Produces in `wallet.rs`: `pub async fn charged_for_hold(pool: &SqlitePool, hold: HoldId) -> Result<i64, WalletError>` (sum of `capture` + `adjust` ledger rows with that `hold_id`).
- Produces in `telemetry.rs`: `pub enum InvStatus { Ok, Error }`, `pub enum ErrorCategory { Auth, Quota, Unavailable, InsufficientFunds, Other }`, `pub struct Invocation { turn_ref: String, call_index: i64, conversation_id: String, actor_sub: String, agent_sub: String, provider: Option<String>, model: Option<String>, prompt_tokens: Option<i64>, completion_tokens: Option<i64>, cached_tokens: Option<i64>, reasoning_tokens: Option<i64>, estimated_cost_rial: Option<i64>, list_price_rial: i64, customer_charge_rial: i64, latency_ms: Option<i64>, status: InvStatus, error_category: Option<ErrorCategory>, tool_call_names: Vec<String> }`, `pub async fn record(pool: &SqlitePool, clock: &dyn Clock, row: &Invocation) -> anyhow::Result<()>`, `pub struct InvocationFilter { status: Option<InvStatus>, conversation_id: Option<String>, since: Option<String>, limit: i64 }`, `pub async fn list(pool: &SqlitePool, f: &InvocationFilter) -> anyhow::Result<Vec<Invocation>>`.

- [ ] **Step 1: Write failing tests** in `agent_turn.rs`: `turn_writes_one_invocation_per_model_call` (script 2 calls; rows have `call_index` 0,1, tokens, provider "fake", `customer_charge_rial` equal to the ledger capture sum); `failed_provider_call_writes_error_row_and_releases_hold` (scripted `CapabilityError::Quota` → `error_category = quota`, hold released, no capture); `insufficient_funds_writes_row_without_model_call` (wallet topped up below `ai_hold_rial`; `FakeAi.seen` empty; `error_category = insufficient_funds`, tokens NULL); `free_mode_records_zero_charge_with_list_price` (no wallet row: `customer_charge_rial = 0`, `list_price_rial > 0` with a price list); `invocation_rows_contain_no_prompt_text` (user text with a phone number and the word "SECRETWORD": dump every TEXT column of `ai_invocation`, assert neither appears).
- [ ] **Step 2:** `cargo test -p ground-core --test agent_turn` — expect FAIL.
- [ ] **Step 3:** Implement `charged_for_hold`, the module, and wire `run_turn`: measure `Instant` around `deps.ai.complete`, write the row after `capture` (not inside its transaction) and on every error branch; `turn_ref` is the existing per-turn id for `run_turn`. Map `CapabilityError` variants to `ErrorCategory` (`Unavailable`/timeouts → `Unavailable`, others → `Other`). Never store message content.
- [ ] **Step 4:** Run the same command plus `cargo test -p ground-core` — PASS.
- [ ] **Step 5: Commit** `feat(agent): record every ai invocation without content`.

### Task 3: Replay-safe `run_bot_turn`

**Files:**
- Modify: `crates/core/src/agent/turn.rs`, `crates/core/src/agent/mod.rs`, `crates/server/src/problem.rs`
- Test: `crates/core/tests/agent_turn.rs`

**Interfaces:**
- Consumes: Task 2 telemetry; `bot_turn` table.
- Produces: `pub async fn run_bot_turn(deps: &AgentDeps, ctx: &Ctx, conversation_id: Option<&str>, text: &str, turn_ref: &str) -> Result<TurnOutcome, AgentError>`; new `AgentError::TurnInProgress` (problem 409 `agent.turn_in_progress`). `run_turn` keeps its signature and delegates to a private `run_turn_inner(.., turn_ref: Option<String>)`.

- [ ] **Step 1: Write failing tests**: `same_turn_ref_twice_calls_model_once` (second call returns an equal `TurnOutcome`; `FakeAi.seen.len() == 1`; one `capture` ledger row; `agent_message` row count unchanged); `running_turn_ref_is_in_progress` (insert a `running` row, expect `TurnInProgress`); `failed_turn_deletes_its_running_row` (provider error, then the same ref succeeds); `other_user_cannot_replay_a_turn_ref` (user B with A's ref gets a fresh turn, never A's reply); `hold_ref_uses_the_given_turn_ref` (`wallet_hold.ref` starts `ai:<owner>:<turn_ref>:`).
- [ ] **Step 2:** Run — FAIL.
- [ ] **Step 3:** Implement: key is `"{owner_sub}:{turn_ref}"`, and that same key is the internal turn id for the whole turn (wallet hold refs `ai:{key}:{n}` and `ai_invocation.turn_ref`), so the telemetry-to-ledger join holds and one user's ref can never collide with another's; `INSERT ... ON CONFLICT DO NOTHING` inside `BEGIN IMMEDIATE`; `done` replays from `agent_message` at `reply_seq`; mark `done` with `reply_seq` and `changeset_id` after `store`.
- [ ] **Step 4:** `cargo test -p ground-core -p ground-server` — PASS.
- [ ] **Step 5: Commit** `feat(agent): idempotent bot turns keyed by owner and turn_ref`.

### Task 4: Chat link core

**Files:**
- Create: `crates/core/migrations/0020_chat_link.sql`, `crates/core/src/bot_link.rs`
- Modify: `crates/core/src/lib.rs`, `crates/core/src/auth.rs` (`pub async fn user_by_id`, factored out of `session_user`; `token_hash` made `pub(crate)`; call `bot_link::revoke_all_for_user` from `change_password`, `set_password`, `revoke_other_sessions`)
- Test: `crates/core/tests/bot_link.rs` (new), `crates/core/tests/upgrade_fixture.rs` (rows)

**Interfaces:**
- Produces: tables `chat_link_code(code_hash PK, user_id FK CASCADE, expires_at, used_at)`, `chat_link(id PK, user_id FK CASCADE, external_ref, token_hash UNIQUE, created_at, expires_at, revoked_at, last_used_at)` with partial unique indexes on `(user_id)` and `(external_ref)` where `revoked_at IS NULL`; `pub async fn issue_code(pool, clock: &dyn Clock, user_sub: &str, site_prefix: &str) -> anyhow::Result<IssuedCode>`; `pub async fn redeem(pool, clock: &dyn Clock, code: &str, external_ref: &str) -> Result<Redeemed, LinkError>` (`LinkError::{InvalidCode, Other}`); `pub async fn resolve(pool, clock: &dyn Clock, token: &str) -> anyhow::Result<Option<(String /*link_id*/, User)>>`; `pub async fn list(pool, user_sub) -> Vec<LinkInfo>`; `pub async fn revoke(pool, user_sub, link_id) -> anyhow::Result<bool>`; `pub async fn revoke_all_for_user(pool, user_sub) -> anyhow::Result<u64>`. `IssuedCode { code: String, expires_at: String }`, `Redeemed { token: String, link_id: String, expires_at: String }`.

- [ ] **Step 1: Write failing tests**: `code_is_single_use`; `expired_code_is_rejected`; `redeem_returns_token_once_and_stores_only_hash` (grep the DB file bytes for the token: absent); `new_redeem_replaces_old_link_for_same_user`; `same_external_ref_for_other_user_replaces_old_link`; `resolve_unknown_expired_revoked_return_none`; `password_change_set_and_other_session_revoke_kill_links`; `logout_and_session_expiry_keep_links`; `user_delete_cascades`; `resolve_returns_user_with_current_permissions` (change role after link, permissions follow).
- [ ] **Step 2:** Run `cargo test -p ground-core --test bot_link` — FAIL.
- [ ] **Step 3:** Implement per the Interfaces; codes are `format!("{prefix}-{:06}", rand)`, hashed over the digits-and-prefix string; tokens come from `auth::new_token`-style 32 random bytes; expiry 10 min (code) / 30 days (link).
- [ ] **Step 4:** `cargo test -p ground-core` — PASS (including `upgrade_fixture`).
- [ ] **Step 5: Commit** `feat(core): chat link codes, tokens and revocation`.

### Task 5: Bot and invocation routes

**Files:**
- Create: `crates/server/src/api/bot.rs`, `crates/server/src/api/ai_usage.rs`
- Modify: `crates/server/src/api/mod.rs` (two `pub mod` lines and two `GROUPS` entries), `crates/core/src/config.rs` (`#[serde(default)] pub bot: BotConfig { require_wallet: bool }`, default true, hand-checked like the other sections), `crates/server/src/app.rs` (a `bot_limits: Arc<BotLimits>` in `AppState` holding the two `RateLimiter`s), `deploy/site.toml.example`
- Test: `crates/server/tests/bot_api.rs` (new)

**Interfaces:**
- Consumes: Tasks 2–4.
- Produces (all under `/v1`): `POST /bot/link-codes` (cookie user with `agent:chat`) → `200 {code, expires_at}`; `POST /bot/links/redeem {code, external_ref}` (no auth, rate-limited) → `200 {token, link_id, expires_at}` / `404 bot.invalid_code` / `429`; `POST /bot/chat {conversation_id?, text, turn_ref}` with `Authorization: Bearer <token>` → `200 {reply, conversation_id, changeset_id, review_url}`; `409 wallet_required`; `409 agent.turn_in_progress`; `401` for unknown/expired/revoked token; `GET /bot/links`, `DELETE /bot/links/{id}` (cookie user, own links only); `GET /ai/invocations?status&conversation_id&since&limit` (`wallet:read`). `turn_ref` must match `^[A-Za-z0-9:_-]{1,64}$`; `text` 1–2000 chars, same as `/agent/chat`.

- [ ] **Step 1: Write failing tests** with the `changesets_api.rs` harness: `bot_flow_link_chat_and_review` (admin issues code → redeem → chat with `FakeAi` scripting a `page__set_block` call → response has `changeset_id`; the changeset is `proposed`, and the bot token on `/v1/changesets/{id}/approve` is 401); `bot_token_works_only_on_chat` (every other `/v1` route with the bot token: 401); `no_origin_header_passes_same_origin_guard`; `wallet_required_when_no_wallet_row` and `chat_allowed_when_require_wallet_false`; `two_sites_isolation` (two `build_app` instances: a token from A on B is 401; conversation id from A on B is `404 agent.conversation_not_found`); `redeem_misses_are_rate_limited`; `revoked_link_gets_401_and_no_model_call`; `invocations_endpoint_requires_wallet_read_and_returns_no_content`; `bot_token_never_in_logs` (capture `tracing` output through a test subscriber across the whole flow).
- [ ] **Step 2:** Run `cargo test -p ground-server --test bot_api` — FAIL.
- [ ] **Step 3:** Implement a `BotUser` extractor (`FromRequestParts`, bearer → `bot_link::resolve`; records `last_used_at`); handler builds `Ctx { actor: Actor::agent_for(&user), .. }`, enforces `agent:chat` through `state.policy`, then `run_bot_turn`. `review_url` is `config.base_url` joined with the dashboard page that lists proposed changesets (the builder confirms which route that is; today the agent page).
- [ ] **Step 4:** `cargo test -p ground-server` and `cargo clippy --workspace -- -D warnings` — PASS.
- [ ] **Step 5: Commit** `feat(server): bot link and chat routes, invocation listing`.

### Task 6: Dashboard sections

**Files:**
- Modify: `web/dashboard/src/routes/account/+page.svelte` (a "Chat link" section), `web/dashboard/src/routes/usage/+page.svelte` (an "AI calls" table), `web/dashboard/src/lib/api/` (typed calls)
- Test: `web/dashboard/src/routes/account/account.test.ts`, `web/dashboard/src/routes/usage/usage.test.ts`

**Interfaces:** Consumes Task 5 routes. Persian copy in the existing message catalogue under `src/lib/messages`; `web/dashboard/e2e` baselines are regenerated only in the brand PR, so do not run `e2e:update` here (note any drift in the PR).

- [ ] **Step 1: Write failing vitest cases**: `account shows a link code once and then the link row`; `revoking a link calls DELETE and removes the row`; `usage lists invocations with status, model, tokens, estimated cost and charge, never message text`.
- [ ] **Step 2:** `pnpm -C web/dashboard test` — FAIL.
- [ ] **Step 3:** Implement with `$lib/components` wrappers and tokens only (44 px targets, RTL, Persian digits); show the code with a countdown and a copy button.
- [ ] **Step 4:** `pnpm -C web/dashboard test && pnpm -C web/dashboard check` — PASS.
- [ ] **Step 5: Commit** `feat(dashboard): chat link on Account, AI calls on Usage`.

### Task 7: Records and PR

**Files:**
- Modify: `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md` (new rows after FD-27), `docs/adr/0019-platform-services-and-provider-accounts.md`, `docs/adr/0020-deployment-model.md`, `KERNEL.md`, `docs/upgrade-fixture.md`, `deploy/README.md`

- [ ] **Step 1:** Add FD rows: shared platform bot and thin hub (Option A, founder, 2026-12-09); FD-23 temporary exemption **approved in principle, not active, terms pending**; dashboard-only approval. Add the amendments from spec §10 to ADR 0019/0020 and S1-R4 (per-site `[bale]` stays for a business's own bot; `karbaft.ir` must not set `[bale]` with the official token).
- [ ] **Step 2:** Run `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace`, `pnpm -C web/dashboard test check` — all PASS; paste the counts in the PR.
- [ ] **Step 3:** Push the branch, open the PR against `dev` (body: spec and plan links, what is not included, the FD-23 status), wait for green CI. Do **not** release or deploy: production activation is a separate approval.
