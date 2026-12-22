# 0575 — The envelope: what enters or leaves a business's space is labelled at the door · one-way

**Status.** Proposed 2026-12-22. Part A of stage 8 of the AI lane (its plan is pull request #791, not yet merged), which amends `docs/superpowers/plans/2026-12-18-envelope-phase0.md`. Design: `docs/superpowers/specs/2026-12-18-envelope-design.md`. The founder accepted the first version's defaults E8-1 to E8-11 on 2026-12-22; for E8-11 see Consequences. Builds on ADR 0037 (proposals and the inbox) and ADR 0052 (the AI gate).

**Context.** A message, a form, a file and a photo each came in through their own door, and each door decided for itself how far to trust what it took and how private it was. Nothing recorded those two facts in one place, so nothing later (a model call, a share link, a reply) could check them. The assistant cannot safely read a photo or a PDF until they are recorded.

**Decision.**

1. **One row per thing that enters.** Table `envelope` holds its identity (id, direction, type and version, the source's own key), its origin (channel, principal, when it happened and when it was received, whom it concerns), its labels (trust, sensitivity, end of retention, visibility, consent) and its payload (inline up to the type's cap, or a reference to a stored object with its hash, type and size). A file's bytes stay in storage.
2. **The door sets the origin and the labels, in process.** A door admits with `envelope::admit_in`, inside its own transaction and under its own command's name. There is no admit command: the caller of a command could name its own source and principal, and those are the door's to set. `NewEnvelope` has no field for trust, sensitivity or state. Trust is the lower of the channel's ceiling and the type's default, and never above the trust of the envelope it was made from. Sensitivity is the stricter of the channel's and the type's; the order is public, business, personal, financial, location, medical. A type id is 1 to 64 of `a-z`, `0-9`, `.`, `_`, `-`, so it is never free text. The door's actor needs `envelope:admit:<type>`.
3. **Types and channels are declared, in code, at boot, through `core::sdk`.** A module declares a type with `ModuleBuilder::receptor` (id, version, direction, inline cap, default trust and sensitivity, days kept, the channels it may use, a check of its payload) and a door with `ModuleBuilder::channel` (its trust ceiling and its default sensitivity). The types are `sdk::envelope::{Channel, Receptor, Direction, Trust, Sensitivity}`. One type has one definition: declaring it twice, differently, stops the boot. So does a channel.
4. **An unknown type is quarantined.** It is stored as `quarantined`, trusted as `external`, at least `personal`, given a keep-until date 30 days ahead, and it is the source of nothing. An unknown channel is refused.
5. **The same source and key is one envelope.** A second admit with the same channel and `dedupe_key` returns the first envelope and writes nothing. The same key from another channel is another envelope.
6. **What is derived never loosens.** An envelope made from another (`caused_by`) takes the strictest sensitivity, the earliest end of retention and the most private visibility of its sources; a source without consent leaves none (`envelope::inherit`). This holds after the source is tombstoned: its payload and the hash of a short payload are blanked, its labels stay.
7. **Events carry labels, never a payload.** `envelope.admitted`, `envelope.quarantined` and `envelope.tombstoned` hold the type, the state, the trust and the sensitivity.

**Shipped dark.** No module of the product declares a channel or a type, so on a booted site the registry is empty and nothing can be admitted; no command is registered and no existing door is moved. A test asserts the empty registry for both builds (every default feature, and leads only). Files are the first consumer (Part B of the same plan).

**What comes with the stage that uses it.** The migration also creates `envelope_artifact` and `envelope_link`; `envelope_artifact` stays empty until the senses stage, which adds the artifact path (a processor's transcript or OCR, accepted by a person through the one approval store). The door out (`envelope.send`) comes with the outbox as a consumer, holding no second copy of a message's text or recipient. Where a model call on labelled content may go is decided with the AI gate in the senses stage, to match the founder's setting for redacted text.

**First tasks of the next slice, before the first real row is written.** Apply the keep-until date (a sweep that tombstones what is past it) and the quarantine's 30 days; give `envelope::tombstone_in` its callers (the owner's delete of what the envelope carried). `core::sdk::envelope` does not yet export `admit_in`, `NewEnvelope`, `Payload`, `PrincipalKind` or `tombstone_in`; the files slice needs them first. The pull request that adds the artifact path makes a rejected or expired artifact lose its text.

**Consequences.**

- The kernel grows by 824 lines (`crates/core/line-budget/575-envelope-spine.txt`).
- The envelope enters the kernel with no consumer in use. This is an exception to the two-consumer rule of `KERNEL.md`, and the founder gave it: decision E8-11 of the stage 8 plan, answered by him on 2026-12-22 ("merge dark now"). Its review date is 2027-02-20, by which files use it and a second consumer (the outbox or the Bale path) is named.
- New names. Tables `envelope`, `envelope_artifact`, `envelope_link` (migration `20261222213000_envelope.sql`, which only adds). No command. `AppState.envelopes`.
- Compared with the phase 0 plan: admission is an in-process function, not a command; a stored object is admitted by the store that holds it, so a caller cannot supply a hash.

**Reversal.** One-way once a consumer stores envelopes: the labels live in stored data. Until then, dropping the three tables undoes it, since no door was moved.
