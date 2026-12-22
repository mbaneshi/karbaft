# 0052 — The AI gate: one door for a model call · two-way

**Status.** Accepted 2026-12-22 (decision W4 in `docs/superpowers/plans/2026-12-22-ai-lane-parallel-packages.md`). Built in #628, package E. Primitive 7 of `docs/superpowers/plans/2026-12-20-ai-native-primitives.md`.

**Context.** Two loops call a model: the chat assistant in the kernel and the runner in the engine. Each held the wallet before the call and captured after it, in its own code. Only the assistant wrote a telemetry row, so a call the engine made was billed but never listed. A site had no switch for AI at all.

**Decision.**

1. **One door.** `AiGate::call` in `crates/core/src/capability/gate.rs` is the only code that sends a request to a provider chain, holds the wallet for a model call, or writes an `ai_invocation` row. `AiSender::complete` is now private to the kernel. The assistant and the engine's runner both call the gate and do none of those three things themselves.
2. **A fixed order.** Decide by the site's setting. Replace personal data in the request (the `Redactor` the caller passes, as before). Hold the wallet for the price list's estimate. Call the providers in order, with failover. Capture the real cost. Write one row. A call that the wallet cannot cover, or that every provider fails, also leaves one row and no open hold.
3. **The site's setting.** A new settings group, `ai`, with one field `mode`: `off`, `online` or `local_only`. A site that never saved it is `online`, which is the behaviour before this record. `off` lets no call through: nothing is held, nothing is sent and no row is written. `local_only` lets a call reach only a provider that says it is local. The group is saved through `settings.update` like every other group: by a person who holds `settings:write`, which on a new site is its owner. An agent may only propose that command and a person approves it. A changeset cannot carry it.
4. **A local provider says so.** `AiProvider::is_local` is false unless a provider answers otherwise. An `[[ai]]` entry in the site config may carry `local = true`; the operator vouches that this model runs on the site's own machines. With `local_only` and no local provider, the gate answers `NoLocalModel` before it holds anything.
5. **One name for a call.** A call carries the turn or step it belongs to (`turn_ref`) and its number there (`call_index`). The wallet hold is `ai:<turn_ref>:<call_index>` and the same pair keys the telemetry row, so the ledger and the telemetry join by one rule for both loops. An engine step's `turn_ref` is `engine:<run>:<step>`; its holds were `engine:<run>:<step>:<n>` before and are `ai:engine:<run>:<step>:<n>` now.
6. **Numbering stays with the caller, the rule lives in the gate.** `AiGate::next_index` gives the first number of a turn that no earlier attempt used: one past the highest among its holds and its rows. `AiGate::release_open` releases the holds a crashed attempt of a turn left open. The assistant asks `next_index` when a bot turn is retried. The engine asks both before each model step, under its spend lock.
7. **Routing stays in the engine.** The engine still picks a run's providers by its pinned config, and its retries and circuit breaker still wrap each provider. It hands the chain to the gate with `AiGate::over`.
8. **An answer the wallet did not charge.** If the capture fails after the model answered, the gate returns `NotCaptured` with the answer inside and writes the row as an error. Each caller keeps its own rule: the assistant fails the turn and does not use the answer; the engine uses it, because repeating the step would pay the provider twice.
9. **What a caller sees when the site says no.** The assistant's API answers `ai.off` (403) or `ai.no_local_model` (503). An engine run waits and is checked again after a minute, as it is for a control switch, and writes no step while it waits. If the setting changes in the instant between that check and the call, the step is recorded as failed and the run waits as it does for a provider that is down. The Bale hub tells the person which of the two it is.
10. **The telemetry row for an engine call.** `turn_ref` is the step, `conversation_id` is the run id, `agent_sub` is the role's agent and `actor_sub` is the engine's owner.

**Consequences.**

- Every model call is listed in `ai_invocation`, whichever loop made it.
- A new caller of a model has one function to call and cannot skip the setting, the wallet or the row.
- The kernel's `capability` code now reads the `ai_invocation` table through `agent::telemetry`.
- Each model call reads the price list once. The assistant reads the `ai` setting once per call; the engine reads it twice, once before it starts the step and once in the call.
- An engine hold left open by a crash before this change keeps its old name; it is not released by the retry and expires after 15 minutes like any hold.
- Not built: a label on each call for how sensitive its content is, and the rule that pictures and sound never go online. They arrive with the envelope. Routing by task class inside the gate is not built either; the engine keeps it.

**Reversal.** The setting can be left at `online` for every site, which is the old behaviour. The gate is one file and two call sites: each loop can take its hold, call and capture back by calling the wallet and the sender directly, after `AiSender::complete` is made public again.
