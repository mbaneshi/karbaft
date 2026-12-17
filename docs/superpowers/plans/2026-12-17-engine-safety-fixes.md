# Engine Safety Fixes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Every engine model call is paid from the prepaid wallet, and every engine alert reaches the right person: wallet and spend alerts the site owner, AI-provider alerts the operator's record.

**Architecture:** The runner holds the price-list estimate before each model call and captures the real price after, as `crates/core/src/agent/turn.rs` does. The server replaces `LogAlertSink` with a sink that splits by audience. `Budget` and `WalletShort` are queued to the owner through `karb_core::notify::owner` (Bale and SMS via the outbox). `BalanceRunway` and `BreakerOpen` concern the provider account, which is ours (ADR 0019): they are logged and recorded as an audited `engine_alert.provider` event, never sent to the owner. No operator push channel exists yet.

**Tech Stack:** Rust, sqlx/SQLite, `karb-engine`, `karb-server`.

**Spec:** `docs/superpowers/specs/2026-12-17-ai-native-business-os-design.md` (§4 R4, §7 item 2); issue #382 gaps 1 and 2.

## Global Constraints

- Spend can never exceed the prepaid wallet (FD-20).
- No change under `crates/core/src`, `crates/core/migrations` or `crates/core/Cargo.toml`, so no `core-change` label. If a task seems to need one, stop and report.
- Owner-facing text is Persian. No prompt, reply, phone number or key in a log, alert or event.
- The single approval list (#382 gap 3) is out of scope; it stays with spec part C0.
- Gate: `cargo test -p karb-engine --locked`, `cargo test -p karb-server --locked --no-default-features --features leads`, `cargo clippy --all-targets --locked -- -D warnings`.

## Review Focus

- A crash between hold and capture: the retried step must take a new hold, never reuse the old one (Task 1).
- Every provider fails: the hold is released and the owner is not charged (Task 1).
- Free mode (no wallet row): runs work and charge nothing (Task 1).
- The owner has no Bale or SMS set: nothing is marked as sent, so the next alert still tries (Task 2).
- Many runs hit an empty wallet: one message per 24 hours, not one per run (Task 2).

---

### Task 1: Wallet hold and capture on engine model calls

**Files:**
- Modify: `crates/engine/src/runner.rs` (`EngineDeps`, `model_step`)
- Modify: `crates/engine/src/alert.rs`
- Modify: `crates/server/src/engine.rs` (`engine_tick`)
- Test: `crates/engine/tests/phase_a_exit.rs`

**Interfaces:**
- Consumes: `karb_core::wallet::{hold, capture, release, prices, topup, WalletCtx, WalletError, PriceList, AI_CAPABILITY}`.
- Produces: `EngineDeps.prices: Option<PriceList>` (config override, `None` = stored or default list); `Alert::WalletShort { needed_rial: i64, available_rial: i64 }`.

Rules:
- Order inside `model_step`: existing lease check and budget preflight, then `hold(prices.ai_hold_rial)`, then the provider call. All under the spend lock.
- Hold reference: `engine:{run_id}:{step_no}:{n}`, where `n` = number of `wallet_hold` rows whose `ref` starts with `engine:{run_id}:{step_no}:`. `Journal::begin` returns the same `step_no` after a crash, and `wallet::hold` returns the old hold for a repeated reference.
- `InsufficientFunds`: no provider call; fail the step with kind `insufficient_funds`, end the run `OverBudget`, send `Alert::WalletShort`.
- Provider error: `release`, then the existing `provider_failed`.
- Success: `capture(hold, prices.ai_charge(usage), "token", prompt + completion tokens, provider)`.
- A failed capture or release is logged and does not stop the step: returning an error would leave the step `started` and pay the provider again.
- The wallet context is the run's `c.ctx`.

- [ ] **Step 1: Write the failing tests** in `phase_a_exit.rs`. Add `prices: None` to `setup`'s `EngineDeps`, and a helper `fund(t: &T, rial: i64)` calling `wallet::topup(&WalletCtx::new(&t.pool, &t.human), rial, "test-topup")`. Drive runs the way the neighbouring tests do.

| Test | Arrange | Assert |
|---|---|---|
| `a_model_call_is_captured_from_the_wallet` | `fund(1_000_000)`, one `answer("ok")` | run `Done`; `balance_rial == 1_000_000 - PriceList::default().ai_charge(<that usage>)`; `held_rial == 0` |
| `a_run_stops_when_the_wallet_cannot_cover_the_call` | `fund(49_999)`, one `answer` scripted | run `OverBudget`; `p1.seen` empty; balance `49_999`; `sink.sent()` contains `WalletShort { needed_rial: 50_000, available_rial: 49_999 }` |
| `a_failed_provider_call_releases_the_hold` | `fund(1_000_000)`, `unavailable()` on p1 and p2 as often as `Guarded` retries | run `Waiting`; balance unchanged; `held_rial == 0` |
| `a_retried_step_takes_a_new_hold` | `fund(1_000_000)`; insert a settled hold by calling `wallet::hold` then `release` with ref `engine:{run_id}:1:0` | after the run, `wallet_hold` has ref `engine:{run_id}:1:1` in state `captured` |
| `free_mode_runs_and_charges_nothing` | no `fund` | run `Done`; every `wallet_hold.free = 1`; no `wallet` row |

- [ ] **Step 2: Run** `cargo test -p karb-engine --locked --test phase_a_exit` — expected: does not compile (`prices`, `WalletShort` missing).
- [ ] **Step 3: Implement** the rules above; pass `prices: state.config.wallet.as_ref().and_then(|w| w.prices.clone())` in `server/src/engine.rs`.
- [ ] **Step 4: Run** `cargo test -p karb-engine --locked` — expected: all pass, including the existing ones.
- [ ] **Step 5: Commit** `fix(engine): model calls hold and capture through the wallet (#382)`

### Task 2: Engine alerts reach the owner

**Files:**
- Create: `crates/server/src/engine_alerts.rs` (sink and its tests)
- Modify: `crates/server/src/lib.rs` (`mod engine_alerts;`), `crates/server/src/engine.rs:74` (use the sink)

**Interfaces:**
- Consumes: `karb_engine::{Alert, AlertSink}` including `WalletShort` from Task 1; `karb_core::notify::owner(tx, ctx, text) -> anyhow::Result<bool>`; `karb_core::eventlog::append`.
- Produces: `pub(crate) struct OwnerAlertSink { pool: SqlitePool, clock: Arc<dyn Clock> }` with `new(pool, clock)`, implementing `AlertSink`.

Rules (follow the shape of `crates/server/src/sms_alarm.rs::observe`):
- Owner alerts (`Budget`, `WalletShort`): one `BEGIN IMMEDIATE` transaction: check for a recent record, call `notify::owner`, and only when it returns `true` append the event and commit.
- Provider alerts (`BalanceRunway`, `BreakerOpen`): same dedupe check, no `notify::owner`; append `engine_alert.provider` and commit. They never reach the owner.
- Record: `entity_type = "engine_alert"`, `event = "engine_alert.sent"`, `entity_id` = `budget:{scope}:{percent}`, `runway`, `breaker:{provider}` or `wallet`. Skip when the same `entity_id` was recorded in the last 24 hours.
- Actor `Actor::system()`, cause `engine:alert`.
- Every alert is also logged with `tracing::warn!`. A database error is logged, never panics.
- Texts:
  - Budget: `هزینهٔ دستیار هوشمند به {percent}٪ سقف {scope} رسید.` with scope `این کار` / `روزانهٔ این نقش` / `روزانه` / `ماهانه`
  - BalanceRunway: `اعتبار سرویس هوش مصنوعی تا حدود {days} روز دیگر تمام می‌شود.` (days rounded down)
  - BreakerOpen: `سرویس هوش مصنوعی ({provider}) موقتاً پاسخ نمی‌دهد؛ کارهای دستیار منتظر می‌مانند.`
  - WalletShort: `موجودی کیف پول برای ادامهٔ کار دستیار کافی نیست. موجودی قابل استفاده: {available_rial} ریال.`

- [ ] **Step 1: Write the failing tests** in `engine_alerts.rs`. Boot with `build_app(Config::minimal(dir.path()))`; set the channel as `crates/server/tests/sms_alarm.rs:38` does (`bale_chat_id` `"777"`); count `outbox` rows with `channel='bale' AND recipient='777'`.

| Test | Assert |
|---|---|
| `an_alert_is_queued_to_the_owner` | one row for `WalletShort`; `body` contains `کیف پول` |
| `the_same_alert_is_sent_once_a_day` | `WalletShort` twice → one row |
| `different_thresholds_are_different_alerts` | `Budget` 80 then 100 → two rows |
| `provider_alerts_never_reach_the_owner` | `BreakerOpen` and `BalanceRunway` with the channel set: no outbox row; one `engine_alert.provider` event each; the same alert again within a day adds no event |
| `no_channel_means_nothing_is_recorded` | without the setting: no outbox row and no `engine_alert.sent` event; after setting it, the same alert queues one row |

- [ ] **Step 2: Run** `cargo test -p karb-server --locked --no-default-features --features leads engine_alerts` — expected: does not compile (`OwnerAlertSink` missing).
- [ ] **Step 3: Implement** the sink; in `engine_boot` replace `Arc::new(LogAlertSink)` with `Arc::new(OwnerAlertSink::new(pool.clone(), clock.clone()))`.
- [ ] **Step 4: Run** the three gate commands in Global Constraints — expected: all pass.
- [ ] **Step 5: Commit** `fix(server): engine alerts reach the owner over Bale and SMS (#382)`

## Judgement calls

1. **Alerts are split by audience** (founder, 2026-12-17). Owner: `Budget`, `WalletShort`. Provider account (ours, ADR 0019): `BalanceRunway`, `BreakerOpen` go to the log and the audited event record only, because no operator push channel exists. Sending them to the operator is a later change.
2. An empty wallet ends the run as `OverBudget` (no new run status); the run is not resumed after a top-up.
3. The hold is the price list's `ai_hold_rial` (50,000 rial by default), the same as the site assistant.
4. Engine calls still write no `ai_invocation` telemetry row; that is not part of gaps 1 and 2.
5. Repeat alerts are limited to one per kind per 24 hours.
6. No new issue is filed; #382 tracks this, with gap 3 left open.

## As built (2026-12-17, branch `feat/382-engine-safety`)

The code followed this plan, with three changes found by the whole-branch review:

1. **Stale holds.** Before a model step takes a new hold, the step's own earlier *open* holds are released (a crash leaves one open for 15 minutes, and it could make the retry see too little money). Test: `a_crashed_steps_own_open_hold_does_not_block_its_retry`.
2. **`AlertSink::send` returns `bool`**: whether anyone was told. The budget guard clears its once-only mark when nobody was, so a budget alert is tried again once the owner links a channel. Test: `an_undelivered_budget_alert_is_tried_again`.
3. **`Budget` alerts are not limited by the sink's 24-hour check.** The budget guard already sends each threshold once per window and role; the coarser sink key dropped alerts of a second role or day. `WalletShort` and the provider alerts keep the 24-hour limit. Test: `budget_alerts_of_different_roles_are_both_sent`.

`OwnerAlertSink::new` also takes the id generator (the event log needs it).

Not done, on purpose: a chat-assistant call in flight holds 50,000 rial and can make an engine step end the run when the balance is under 100,000; owner text uses Latin digits; `hold_ref` scans `wallet_hold` by prefix.
