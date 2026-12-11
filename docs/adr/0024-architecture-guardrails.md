# 0024 — Architecture guardrails: ratchets, a generated map, one-way doors · two-way

**Status.** Accepted 2026-12-11 by the founder (safe-now set A of the execution plan). F23 is a target pending a separate approval (see below).

**Context.** The rules that keep the kernel small were written down but not executed, and the code drifted under them. On 2026-12-11 `crates/core/src` held 24,177 lines against about 2,800 in all modules together; money (plans, payment, wallet) lives in the kernel while the `KERNEL.md` "Admitted" table is empty. A rule that only lives in prose does not survive many contributors, human or AI. Rules have to run.

**Decision.**

1. **Fitness functions run as ratchets** in `crates/core/tests/architecture.rs` (baseline §12). Each one records today's state and fails when it gets worse:
   - **F20** kernel line budget (24,500 lines of Rust under `crates/core/src`);
   - **F21** no industry terms in kernel code (two known wording occurrences in `site/blocks.rs` are listed and may only be removed);
   - **F22** module-to-module crate dependencies only from an allow-list with a reason (today: `fleet → crm`, test-only).
   Loosening a ratchet is an edit to that file, visible in review.
2. **A generated system map.** `docs/architecture/SYSTEM_MAP.md` lists every compiled module and every registered command with its permission and autonomy. It is produced from the registry by `crates/modules/all/tests/system_map.rs`; `cargo test` fails when it is stale. It is never hand-edited. Reviewing its diff is how a change in the system's shape is noticed.
3. **One source of truth stays `ARCHITECTURE_BASELINE.md`.** This ADR adds rows to its §12; it does not add another architecture document.
4. **One-way doors** — decisions that become expensive once real customers and data depend on them. Each needs, before the first real customer data touches it: an ADR, a disposable spike, a shadow run where an existing mechanism is being replaced, and a written reversal plan.
   - money records and the future ledger (K11, ADR 0011);
   - event and audit schemas and the hash chain (K2);
   - identifier formats (K14, ADR 0022);
   - one SQLite per business (ADR 0020);
   - the public `/v1` API and the pack format;
   - the meaning of *organization* (below).
5. **Organization, defined (no code yet).** An organization is the legal and operational unit a record belongs to: a business, and later a branch of one. It is distinct from a *site* (one deployment with one database) and from an *account* (who pays Karbaft). Today each database holds exactly one site, one organization and one account. The distinction is what chains need, what moving a business between databases needs, and what Moadian invoices need (they are issued per legal entity and its economic code). It does not model networks or marketplaces, which need relationships between organizations rather than a column. The column is added when the first multi-branch customer arrives; backfilling it is one value per database.
6. **The execution model is a hypothesis, not a decision.** "Code defines the words (entity types with behaviour, commands, guards, metric formulas, ports); runtime composes the sentences (workflows, goals, pages, roles, settings, custom fields)" is under test in four disposable experiments. Related rules already in force or accepted: K9 (configuration binds only registered names) and ADR 0010 (runtime custom fields).

**F23 (target, needs approval).** A CI check that fails a pull request changing `crates/core/src` or `crates/core/migrations` unless it carries a `core-change` label, so growing the kernel is a founder-visible decision. It adds a gate to the PR workflow, so it waits for its own approval.

**Consequences.** A kernel change now has to be argued against a number. The map makes shape changes reviewable without reading code. The ratchets do not shrink the kernel; moving money and other business logic out of it happens when that code is next touched, not in a rewrite.
