# AI infra 1: the open unknowns, checked

**Date:** 2026-12-20 · **For:** #626 (AI infra 1: close the open unknowns), part of the foundation audit (#557). **Status:** research record, non-authoritative.
**How it was checked:** read from `origin/dev` at `0c262080`. Nothing was changed. Nothing was run, except two unauthenticated GET requests to karbaft.ir. Evidence classes as in #557: IMPL (read in the code), TEST (a test exists; not run here), DOC, OPS (asked the running system), UNC (still unknown).

## The four questions

| # | Question | Answer | Status | Evidence |
|---|---|---|---|---|
| 1 | Does the engine take a wallet hold for each model call, as the site agent does? | Yes. The runner holds the wallet before the call, releases the hold if the call fails, captures the real cost after it, and stops the run with a `WalletShort` alert when the wallet cannot cover the call | Verified by reading | IMPL `crates/engine/src/runner.rs` (model step, "The wallet pays for the call"). TEST `crates/engine/tests/phase_a_exit.rs`, `a_model_call_is_captured_from_the_wallet` |
| 2 | What does one real AI turn cost (site agent and engine)? | Still unknown. It needs `ai_invocation` rows from a site where AI is configured and the wallet is funded (`GET /v1/ai/invocations`, signed in as the owner). Whether AI is configured on karbaft.ir is itself not known. No engine run has ever happened in production (see below), so there is no engine figure to read | Still unknown | UNC |
| 3 | Which version of karbaft.ir runs in production? | Still unknown from outside. `GET /v1/version` needs sign-in (it answered 401) and `/healthz` answers `ok` with no version. The latest tag is `v0.18.14`. One signed-in call, or `karb --version` on the host, answers it | Still unknown | OPS (two requests), UNC |
| 4 | How good is the local model in Persian through the `openai_compat` provider? | Still unknown, and not answerable yet: there is no fixed set of Persian cases to judge a model against (the AI-native OS spec lists this as R9). The provider can point at a local server, and Ollama is installed on the founder's laptop, so the missing piece is the case set, not the wiring | Still unknown | UNC |

## Stale note found

The module comment at the top of `crates/engine/src/commands.rs` still lists as left out: "(a) engine model calls take no wallet hold yet" and "(b) the owner identity and real alert delivery are wired in a later phase". The wallet hold and alert delivery are done (#382). Only the owner identity half of (b) is still true.

## Re-check of what the C0 plan (#628) rests on

| Claim in the earlier notes | Today | Evidence |
|---|---|---|
| Nothing in production creates an engine run | Still true. `RunStore::create` is called only from the engine's tests | IMPL (search for `NewRun` across `crates/`) |
| An engine run has no real owner, so its model is offered no tools | Still true: `owner: Actor::system()` | IMPL `crates/server/src/engine.rs` |
| Engine alerts are only logged | No longer true. Wallet and budget alerts go to the owner through `notify::owner` (Bale, and SMS when set). Alerts about our provider account are logged and audited; no operator push channel exists | IMPL `crates/server/src/engine_alerts.rs` |
| There is no trigger or workflow layer | Still true. Background work is at least twelve separate supervised loops: seven in `crates/server/src/app.rs` (`OUTBOX_EVERY`, `LINK_POLL_EVERY`, `RETENTION_EVERY`, `ANALYTICS_EVERY`, `HOLD_EXPIRY_EVERY`, `APPOINTMENTS_DUE_EVERY`, `CRM_PULSE_EVERY`) and five elsewhere (`payment-reconcile`, `fleet-poller`, `balance-watch`, `sms-alarm`, `storage-sweep`), plus the engine's minute tick, which only works on runs that already exist. (An earlier version of this note counted only the seven in `app.rs`.) Scheduler and workflow are "planned" | IMPL `crates/server/src/app.rs`, `pay.rs`, `fleet/poller.rs`, `sms_alarm.rs`, `storage.rs`, `engine.rs`; DOC `docs/PRIMITIVES.md` rows 10 and 11 |
| The AI seam is chat only | Still true. `AiProvider` has `complete` and nothing else: no transcribe, vision, OCR, extract or embed | IMPL `crates/core/src/capability/ai.rs` |

## What this means for the next steps

- Question 1 no longer blocks anything.
- Questions 2 and 3 need one signed-in read of the live site; neither blocks the C0 plan.
- Question 4 needs a small Persian case set before any claim about a local model.
- The three claims the C0 plan depends on (no run is ever created, no real owner, no triggers) all still hold.
