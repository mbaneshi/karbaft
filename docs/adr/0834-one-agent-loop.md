# 0834 — The chat assistant is a run of the engine · two-way

**Status.** Proposed 2026-12-23. Built as package G of the AI lane (#834, #628; plan: `docs/superpowers/plans/2026-12-22-primitives-stage6-one-agent-loop.md`). Off on every site until the founder turns it on. Follows ADR 0025 (the engine), 0037, 0051 (runs with an owner) and 0052 (the AI gate). Primitive 4 and stage 6 of the AI-native primitives program.

**Context.** Two loops called a model: the chat assistant in the kernel (`agent/turn.rs`) and the engine's runner. The engine's kill switches, lease and journal did not cover the chat.

**Decision.**

1. **One loop.** Each chat turn, from the dashboard or from Bale, is one engine run of kind `chat`, created already claimed by the request and worked inline. The tick never claims it. The runner has one seam, `RunKind`, for what differs.
2. **Nothing the assistant asks for runs.** A page edit is simulated and drafted, a record change is dry-run and proposed. One settle step files the changeset and the proposals and appends the history. Each part of it is done at most once.
3. **The switch.** `engine.assistant.set` sends a site's chat through the engine. Off until set, so the kernel's path stays the way back.
4. **Limits.** A chat run keeps six model calls a turn and the wallet. The engine's money limits per day and per month stay for background runs (founder decision F-1a).
5. **Text does not stay.** When a chat run ends, what the person wrote and every step's output are cleared from the run. The history is `agent_message`, kept 90 days (FD-11).
6. **Records are kept 90 days** (founder decision F-2a, answered by the founder on 2026-12-22). A finished run, chat or not, is removed from the live database 90 days after it finished, with its steps, its decided approvals and, for a chat, its turn row. A run that is queued, running, parked or waiting is never removed, nor is one with an approval still pending. What stays: `engine_spend` (money, no text), the pinned configs, and the key of a workflow run (`engine_run_key`), so that ADR 0051's rule holds: the same key starts one run.
7. **A cut-off chat turn is ended.** A chat run can be left `running` by a restart or an error, with its text. A run whose lease is held is never touched. One left for an hour, long enough for its message to be delivered again, is finished if its settle step had begun and failed otherwise, which clears its text. A settle step that still fails after seven days is failed too. Nothing more is filed for a person who has been removed: their cut-off turn is failed, settle step begun or not. The seven days are counted from when the run was created.
8. **A person who is switched off.** `RunStore::end_owned_by` ends every unfinished run of an owner: cancelled, its worker fenced, a chat run's text cleared and its key freed unless something was filed. It files nothing and calls no model. Removing a user does not call it yet.
9. **When the sweep runs.** With the daily retention task, at start-up and then every 24 hours, whether or not the switch is on. It logs counts only.

**Consequences.**

- A chat turn that is cut off and never delivered again keeps its text for about a day at most, or seven days if its settle step keeps failing.
- A Bale message delivered again after 90 days is a new turn, as with the kernel's `bot_turn` rows.
- A workflow run older than 90 days can no longer be looked at. Asking to start it again with its key returns its id and starts nothing.
- A turn given up after seven days may leave a changeset or a proposal whose reply is not in the history. The owner still decides it in the inbox.

**Reversal.** Turn the switch off and chat runs on the kernel's path, until that path is removed. The sweep is one call in the retention task. An older binary does not read `engine_run_key`, so after going back a workflow key whose run was removed can start a second run.
