# 0050 — Read projection: a record says what an agent may read, and the kernel generates the reads · two-way

**Status.** Accepted 2026-12-22. Built in #628 (package C of `docs/superpowers/plans/2026-12-22-ai-lane-parallel-packages.md`; the program is `docs/superpowers/plans/2026-12-20-ai-native-primitives.md`, primitive 6 and Revision 1 change 2).

**Context.** An agent that works on business data needs to read it. Until now each need got its own hand-written read command (`appointment.day`, `knowledge.search`, the assistant's page reads), and each one decided for itself which fields to leave out. The record's own definition is the place that knows which fields are safe.

**Decision.**

1. **A field is marked in the record's schema.** The keyword `x-agent: true` on a top-level field says an agent may read it. It sits in the same closed vocabulary as `x-label` and `x-hidden` (ADR 0032), and is checked at boot like them. A field without the mark is never returned. There is no second list in code.
2. **The kernel generates two commands for a record with at least one marked field:** `<type>.read {id}` and `<type>.find {where, limit}`. A record with no marked field gets neither. They are generated beside the record's create, update and delete, and a disabled module's reads are off like its other commands.
3. **The answer holds only the marked fields.** `read` returns the id and those fields. `find` returns rows newest first by creation time, at most 50 (20 when no limit is given), each with its id and those fields.
4. **Only a marked field can be searched.** `where` compares marked fields with plain values (a string, a number, true or false) for equality. A condition on any other field is refused with `field.not_readable`, so a search cannot tell whether a name or a phone is on file.
5. **Who may run them.** The permission is `<type>:read`. The autonomy is `Auto`: an agent runs a read itself, because the answer is limited to the reviewed fields. A visitor is refused, whatever permissions it was handed.
6. **Each call is audited without values.** One event per call: `<type>.read` with the record's id, or `<type>.found` with how many rows came back and which fields were searched on. Both carry the names of the fields returned. Neither carries a value.
7. **The marked fields are reviewed in one place.** A server test (`AGENT_READABLE` in `crates/server/tests/h0_safety.rs`) lists, per record type, exactly the fields an agent may read. Marking a field without changing that list fails the test.
8. **First consumers.** `lead` marks the page it came from and its status. Its name, its phone and the free text the visitor typed are not marked. `shop_product` marks its name, code, category, price, stock, description and whether it is published.
9. **A field of free text a person typed is marked only by a founder decision.** Every model call passes through the redactor, which replaces phone numbers, email addresses and card numbers. Other words in a text are sent as written, a name included. So marking such a field is a choice about what a model may see, and it is made per field, on the reviewed list.

**What is stored about a person.** The audit events hold ids, field names and counts. An engine run that calls a read keeps the answer in its step record, as it keeps every tool result. With the fields marked today that answer holds no personal data.

**Consequences.**

- A new need to read a record is a mark on a field and a line in the reviewed list, not a new command.
- The lead follow-up (the program's first proactive run) can see which page a lead came from and its status. Seeing the visitor's message needs the decision in point 9.
- Every read by an agent writes one event, so a busy agent adds rows to the event log.
- `find` compares for equality only. Ranges, text search and sorting by a field come when a consumer needs them.
- The chat assistant is not offered these reads yet; the engine's roles get them through the command list. Offering them in chat follows once the assistant's record proposals are merged, so it can find the record an update names.
- `appointment.day` and the other hand-written reads stay as they are; they return shaped answers a projection does not give.

**Reversal.** Remove the marks: a record with no marked field has no generated read. The keyword and the generator can then be removed without touching stored data.
