# Karbaft capability layer: design

Date: 2026-12-07 · Issue #56 · Status: approved in conversation by the founder ("plan and start"); the dated founder-decision rows below still need the founder's date in `FOUNDER_DECISIONS.md`.

## 1. Intent

Karbaft is a **space for digital transformation** built on Ground. A business of any kind gets a website plus the **feature set for its industry**. Two things set it apart:
- **AI-first:** an agent with tools, retrieval over the business's own data, automation, and human approval.
- **Iranian-first:** Persian, RTL, Jalali; Iranian providers on the critical path.

Industry feature sets are **composed from shared capabilities**, never forked per industry. The lead engine (the lead scraper) and the content engine  are *inspiration* for the kind of capability every industry needs, not modules to import.

**Business model:**
1. Karbaft buys provider credit wholesale: AvalAI, Kavenegar, Zibal and Arvan, plus foreign models through a server we run abroad as an optional extra.
2. Each business pays from a **prepaid wallet**: it tops up through Zibal; every metered use deducts; work that costs money stops at zero.
3. The business's dashboard shows what happened, what it cost and what is left.

**Our own sites move onto Ground and are the first consumers.** They need:
- a **visitor dashboard** (visitor accounts);
- a **data browser** like Supabase's table view;
- **analytics** like Umami.

## 2. Goals, non-goals, anti-goals

**Goals**
- One wallet and metering ledger that every paid capability charges into.
- Provider modules: AvalAI (exists; add usage and cost), Kavenegar SMS, Zibal payments, Arvan object storage. Each sits behind a trait with a fake and a contract suite.
- Shared capabilities with named first consumers: storage, knowledge base, scheduler, publishing, content generation, visitor accounts, analytics, data browser.
- A plan that runs in parallel worktrees, with no file contention.

**Non-goals (this wave)**
- A generic workflow engine. Rules v0 comes later, on the scheduler.
- Monthly invoicing. Moadian e-invoicing stays deferred until the first selling customer.
- Social publishing to foreign networks. The design allows it; it isn't built in wave 1.

**Anti-goals** (failure even if it works)
- Any paid action that can run without a wallet hold, or that charges twice on retry.
- Real customer or lead data before the H0 exit test.
- A foreign provider on the critical path with no Iranian fallback.
- Per-industry code forks.

## 3. Constraints

- **K11:** money is integer rials with explicit currency and unit. Wallet amounts are `i64` rials.
- **Commands:** every money movement is a Command through the policy gate, the event log and one transaction (kernel spine).
- **Agent tools:** the agent can never top up or adjust a wallet (System or Human only). An agent action that spends money shows its estimated cost in the changeset preview.
- **Providers:** each behind a trait in `Capabilities`, with failover order and a fake for tests. Secrets come from config or credentials and are never logged.
- **Redaction:** before any AI call, unchanged. **AI on personal data stays off by default.**
- **Foreign providers** (OpenRouter through a server abroad, foreign social networks): allowed as optional, metered, server-side extras with an Iranian fallback; never loaded in a visitor's browser. This needs a founder-decision row and an ADR amendment (Iranian-providers-only becomes "Iranian on the critical path").
- **H0 gate unchanged:** wallet and payments can be built and tested with fakes and the Zibal sandbox, but no real money and no real customer data until H0 exits.

## 4. Approaches considered

| Approach | Trade-off | Verdict |
|---|---|---|
| **A. Wallet and metering as a kernel primitive in `ground_core`, with providers as crates** | Every capability charges through one API; one migration line; fits the command spine | **Chosen** |
| B. Wallet as a module crate (`crates/modules/wallet`) | Cleaner boundary, but modules can't own migrations today (all are in core), and every capability would depend on a module | Revisit when module-owned migrations exist (H1) |
| C. Bill outside Ground (a separate billing service) | Decoupled, but a second runtime per business, and holds can't share the transaction with the action | Rejected |

## 5. Design

### 5.1 Wallet and metering (C1), kernel

**Tables (migration 0011):**
- `wallet(id=1, balance_rial i64 ≥ 0, held_rial i64 ≥ 0, version)`: one per site, because one site is one business.
- `ledger_entry(id, at, kind, amount_rial, capability, provider, unit, quantity, ref, hold_id, actor)`: append-only. `kind ∈ topup | hold | capture | release | adjust`.
- `wallet_hold(id, at, amount_rial, capability, ref UNIQUE, state ∈ open|captured|released, expires_at)`.

**API** (`ground_core::wallet`):
- `hold(ctx, capability, ref, est_rial) -> HoldId`. Fails with `InsufficientFunds` when `balance − held < est`. The `ref` is idempotent: the same ref returns the same hold.
- `capture(ctx, hold_id, actual_rial, unit, quantity, provider)`. Moves money; captures ≤ the hold, and any excess becomes an `adjust` with an audit note.
- `release(ctx, hold_id)`.
- `topup(ctx, amount_rial, ref)`: only from a verified payment or the CLI (`ground wallet topup`, Human operator).

**Rules:**
- Holds expire after 15 min and are released by the supervised task.
- Every function is a Command, and its event-log entry carries amounts but no personal data.
- **Free mode:** when a site has no wallet, metering records usage with a price of 0 and never blocks. Existing sites keep working.

**Pricing:** a `price_list` setting group of rials per unit per capability (per 1k tokens by model class, per SMS, per GB-month, per scraped item, per generated asset). For AI, the provider's reported cost (AvalAI's toman estimate) times a markup factor, when present.

**Dashboard:** a "Usage" page with balance, holds, ledger and per-capability totals, plus a top-up button (once payments exist).

### 5.2 Provider modules

| Capability | Trait | Providers | First consumer |
|---|---|---|---|
| AI (C2) | `AiProvider` (exists) + `AiUsage { prompt_tokens, completion_tokens, cost_rial: Option<i64>, model }` returned per call | `openai_compat` (AvalAI; OpenRouter optional later) | the agent: every turn is held, captured and released |
| SMS (C3) | `SmsProvider` (exists) + `send_template(to, template, tokens)` for OTP | **`kavenegar`** crate (REST `verify/lookup`, `sms/send`); `smsgate` later | visitor OTP (C8); appointment reminders |
| Payments (C4) | new `PaymentProvider { request(amount_rial, callback, ref) -> {track_id, redirect_url}; verify(track_id) -> Verified{amount, ref_number, card_mask}; inquire(track_id) }` | **`zibal`** crate (from Zibal's IPG OpenAPI spec), `FakePayments` | wallet top-up: `payment_intent` table (migration 0012), callback route, verify-then-topup in one transaction, reconcile job for stale intents |
| Storage (C5) | new `BlobStore { put, get, delete, presign }` | local disk; Arvan S3 (sigv4) | media uploads (karbaft.ir); lawyer case files later |

Provider references: the vendors' official API docs (Zibal publishes OpenAPI specs for its gateway), plus the founder's private provider research notes and an earlier working TypeScript demo of Kavenegar OTP and Zibal payment (not in this repository).

### 5.3 Shared capabilities (later waves)

| Cap | What | First consumer |
|---|---|---|
| C6 Analytics | server-side pageview and referrer counting, no cookies, no foreign script, daily aggregates; replaces Umami | karbaft.ir and every ported site |
| C7 Data browser | dashboard view of every entity type: filter, sort, export (export audited), edits through existing commands; like Supabase's table view | the owner of every site |
| C8 Visitor accounts | phone-OTP login for visitors (role `customer`), a visitor dashboard showing their own records | maedemidwife (appointments); lawyer client portal |
| C9 Knowledge base | document ingestion → chunks → embeddings (AvalAI) → SQLite vectors → `kb.search` agent tool, with citations | lawyer pack: a shared **law corpus** prepared once by Karbaft and mounted read-only into every lawyer site |
| C10 Scheduler | due jobs and cron, supervised | reminders, scheduled posts |
| C11 Publishing | channels (Bale channel first; Telegram and Instagram through a server abroad as optional), scheduled posts, per-channel adapters (Postiz-like) | karbaft.ir blog → Bale channel |
| C12 Content generation | agent tools for image, narration and carousel through AvalAI media APIs, metered per asset (pattern from the founder's content engine) | any business's content feature |

### 5.4 Industry feature sets (manifests over capabilities)

- **Professional services** (exists) + analytics + data browser.
- **Lawyer:** storage (case files) + knowledge base (law corpus + the firm's own documents) + agent + visitor portal for clients. Case files are sensitive personal data: redaction, AI off by default, access audited.
- **Content for any business:** content generation + publishing + scheduler.
- **Appointments:** visitor accounts + scheduler + SMS + wallet.

### 5.5 Own-site porting needs

| Site | Needs |
|---|---|
| karbaft.ir | media, analytics, data browser, wallet (as Karbaft's own billing later) |
| dideeno, iranmaam, aiautobiz | media, analytics, importer |
| maedemidwife | visitor accounts, appointments, SMS |
| rah-andaz | intake, search, visitor dashboard |
| mbaneshi, farzanica | multilingual, importer, search (last) |

### 5.6 Plan B for foreign dependencies

- The AI failover order is Iranian-first: AvalAI → second Iranian gateway → local model (on our own server or an Arvan GPU later). OpenRouter is a separate, optional provider, never the only one.
- Social publishing to foreign networks degrades to Bale and Eitaa when blocked; posts queue rather than fail.

## 6. Testing

Every capability needs:
- **contract tests** for its trait (fake + real adapter recorded responses);
- **wallet property tests:** balance never negative; hold ≥ capture; idempotent refs; concurrent holds can't overspend (the SQLite transaction is the lock);
- **an end-to-end top-up:** fake payment → callback → verify → ledger topup → balance.
- **Real-provider smoke tests** run only when keys are present (`#[ignore]` by default).

## 7. Founder decisions to date (rows for `FOUNDER_DECISIONS.md`)

1. **FD-20** Billing: prepaid wallet per business; Karbaft buys provider credit wholesale.
2. **FD-21** Providers: foreign models and networks allowed as optional, metered, server-side extras with an Iranian fallback; the critical path stays Iranian (amends the hard constraint).
3. **FD-22** Product: industry feature sets composed from shared capabilities; own sites are the first consumers; the lead and content engines are inspiration, not imports.
4. **FD-23** Process: product capability work runs in parallel with H0 in isolated worktrees; no real money or real customer data before the H0 exit.

## 8. Left to the builder

Exact Rust module names, the price-list schema details, the S3 signing library choice (prefer a small sigv4 implementation over the full AWS SDK, for binary size), and the dashboard layouts (Rangnameh R4 restyles them later).
