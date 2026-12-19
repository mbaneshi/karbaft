# Foundation audit, part B: execution, AI and platform (2026-12-18)

**Scope.** 14 of the 30 candidate primitives: Workflow, Execution, Goal, Skill, Tool, Knowledge, Memory, Artifact, Budget, Configuration, Capability, Entitlement, Provider, Localization. Code read at `origin/dev` `356b01c` (`/Users/macbookair/karbaft/dev-latest`). Nothing in the code was changed. Planning only: this document authorises no runtime change or refactor.

**Outputs.** `data/platform/foundation/primitives-b.csv` (14 rows), `data/platform/foundation/fitness-functions.csv` (57 checks, covering all 30 primitives), `data/platform/foundation/tech-debt.csv` (27 items). Labels: **fact** means seen in code, a test or an ADR. **Hypothesis** means inferred. **Recommendation** means proposed.

**The main point (fact).** The engine crate (`crates/engine`, 4,416 lines) sits **outside** the kernel line budget (F20 counts only `crates/core/src`: 26,858 of 26,900 lines used, 42 left). Most of the foundation work in part B can therefore go into the engine crate, the server or a module at **0 kernel lines**. Only three items below need a `core-change`.

## 1. Fundamentally correct (keep, do not redesign)

- **Tools are Commands** (fact). `core::agent::tools::command_tools`. The kernel autonomy level (Auto/Ask/Never) is a floor under the config tiers R0–R4 (`engine/src/policy.rs` `kernel_floor`). A role gets only the exact permissions its owner holds and never `changeset:` (`engine/src/identity.rs` `role_actor`). A tool the model was not offered is refused before it reaches the approval queue (`runner.rs:110-131`). At boot, the engine refuses a config that names an unregistered tool, tiers a `Never` command below R4, or breaks the Rule of Two (`server/tests/engine_boot.rs`, `engine/tests/config.rs`).
- **Durable execution** (fact). Leases are fenced, the step journal replays a run, and tool effects happen exactly once through `event_log.cause` (`journal.rs:301-315`). Each run pins its config by hash and records the code version. The guarantees are tested in `engine/tests/phase_a_exit.rs`, for example `crash_mid_run_resumes_without_duplicate_effect`.
- **Transactional outbox** (fact). A message exists only if its business change committed. Retries back off, failed messages stay visible, and a person retries them with an audited command (`core/src/outbox.rs:1-38`).
- **Capability seam and provider contracts** (fact). SMS, messenger and AI providers fail over in order. A payment stays bound to the provider that issued it. Every provider passes one contract suite (`capability/contract.rs`, `providers/*/tests/contract.rs`). Commands never call providers directly (`kernel_invariants.rs` `k3_f4_…`). The AI gateway has a circuit breaker and retries.
- **The wallet as the money spine** (fact). Amounts are integer rial, writes take `BEGIN IMMEDIATE`, and the ledger is append-only. Concurrent holds cannot overspend, and a top-up is never a public command. The assistant, the engine and storage all charge through it. Engine spending caps (per run, per role per day, global per day and per month) are enforced and tested.
- **Configuration as one struct** (fact). A settings group is one Rust struct that generates its schema, form and validation, and every change is audited. Packs apply idempotently (`demo_packs.rs`).
- **Localization rule** (fact). Stored data is canonical (UTC, rial, cleaned Persian) and only the display is localised. ADR 0028 saves text by the record's own language, and a Persian site's stored bytes do not change.
- **Knowledge as a module** (fact). Built behind the SDK boundary, its retrieval results are labelled untrusted and grant nothing. It shows the "module first" path working.

## 2. Fundamentally missing

- **Workflow** (fact). The code has no workflow type and no workflow instance. Multi-step sequences are hand-coded inside modules (CRM outreach, the booking-reminder loop). **Goal** (fact): no code; the business brain is a profile, not a goal (#326, goals and a background agent).
- **A job or timer primitive** (fact). The server starts 16 background loops by name, and one of them is module-specific (`appointments-due`, `server/src/app.rs:399`).
- **Site entitlements** (fact). `core/src/plans.rs` grants entitlements to a site's own **end users**. What the site itself may use is decided by its cargo features plus the owner's `modules.set_enabled` (permission `modules:write`, autonomy Ask). No entitlement record exists (#200, feature gates and tiers).
- **Memory across runs** (fact). A run's only memory is its journal.
- **Market as an id** (fact). FD-52(4) wants market, locale, language and currency to be separate ids. Today only language exists, and the currency is IRR only.

## 3. Implemented but disconnected

- **The engine** (fact). It is built, tested and ticks every minute, but nothing in production creates a run: `NewRun` appears only in tests. Its owner is `Actor::system()` (`server/src/engine.rs:206-211`), so a run would be offered no tools.
- **Knowledge retrieval** (fact). Nothing outside the module calls `retrieve`. The assistant reads the `brain` settings group instead (`core/src/agent/turn.rs:370`), so the two sources of business facts will drift apart.
- **Skills** (fact). `AgentDef.skills` loads but nothing reads it ("Not enforced in phase A", `engine/src/config.rs:33-35`).
- **The feature registry** (fact). Feature sets live in four places that are not linked: `crates/server/Cargo.toml`, the `cfg` list in `modules/all/src/lib.rs`, `FEATURES_RE` and the binary names in `deploy/karb-host-ops`, and `features.csv`, which has no build column.
- **The `smsgate` and Kavenegar adapters** (fact). Both are built and pass their contract suites, but the Kavenegar line is inactive (#319, activate the SMS line and Zibal) and smsgate depends on one phone (#356, SMS reliability).

## 4. Unsafe or insufficiently governed

- **Config fields that are accepted but not enforced** (fact): `max_sends_per_channel_day`, per-agent `per_run_usd`, `max_turns`, `node` and `skills` (`engine/src/config.rs:36-44`, around line 89). Operators would believe limits exist that do not. The send cap matters most.
- **Free mode** (fact). A site with no wallet row blocks nothing and charges nothing (`wallet.rs:17-19`). Engine caps cover the engine only. **Hypothesis:** a customer site with the owner assistant switched on could spend Karbaft's AI credit with no limit except the provider balance.
- **Outbox at-least-once** (fact). `SmsProvider::send(to, text)` carries no idempotency key, so a provider timeout after the SMS was accepted sends it again. Patients may get duplicate codes or reminders.
- **No approval requester** (fact). `engine_approval` records `decided_by` but not who asked. Self-approval therefore cannot even be checked (this supports `gap:governance.self-approval`).
- **SMS is not metered** (fact). It is never logged per customer and never charged (#343, SMS log and per-customer metering).
- **Outreach safety is local to CRM** (fact). Do-not-contact, quiet hours, the daily cap and the recontact window exist only in `crm/src/outreach.rs`. The kernel outbox has no consent or suppression check.

## 5. Expensive to change later (one-way doors)

These are ranked by reversal cost.

1. **Localization stored data** (very high): `record_language`, rial integers, and the language-driven save rule.
2. **Command and tool names**, which are a public interface. Settle ADR 0022 qualified names before outside clients exist.
3. **Engine run and approval tables without an owner or a requester.** Every run created before the columns exist will need a backfill.
4. **Event payload shapes and `/v1` schemas.** Neither has a snapshot diff, so a customer's event log would lock in whatever shape exists on day one.
5. **Entity data stored as JSON with no evolution path** (`entity/mod.rs:503`).
6. **The wallet ledger in rial.**
7. **Entitlements**, once any are sold.

Each of these is cheap now and expensive after the first customer.

## 6. Safe to stay temporary (two-way doors)

- Hand-coded multi-step sequences, instead of a workflow engine.
- Hard-coded background loops.
- Two agent loops (the assistant and the engine).
- The closed `Lang` list and the wording tuples.
- Tehran day boundaries in the engine.
- The default exchange rate.
- Using the build feature set as the entitlement.
- Skills, goals and memory not being built.
- The single AI vendor (AvalAI).
- The outbox's closed channel list.

All of these sit behind interfaces or in config, and none of them stores data that would be hard to migrate.

## 7. Minimum viable foundation: part B items

Sizes: S is at most 1 day, M is 2–5 days. The kernel-line cost is the estimated growth under `crates/core/src`.

| # | Item | Size | Kernel lines | Gate | Reconciles with |
|---|---|---|---|---|---|
| 1 | CI builds the exact release artefact (`--release --features leads`) (#476) | S | 0 | before first customer | FD-56(4), FD-50 |
| 2 | Feature-set registry: a `build` column in `features.csv` and a lint that ties the cargo features, the `modules/all` cfg list, the `karb-host-ops` feature strings and the CI matrix together | S–M | 0 | before first customer | FD-56(4), FD-56(5), #325 |
| 3 | A written site spec per delivery (release, feature set, pack, settings export, providers) | S | 0 | before first customer | FD-42, FD-55, #201 |
| 4 | Upgrade fixture at the latest schema, with `engine_*` rows, plus the first customer's own fixture | M | 0 | before first customer | `docs/upgrade-fixture.md`, CLAUDE.md |
| 5 | Snapshot diffs for event payload shapes and `/v1` command schemas | S–M | 0 (tests only) | before first customer | KERNEL.md ABI rule |
| 6 | An AI spending cap for customer sites in free mode (a config switch or a per-site cap) | S | 0–15 | before first customer, if the assistant is on | FD-47 (the visitor assistant stays "later") |
| 7 | Live commercial SMS and payment: the Kavenegar line or #502 (Melli Payamak), and the Zibal merchant | activation | 0 | before first customer | FD-21, FD-41 |
| 8 | An owner principal on `engine_run` and a requester on `engine_approval` | S–M | 0 (engine crate) | before external automation | FD-56(3), gap:agents.owner-identity |
| 9 | Enforce `max_sends_per_channel_day`, and refuse config fields that are not enforced | S | 0 | before external automation | FD-55 conditions |
| 10 | An optional idempotency key on provider `send`, with the outbox row id passed through | M | ~10–20 (`core-change`) | before external automation | KERNEL.md outbox |
| 11 | An SMS log with per-site counts | M | ~20–40, or 0 with a module-side counter | before external automation | #343, FD-53 |
| 12 | #234 (the list of commands that may never be agent tools) and #235 (R3 means two things), settled as tests | S | 0 | before external automation | FD-56(2) |

Total kernel cost of items 1–12: about 30–75 lines, which already exceeds the 42 left. **Recommendation:** spend the budget only on item 10 (the provider trait has to live in core) and do item 11 module-side. Keep everything else in the engine crate, the server, CI or the data files.

## 8. What the international lane will need later (FD-52), without building it now

- **Provider guarantees.** Each provider config carries a lane (`iran` or `foreign`), and a config lint refuses a foreign host on an Iran-lane site (fitness function `ff:iran-critical-path-iranian`). Foreign providers pass the same contract suites (ADR 0029 point 3). A per-site provider activation record shows which provider is live, on whose account. Neither lane's critical path depends on the other.
- **Localization guarantees.** Market comes from the lane and becomes its own site setting. Rules such as phone formats, currency, default providers and the timezone read the market, never the `languages` setting. The existing phone coupling (ADR 0028 slice 2c) is listed as the one exception (`ff:market-not-language`). Currency joins the money type before a non-IRR price book exists (FD-53 EUR reference). The engine's day windows read the site timezone. Wording moves from fixed (fa, ar, en) tuples to per-language catalogues before a fourth language is added.
- **Entitlement guarantees.** A sale is recorded at the solution × feature × market level (FD-53) and derives from the validated feature set the customer received (FD-56(4)). It is never charged twice. `modules.set_enabled` checks it (`ff:entitlement-gate`). Market availability is a column, not a separate binary.

None of this blocks Fars dental. The one thing to do now is the cheap rule in `ff:market-not-language`: no new code couples market behaviour to language.

## 9. Fitness functions to add first

1. `ff:release-image-built`
2. `ff:feature-set-consistency`
3. `ff:upgrade-fixture-current` and `ff:customer-release-fixture`
4. `ff:event-schema-compat` and `ff:api-contract-compat`
5. `ff:never-agent-tools`
6. `ff:engine-run-has-owner`
7. `ff:provider-send-idempotency`

Then `ff:send-caps-enforced`, `ff:no-self-approval` and `ff:iran-critical-path-iranian`. Thirty checks already exist and nine partly exist; they stay required, among them F20–F22, K1–K3, h0_safety, the conformance suites, the deploy wrapper tests, the no-foreign-requests e2e test and the FD-51 script budget.
