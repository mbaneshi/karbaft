# 0037 — Proposals and the inbox: one store for what waits for a person · two-way

**Status.** Accepted 2026-12-21. Built in #685 (plan: `docs/superpowers/plans/2026-12-20-primitives-stage2-proposals.md`). Amends ADR 0025 in one point: the approval store is the kernel's.

**Context.** Three stores held "waiting for a person": the engine's approvals, page changesets and CRM drafts. Each had its own screen or none, and nobody told the owner when something waited. The AI-native primitives program (`docs/superpowers/plans/2026-12-20-ai-native-primitives.md`, primitive 3) asks for one primitive for this.

**Decision.**

1. **A proposal is one command call that a non-human wants and a person must decide.** Table `proposal`: origin, the proposer's key, command, input, a content hash, summary, provenance, effect key, proposer, status (`pending`, `approved`, `rejected`, `expired`), result and times. The same request twice (same origin, key and content) returns the same pending row. Pending proposals are capped per origin, 50 by default.
2. **The approver executes (ADR 0025 stands).** Only a person decides. An approval runs the command through the registry as that person, with the proposal's effect key as the cause. A command whose autonomy is `Never` never runs through a proposal. A command that fails leaves the proposal pending. A crash between the command and the mark is settled from the event log and never runs the command again.
3. **An origin may set a guard** that is asked before an approved command runs. The engine's guard keeps what is engine business: the run still waits on this approval, and the run's role is not under an emergency stop.
4. **The engine keeps a thin adapter.** `ApprovalStore` and the two commands `engine.approval.decide` and `engine.approval.list` stay as aliases, with their permission `engine:approve`. They decide and list only proposals of origin `engine` (ADR 0022: a shipped name is not removed quickly). `proposal.decide`, with permission `proposal:decide`, decides any proposal. The table `engine_approval` stays in place and is no longer read. Its rows were not copied, because no production code creates an engine run yet.
5. **Error codes are the engine's, unchanged:** `approval.decided`, `approval.expired`, `approval.stale`, `approval.held`.
6. **The inbox is a read over sources.** A source lists what waits, oldest first and bounded, only to an actor who may read it, and names the commands that approve and reject each item, each only to a reader who holds that command's permission. A proposal's input is listed only to a reader the registry would let run the proposed command. Only a person reads the inbox: any other actor gets an empty list. The sources are proposals, page changesets, and whatever a module declares through `ModuleBuilder::inbox_with` (CRM drafts first). Changesets and CRM drafts are listed, not copied into proposals: their own approve commands are for people only, and each keeps its one state. One failing source does not hide the others. `GET /v1/inbox` serves the list. Decisions go through the existing commands route. The response is marked not cacheable.
7. **Two kernel jobs (ADR 0031).** `proposal.sweep` runs every 10 minutes. It settles due proposals and blanks `summary`, `input` and `result` of proposals settled more than 30 days ago, at most 500 expiries and 500 blankings per pass, in one transaction. A pending proposal is never blanked. A pass that finds a decision in flight does nothing; the next pass takes what is due. `inbox.notice` runs every 30 minutes. It tells the owner by Bale, at most once in 24 hours, how many items wait. The message holds the count only. It sends no SMS.
8. **Events carry names, ids, hashes and counts only.** Never the input, the summary or the result. The events are `proposal.proposed`, `proposal.decided`, `proposal.expired`, `proposal.blanked` and `proposal.listed` on subject `proposal`, and `inbox.noticed`; these are stored names (ADR 0022). The permissions are `proposal:read`, `proposal:decide`, `proposal:system` and `inbox:system`, with `engine:approve` kept for the aliases.
9. **The dashboard screen `/inbox`** lists the items. Nothing is approved from it unless its card shows all of what will happen: a proposal's card shows the command and its input and offers approve and reject. A page changeset's card shows its pages, and a CRM draft's card its channel and reason; each offers reject and a link to its own screen, where the preview or the recipient is shown and the approval is made. A refusal is shown on the card, or above the list when the item has left it.

**Consequences.**

- The inbox is a read over three stores until page changesets move onto proposals. That is a later stage, through the dry run that the next stage of this work (stage 2b) adds.
- The engine's adapter and aliases are about 290 lines where its store was about 800.
- A proposal's text is blanked 30 days after it is settled, once the sweep has run.
- Export and erase for proposals arrive with the program's export stage.
- The menu shows no live count; the heading of the screen does.
- The decision lock is in-process, so the design assumes one server process per database, as before (ADR 0020).
- Stage 2b of this work adds `submit`, the dry run, and the assistant proposing record changes.

**Reversal.** The engine can take its store back by pointing its adapter at its own table again; `engine_approval` is still there. The inbox and the two jobs can be removed without touching the stores they read.
