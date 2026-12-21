# 0025 — Engine approvals: the approver executes · one-way (the path)

**Status.** Accepted 2026-12-13 by the founder. Built in #227 (with #219, #220 and #228 before and beside it).

**Amended 2026-12-21 by ADR 0037.** The approval store is the kernel's proposal store; the rule "the approver executes" stands; `engine.approval.decide` stays as an alias.

**Context.** The agent engine (`crates/engine`, phase A in #220) runs durable agent runs and kept its own approval queue. A person approved an agent's action there, and a background worker later ran it **as the agent actor**. The kernel refuses that by design: under K4 an agent writes only through approval, and the F1 fitness test asserts that an agent holding every permission is stopped by every command except a reviewed allowlist. So an approved action never happened.

The kernel already solves the same problem for page edits. `changeset.approve` runs each queued op through `Commands::run` **as the approving person**, with `cause = changeset:<id>` on its events (ADR 0016). Changesets accept only commands the kernel can simulate and preview, on purpose, so they cannot carry a CRM write or an outbound send.

Four options were weighed (full reasoning: [`docs/superpowers/specs/2026-12-13-engine-approval-model-rfc.md`](../superpowers/specs/2026-12-13-engine-approval-model-rfc.md)): execute at decision time as the approver; execute later as the approver; generalise changesets to every command; or let an agent through the kernel gate when it carries an approval. Only the first needs no kernel change and keeps K4 and F1 exactly as they are.

**Decision.**

1. **The approver executes.** The engine keeps its approval store. `engine.approval.decide` with approve runs the command through `Commands::run` under the approving human's context, with `cause = engine:<run_id>:<step_no>`, and stores the result. The runner never executes an approval-gated command; it finishes the step from the stored result. The approver must hold the command's own permission, so nobody approves what they could not do themselves. Events name the human; the run is in the cause.
2. **Kernel autonomy is a floor under the engine's risk tiers.** `Never` is never offered to a model and never approvable; `Ask` always needs approval; only `Auto` lets the config's tier decide. Checked against the registry when the engine config loads, and again in the gate.
3. **Exactly once.** An effect counts as applied when an event carries its cause. Decisions take one in-process lock. An approval whose effect already happened is settled as approved — never expired, never rejected — with the decider read from the effect's own event.
4. **Approvals expire** after `approval_ttl_hours` (default 24).
5. **The kill switches hold approvals too.** While `pause_agents`, the run's `pause_role` or `hold_outbox` is on, approving is refused (`approval.held`); rejecting always works.
6. **Reads become `Auto` one reviewed entry at a time** in the F1 allowlist; `knowledge.search` is the first (#228).
7. **Page and theme edits by engine roles will use changesets,** which can preview them. Not built yet.

**Consequences.**

- Two approval stores exist: changesets (page and theme edits, previewable) and engine approvals (everything else). A person should see them as one list; that surface is not built.
- The command runs with the approver's permissions and its output is stored and shown to the model and its provider. Which commands may never be engine tools is open (#234).
- The design assumes one server process per database: the decision lock is in-process (ADR 0020).
- R3 currently means both "outbound" (Rule of Two, `hold_outbox`) and "any kernel-`Ask` command" (the floor's load check), which is stricter than this decision requires (#235).
- A new test (`k1_every_change_carries_the_callers_cause`) asserts that every command which changes business data writes an event carrying the caller's cause, because exactly-once depends on it; four commands it cannot check are listed by name.
- Rolling back to the phase-A engine is not supported once approvals have expired or a config carries `approval_ttl_hours`.

**Reversal.** Execution lives in `crates/engine/src/approval/decide.rs` and the runner's resume path. Moving to generalised changesets or a kernel-gate exception later changes where execution happens; the approval rows, content hashes and stored results stay valid.

**Open work.** #234, #235 (decisions), #236 (two resume edge cases; fixed in #247), #237 (deploy check; fixed in #248), #238 (follow-ups).
