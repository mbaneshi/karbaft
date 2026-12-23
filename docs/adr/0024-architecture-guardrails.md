# 0024 — Architecture guardrails: ratchets, a generated map, one-way doors · two-way

**Status.** Accepted 2026-12-11 by the founder (safe-now set A of the execution plan). F23 approved the same day (see below).

**Context.** The rules that keep the kernel small were written down but not executed, and the code drifted under them. On 2026-12-11 `crates/core/src` held 24,177 lines against about 2,800 in all modules together; money (plans, payment, wallet) lives in the kernel while the `KERNEL.md` "Admitted" table is empty. A rule that only lives in prose does not survive many contributors, human or AI. Rules have to run.

**Decision.**

1. **Fitness functions run as ratchets** in `crates/core/tests/architecture.rs` (baseline §12). Each one records today's state and fails when it gets worse:
   - **F20** kernel line budget (24,500 lines of Rust under `crates/core/src`);
   - **F21** no industry terms in kernel code (two known wording occurrences in `site/blocks.rs` are listed and may only be removed);
   - **F22** module-to-module crate dependencies only from an allow-list with a reason (today: `fleet → crm`, test-only).
   Loosening a ratchet is an edit to that file, visible in review.
   The line budget is a review trigger, not a target: the goal is the least total complexity in the system, and moving code out of the kernel only to satisfy the number, without making the whole simpler, is a regression.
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

**F23, since 2026-12-23 (FD-63): a second session runs a kernel change before it merges.** The founder took the label check away. A pull request that changes `crates/core/src`, `crates/core/migrations` or `crates/core/Cargo.toml` merges without the founder when both hold:

1. A session that did not write the change has run it, not only read it, and the pull request says who, at which commit, what was run and what was found. A new commit in those paths needs a new run.
2. Every required check is green.

`release-agent`, the only merger, looks for the first one and merges nothing without it. Unchanged: the ratchets F20 to F22, what the one-way doors in point 4 ask for before real data, and the founder's own go for a production step. The label stays as a plain marker that groups the release notes; it authorizes nothing.

**F23 as it was from 2026-12-11 to 2026-12-23 (history).** `.github/workflows/core-change.yml` failed a pull request that changes `crates/core/src` or `crates/core/migrations` unless the `core-change` label was on it and the timeline showed it was applied by a login in the repository variable `CORE_CHANGE_AUTHORIZERS` (default: the founder). The label means explicit founder authorization; a coding agent never applies it, never creates it, and never edits that variable.

*Known limit, stated plainly:* while coding agents act through the founder's own GitHub account, GitHub records the founder as the actor whichever of them applied the label, so this check alone cannot prove a human did it. Two layers close the gap: (1) agents are denied the label commands in the founder-owned local permission file, which agents cannot edit; (2) the durable fix is a separate GitHub identity for agents (a bot account or app with write but no label rights on `core-change`), which is a founder decision. Until then the check is a strong convention, not a proof.

**Consequences.** A kernel change now has to be argued against a number. The map makes shape changes reviewable without reading code. The ratchets do not shrink the kernel; moving money and other business logic out of it happens when that code is next touched, not in a rewrite.
