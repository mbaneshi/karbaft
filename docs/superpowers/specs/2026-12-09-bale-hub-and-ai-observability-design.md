# The official Bale bot, a thin hub, and AI observability — design

Date: 2026-12-09 · Status: **approved (FD-30); built in #125 (hub) and #127 (site side)** · Box: hub = box 2 (control room, first thin piece); the rest = box 3 / engine (FD-24)

Decided by the founder in chat on 2026-12-09: Option A (`@KarBaftBot` is one shared platform bot); a thin independent hub with its own SQLite; a temporary FD-23 exemption for capped personal testing, no customer data (terms in §9, **not active**); changeset approval on the dashboard only; no production credential is activated without a final, separate approval.

## 1. Intent

The founder wants a working, observable AI agent reachable through `@KarBaftBot`: link a verified Karbaft account to a Bale identity, talk to the site's agent in a private chat, read real authorized data, get one reversible changeset proposed, and approve it on the dashboard. Every AI call is inspectable and correctly metered. The bot is an interface to the same engine as the dashboard and the API (ADR 0016), not a second brain.

## 2. Goals, non-goals, anti-goals

**Goals (the vertical slice).** (1) AvalAI active through the existing `[[ai]]` path. (2) One observable, correctly metered AI invocation. (3) The hub polls `@KarBaftBot`. (4) A secure account link from a signed-in dashboard session. (5) A read-only agent conversation in Bale. (6) Real data through the existing agent tools (`read__pages`, `read__page`, `read__brain`). (7) One reversible changeset proposed. (8) Approved on the dashboard with the existing mechanism.

**Non-goals.** A control plane, a provider gateway (ADR 0019), per-tenant admin UI across sites, webhooks, group chats, the Customer Agent, the Platform Agent, in-Bale approval, owner alerts through the shared bot, a second AI provider, financial reconciliation against AvalAI, local-model failover work.

**Anti-goals (a failure even if it "works").** The hub holds a user's password or a full dashboard session. The bot token or AvalAI key appears in any log, error, event or page. One Bale chat can reach a business its linked user cannot. A replayed Bale update starts a second turn or a second charge. Prompts or replies are stored in the telemetry table. The engine (`ground-*` crates) names Karbaft.

## 3. What was verified, and what is still open

| Assumption | Finding | Evidence | Consequence |
|---|---|---|---|
| `getUpdates` confirms by offset | Yes: an update is confirmed once `getUpdates` is called with a higher offset; Bale keeps the last 2000 updates for 24 h | docs.bale.ai (read through a summarising fetch; re-read the page before relying on the wording) | The hub must persist its offset |
| Our offset survives restarts | **No.** `AtomicI64::new(0)` in memory only (`crates/server/src/app.rs`, `spawn_link_poller`); its comment covers a task panic, not a process restart | code | A restart re-reads up to 24 h of updates. Harmless for single-use link codes; for chat turns it would replay. Hub stores offset and `update_id` in SQLite |
| Two pollers on one token | **Unknown.** Docs are silent. Webhook vs polling exclusivity also unstated | docs | Only the hub polls the official token. Test with a throwaway bot before the official one is touched (§8) |
| An update names its sender | Docs: `from.id`, `chat.id`, `chat.type` (private/group/channel), `message_id`, `date`. Our `Update` keeps only `update_id`, `chat_id`, `text` | docs; `messenger.rs`, `bale/src/lib.rs` | Extend `Update` with `from_id`, `message_id`, `chat_type` (5 construction sites). Identity is `from_id`, never `chat_id`; non-private chats are ignored |
| Replaying a message is safe | **No.** `run_turn` creates a fresh `turn_ref` per turn, and the hold key is `ai:{turn_ref}:{n}`, so a replay opens new holds and calls the model again | `agent/turn.rs` | `run_turn` accepts an external `turn_ref` (hub sends `bale:{update_id}`). That makes the **wallet** once-only (`hold` returns the existing hold, `capture` is a no-op when already captured) but **not** the model call, the stored messages or the changeset, so the site also keeps a turn record (§5, "Replay"). The hub is at-most-once on top (§6) |
| The wallet enforces a cap | Only when a wallet row exists. No row = "free mode": holds reserve nothing and never fail. First `topup` creates the row. With a row, `hold` fails with `InsufficientFunds` if `balance − held < ai_hold_rial` (default 50,000 rial); `capture` takes at most the held amount, any excess is an `adjust` only up to what is available; the balance never goes negative; open holds expire after 15 min | `0011_wallet.sql`, `wallet.rs` | The spending cap **is** the top-up amount. A top-up of 0 or no top-up = unlimited. Whether production already has a wallet row is **unverified** (needs prod access, in the approval step) |
| Tenant isolation holds | A business = one process and one SQLite (ADR 0020). Inside a site, `conversation()` returns `None` if any row's `owner` differs from the caller | `0008_agent.sql`, `turn.rs` | Hard boundary already exists. The hub adds a link table keyed by `(bale user, site)`; tests with two fake sites (§8) |
| Server-to-server POST passes the origin guard | Yes if the request carries neither `Origin` nor `Sec-Fetch-Site` | `origin.rs` rule 4 | Hub never sends them. `CurrentUser` is cookie-only, so the bot needs its own extractor |
| AvalAI reports cached/reasoning tokens | **Unknown.** Code parses `prompt_tokens`, `completion_tokens` and `estimated_cost.irt` only | `openai_compat/src/lib.rs` | Columns are nullable; check the first real response and parse only what exists |
| "Actual" provider cost is available | Only through AvalAI's transactions lookup (per a code comment), not the completion response | `openai_compat/src/lib.rs` | `estimated_cost_rial` is stored and labelled; `actual_cost_rial` stays NULL until reconciliation is built |

## 4. Architecture

```
Bale ──getUpdates──▶ hub (SQLite: offset, updates, links)
                       │ HTTP, loopback, Bearer bot token (per link)
                       ▼
                 site /v1/bot/chat ──▶ run_turn (agent_for the linked user) ──▶ AvalAI
                       │ reply, changeset_id
hub ──sendMessage──▶ Bale          (approval: dashboard only)
```

The hub is a new small binary (`crates/hub`, reusing `ground-provider-bale` and the messenger trait). It never opens a site database and never calls AvalAI. Each site gets a small, neutral "chat link" feature in the engine (no brand name, no "Bale" in core types: the link stores an opaque `external_ref`).

## 5. Site side (engine, neutral)

**Telemetry.** New append-only table `ai_invocation` (migration 0019, update/delete triggers like `ledger_entry`). Written by `run_turn` for every model call, success or failure. Columns: `id`, `at`, `turn_ref`, `call_index`, `conversation_id`, `actor_sub`, `agent_sub`, `provider`, `model_requested`, `model_answered`, `prompt_tokens`, `completion_tokens`, `cached_tokens` (NULL), `reasoning_tokens` (NULL), `estimated_cost_rial`, `actual_cost_rial` (NULL), `customer_charge_rial`, `currency` (`IRR`), `latency_ms`, `status` (`ok`/`error`), `error_category` (`auth`/`quota`/`unavailable`/`insufficient_funds`/`other`), `tool_call_names` (JSON of names only). Joins, not copies: the hold ref `ai:{turn_ref}:{n}` equals `wallet_hold.ref` (hold, capture, release and refund come through `ledger_entry.hold_id`), and `changeset.conversation_id` links the proposal. **No prompt or reply content.** Content stays where it already is, `agent_message`, deletable, 90-day retention (S2-R4). Telemetry retention: 400 days (my call, adjustable). Tenant id: implicit, one business per database; a cross-tenant view is the control room's job later.

**What a row means (builder-check answers, my calls).** `(turn_ref, call_index)` is unique. `customer_charge_rial` is what the wallet **actually debited** (capture plus any `adjust`, so 0 in free mode); `list_price_rial` is `prices.ai_charge(usage)`, kept beside it so a free-mode or clipped charge is visible. A call that fails before the model is reached (`insufficient_funds`) still writes a row, with `model_answered`, tokens and latency NULL. `latency_ms` is measured in `run_turn` around the provider call; `error_category` comes from the existing `CapabilityError` variants (timeout and 5xx both read `unavailable`; finer detail would mean changing `openai_compat`, which this slice does not do). The ledger stays the financial truth and the telemetry row is written right after capture, not inside its transaction; a crash between them loses a telemetry row, never a charge. A test and an operator query find captured holds with no `ai_invocation` row.

**Replay.** A small `bot_turn` table (`turn_ref` PK, `conversation_id`, `state` running/done, `reply_seq`, `changeset_id`) is written when a turn starts. The same `turn_ref` again: `done` returns the stored reply and changeset id read from `agent_message` (no model call, no charge, nothing new stored); `running` returns 409. This is a bigger change to `run_turn` than a new parameter, and it is the real idempotency guarantee.

**Admin view.** `GET /v1/ai/invocations` (filters: status, conversation, date) behind `wallet:read` (my call: no new permission now) and a table on the dashboard's existing `usage` area. When there are paying customers, the estimated-cost column moves behind an operator-only permission (it reveals the markup); noted, not built.

**Chat link.** Tables `chat_link_code` (hashed code, user, expiry, single use, miss counter, pattern of `notify_link_codes`) and `chat_link` (id, user, `external_ref`, token hash, created, expires in 30 days, revoked, last used). Routes: `POST /v1/bot/link-codes` (signed-in, needs `agent:chat`) returns `<site>-<6 digits>` valid 10 min; `POST /v1/bot/links/redeem {code, external_ref}` (code is the credential; rate-limited; misses burn the code) returns a bot token once; `POST /v1/bot/chat {conversation_id?, text, turn_ref}` (Bearer bot token) does exactly what `/agent/chat` does; `GET`/`DELETE /v1/bot/links` for the dashboard Account page. The bot token authorises **only** `/v1/bot/chat`; the actor is `Actor::agent_for(linked user)`, so it never holds `changeset:*` and the user's role limits it. A link is independent of dashboard sessions: ordinary logout and session expiry do **not** end it. It ends on explicit revoke, expiry (30 days, no silent renewal: the user re-links), user deletion, a password change or reset, and "sign out of all other devices". Role changes need no event because permissions are read on every call. One active link per site user and per `external_ref` (a Bale identity): redeeming again replaces the old link, rotates the token and starts a fresh conversation. `chat` answers 409 `wallet_required` when the site has no wallet row and its `[bot] require_wallet` setting is on (default on), so the spending cap cannot be silently absent; the hub needs no status endpoint and no listener. The chat response carries `reply`, `conversation_id`, `changeset_id` and a `review_url` built from the site's `base_url`, so the hub can say where to approve; approval itself stays on the dashboard.

> **Changed 2026-12-10 (founder, issue #136):** the link expiry now slides. A link expires after 30 days **without use**; each successful use moves `expires_at` to now + 30 days, written only when fewer than 29 days remain (at most about one write a day), and only for links that are still valid. The "no silent renewal" rule above is superseded; every other way a link ends is unchanged. The hub no longer enforces the `expires_at` it stored at redeem: the site is the authority, and a site 401 marks the hub's link revoked and asks the user for a new code.

**Turn changes.** `run_turn(…, turn_ref: Option<&str>)`. `AgentError::InsufficientFunds` is already mapped; the hub shows it in Persian.

## 6. Hub

SQLite tables: `meta(offset)`, `update(update_id PK, from_id, chat_id, message_id, state, site_id, turn_ref, at)`, `link(id, bale_user_id, site_id, token, expires_at, revoked_at)`, `session(bale_user_id PK, active_link_id)`, `conversation(link_id, conversation_id)`. Site list in a 0600 config file (id → loopback URL); one entry now.

Per update, in order: insert `update` (PK = dedup) and advance the persisted offset in one transaction; drop non-private or non-text updates; deterministic commands without any model (`/start`, `/help`, `/sites`, `/use N`, `/unlink`) and the link pattern `<site>-<digits>`; otherwise require an active link, mark `processing`, call the site with `turn_ref = bale:{update_id}`, mark `done`, reply (split above 4,096 characters). At startup any `processing` row becomes `unknown`: the user is told to resend and nothing retries (at-most-once; the idempotent hold is the second line of defence). One in-flight turn per user, 10 messages per minute per user (my call). A user with several links must pick one (`/use N`); the choice is per user and each link has its own conversation id. Failures return a short Persian message; no provider text or token ever reaches the chat.

## 7. Security and privacy

The hub stores per-link tokens in plain text in its 0600 SQLite file (it must present them). That makes the hub a sensitive host: scope (chat only), 30-day expiry, per-link revoke from the dashboard, and `BALE_TOKEN`/`AVALAI_API_KEY` in files readable by their own service user only (never `.env` in production, never argv, never logs). Redaction before every model call is unchanged (`AiSender`). The hub never sees the AvalAI key. Encryption at rest and a gateway are deferred.

## 8. Tests (all against fakes unless stated)

Tenant isolation (two fake sites; a link to A cannot read or continue B's conversation; a conversation id from A fails on B); unauthorised (no link, revoked link, expired link, bot token on any other route); replay (same `update_id` twice, code reuse, expired code, 5 wrong codes burn it); duplicate processing (crash in `processing`, restart); provider failure (timeout, 401, 429, 5xx become the right `error_category`, a failed call releases the hold and still writes telemetry); budget (wallet of N rial: calls stop with `insufficient_funds`, never negative; no wallet row makes `chat` answer 409 `wallet_required`); financial idempotency (same `turn_ref` twice charges once); telemetry never contains content; bot token not in any log (grep test). **Live, read-only, approved separately:** two concurrent pollers and webhook exclusivity on a **throwaway test bot**, not `@KarBaftBot`.

## 9. Temporary FD-23 exemption (terms to approve; not active)

Scope: the founder's own account on karbaft.ir, no customer or lead data (the production build is leads-free). Cap: the wallet top-up amount, plus AvalAI's own account balance. Duration: a fixed end date. Kill switch: remove the `[[ai]]` block and restart, revoke links, stop `karbaft-hub`. **Budget: a number is deliberately missing.** I will measure the real cost of one turn on the dev invocation (up to 6 model calls per turn; hold 50,000 rial per call) and bring the exact rial cap, end date, deployment steps, rollback and security implications to you as one page before anything touches production.

## 10. Amendments to existing decisions

S1-R4: the platform bot is the default; a per-site `[bale]` token stays for a business's own bot. ADR 0020 and FD-24: the hub is the first thin piece of box 2; it has its own SQLite, talks to sites only through their API, holds no prices, credit or site inventory beyond one URL; the "no control plane before five customers" deferral is unchanged. ADR 0019: the central gateway is still not built; for this slice the key lives on the site, a recorded and temporary deviation. `karbaft.ir` must **not** set `[bale]` with the official token (two pollers). ADR 0016: unchanged; the agent never approves.

## 11. Approaches considered

(A) Extend the site's existing poller to full chat: fastest, but one site owns the shared bot, breaking FD-24. (B) Thin hub — **chosen by the founder**. (C) A full control plane: contradicts ADR 0020's deferral. Rejected inside B: the hub keeping passwords or sessions.

## 12. Left to the builder

File layout, migration number if 0019 is taken, exact Persian texts, hub unit file and port, the dashboard section's markup, test fixtures, how `/status` presents wallet mode.
