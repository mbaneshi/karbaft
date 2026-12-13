# Capability layer: wave 1 plan (parallel lanes)

> **Status: executed, merged in the wave-1 lane PRs (#63, #65, #66 and siblings).** The checkboxes below were not ticked during execution; the merged PR is the record. Names are from before FD-33 (`ground` → `karb`).

Spec: `docs/superpowers/specs/2026-12-07-capability-layer-design.md` · Issue #56

## How we go faster: lanes in worktrees

1. **One lane = one issue = one worktree `.worktrees/<lane>` = one branch = one PR.** Lanes run at the same time, each with its own implementer agent.
2. **File ownership up front.** Each lane owns new files exclusively. Shared files get *additive, one-line* edits only (a `mod` line, a workspace member, a field in `AppState`), so conflicts are trivial rebases.
3. **Migration numbers allocated now:**

   | Number | Lane |
   |---|---|
   | 0011 | L1 wallet |
   | 0012 | L3 payment intents |
   | 0013 | L4 analytics |
   | 0014–0019 | reserved for wave 2 |

   A lane never takes another lane's number.
4. **Fakes first.** Every lane builds against fakes and recorded responses, so no lane waits for secrets or another lane's code. Interfaces another lane needs are fixed in this plan (below).
5. **Integrator merges in order:** L2 → L1 → L3 → L4, then L0 on its own track. Before merging, each PR is rebased on `dev` with CI green. The founder reviews PR summaries, not diffs.
6. **CI is the gate:** fmt, clippy `-D warnings`, the workspace tests, the no-leads build, vitest, `svelte-check`, deploy gate. Real-provider tests are `#[ignore]`.
7. **At most 5 lanes at once,** so one reviewer can keep up.

## Shared hot spots (additive edits only)

- root `Cargo.toml` `[workspace] members` (L2, L3 add crates)
- `crates/core/src/lib.rs` `pub mod` lines (L1)
- `crates/core/src/capability/mod.rs` (L3 adds `payments`; L2 does **not** touch it)
- `crates/server/src/app.rs` `AppState` fields and routes (L1, L3, L4)
- `crates/server/src/main.rs` config wiring (L2, L3)
- `web/dashboard/src/lib/nav` or the route list (L1 Usage page, L4 Analytics page)

## Fixed interfaces between lanes

```rust
// L1 provides (crates/core/src/wallet.rs)
pub struct HoldId(pub i64);
pub enum WalletError { InsufficientFunds { needed_rial: i64, available_rial: i64 }, Other(anyhow::Error) }
pub async fn hold(ctx, capability: &str, reference: &str, est_rial: i64) -> Result<HoldId, WalletError>;
pub async fn capture(ctx, hold: HoldId, actual_rial: i64, unit: &str, quantity: f64, provider: &str) -> Result<(), WalletError>;
pub async fn release(ctx, hold: HoldId) -> Result<(), WalletError>;
pub async fn topup(ctx, amount_rial: i64, reference: &str) -> Result<(), WalletError>; // idempotent on reference
// L3 calls topup() after a verified payment. Until L1 merges, L3 codes against this signature
// behind a small trait `WalletSink` with a fake, and swaps to the real call when rebasing.
```

## Lanes

### L0: H0 readiness/status split (decision package PR2, approved D2)
Worktree `.worktrees/h0-readiness`. `/healthz` does no write; `/readyz` is loopback only (refuses requests carrying `X-Forwarded-For`), uses a background probe, and only shows check states; a `ground status` CLI gives full detail with exit codes. Tests listed in the decision package §D. No migration.

### L1: wallet and metering (C1) + AI usage (C2)
Worktree `.worktrees/wallet`. Migration 0011.
- `crates/core/src/wallet.rs`: tables, the functions above as Commands, hold expiry in the supervised task, free mode when no wallet row exists.
- `openai_compat`: parse `usage` (and AvalAI's cost estimate when present) into `AiUsage`. The agent turn holds an estimate, then captures the actual cost or releases.
- `price_list` settings group.
- CLI: `ground wallet show | topup <rial> --ref <r>`.
- API: `GET /v1/wallet`, `GET /v1/wallet/ledger`.
- Dashboard: a "Usage" page.
- Tests: property tests (never negative, idempotent refs, concurrent holds), agent turn charges, free mode.

### L2: Kavenegar SMS provider (C3)
Worktree `.worktrees/kavenegar`. New crate `crates/providers/kavenegar`. No migration.
- Implements `SmsProvider::send` and an inherent `send_template(to, template, tokens)` for the `verify/lookup` endpoint.
- Error mapping: 401/403 → `Auth`; 418 or credit errors → `Quota`; 5xx/timeouts → `Unavailable`.
- Passes the SMS contract suite with recorded responses (wiremock or a local axum stub).
- Config `[[sms]] provider = "kavenegar"`, with the key from a file.
- Reference: Kavenegar's REST docs; the founder's earlier TypeScript client (outside this repo) is available to the implementer.

### L3: payments capability + Zibal (C4)
Worktree `.worktrees/zibal`. New crate `crates/providers/zibal`; trait `crates/core/src/capability/payments.rs`; migration 0012 `payment_intent(id, at, amount_rial, ref UNIQUE, provider, track_id, state ∈ created|redirected|verified|failed|expired, verified_at, ref_number, card_mask)`.
- Server: `POST /v1/wallet/topup` (owner) → intent + redirect URL; `GET /pay/callback` → verify → `topup()` in one transaction → redirect to the Usage page; a reconcile task for intents older than 15 min (`inquire`).
- Fakes plus the Zibal sandbox merchant behind `#[ignore]`.
- Reference: Zibal's official IPG OpenAPI spec; the founder's research notes and earlier client (outside this repo) are available to the implementer.

### L4: analytics (C6, Umami replacement)
Worktree `.worktrees/analytics`. Migration 0013 `pageview_daily(day, path, referrer_host, views, PRIMARY KEY(day,path,referrer_host))`.
- Count in the public renderer: no cookies, no IP stored, bots filtered by user-agent; a bounded in-memory buffer flushed every 60 s.
- Dashboard "Analytics" page: views per day, top pages, top referrers, 7/30/90 days.
- API: `GET /v1/analytics`.

## Wave 2 (after wave 1 merges)
- C5 storage (local + Arvan S3) and media;
- C7 data browser;
- C10 scheduler;
- C8 visitor accounts (needs L2);
- C9 knowledge base;
- C12 content tools;
- C11 publishing.

Migration numbers are 0014+, allocated when wave 2 is planned.
