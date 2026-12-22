# The shared contract: one crate every client, device and adapter builds on. Plan

> **For agentic workers:** this plan is not built until the founder has answered the table "Decisions for the founder" at the end. Then build it stage by stage, tests first. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Issues:** #589 (execution across Android, desktop and cloud machines), #459 (MCP server design), #733 (third-party types in the public SDK), #611 (provider contracts), #575 (the envelope) · **Box:** 1 (the engine). No customer data is stored by anything here.

**Goal:** What a program needs to know to talk to a karb site lives in one small crate with no database, no web server and no async runtime in it. The dashboard, a desktop app, an Android app, a device that runs commands, the hub and an MCP adapter all read the same definitions, and a test fails the build when the site and the crate disagree.

**For a business owner:** nothing changes on screen. This is what lets the same site be used from a desktop app and a phone app, and be driven by a device in the office, without each of them guessing how the site answers.

## What already stands

- ADR 0007: the API is versioned under `/v1`, errors are problem+json with a stable `code`, and it is the only way the dashboard talks to the server. It names mobile apps and MCP clients as the reason.
- `crates/fleet-proto` is the pattern to follow: a small Apache-2.0 crate with the wire types and signatures the host agent and the control room share. It depends on neither the kernel nor a database.
- Five of the API's routes describe the site to a client: `/v1/commands`, `/v1/agent/tools`, `/v1/schema`, `/v1/views` and `/v1/inbox`.
- The dashboard keeps its own copy of the answers' shapes by hand: 27 types in `web/dashboard/src/lib/types.ts`.
- The hub and every provider crate depend on the whole kernel to reach a few types and traits.
- The envelope's design and its plans (`2026-12-18-envelope-design.md`, `2026-12-18-envelope-phase0.md`, and stage 8 in draft pull request #791) define its labels: type, trust, sensitivity and state.

## Architecture

One new crate, `crates/contract` (package `karb-contract`). Its rules:

- **Dependencies:** `serde`, `serde_json`, `schemars`, `thiserror` and `http`. Nothing else. A test in the crate fails when another dependency appears.
- **Content:** plain data types with their JSON form, the constants a client needs (paths, limits, error codes), and pure checks. No I/O.
- **Direction:** the kernel and the server depend on the crate, never the other way.
- **Versioning:** the crate follows the API's version. A field is added, never renamed or removed, inside `/v1` (ADR 0007).
- **One source for other languages:** each type derives its JSON Schema. A small tool writes the TypeScript the dashboard uses from those schemas, and later the Kotlin the Android app uses. A generated file is committed, and a test fails when it is out of date.

What goes in, in five groups:

| Group | Types | Who reads it |
|---|---|---|
| Calling | the problem+json error and its codes, a command call and its answer, the autonomy levels, a command's description, a tool's description | every client |
| Deciding | a proposal's card in the inbox, its preview, approve and reject | dashboard, desktop, Android, Bale |
| Showing | a record's schema with the `x-` vocabulary, a node, a view document | every screen, on every surface |
| Carrying | the envelope's labels: type, direction, trust, sensitivity, state, the content hash's form | channel adapters, devices, the envelope's own code |
| Running | a device's check-in: who it is, what it can do as typed tools, the signed commands it is sent and the results it returns | the host agent, a desktop, a phone, a cloud machine |

The "Running" group grows from `fleet-proto`'s outbound check-in, which already has signed commands, time limits and replay protection for a host. `fleet-proto` stays as it is until that group has a second consumer; then it becomes a thin layer over the contract.

## Stages

Each stage is one pull request. Stage 1 adds no kernel line.

### Stage 1: the crate, and a test that it matches the site

**Files:** new `crates/contract/` (`Cargo.toml`, `src/lib.rs`, `src/problem.rs`, `src/command.rs`, `src/inbox.rs`, `src/view.rs`); one line in the workspace `Cargo.toml`; new test `crates/server/tests/contract_matches.rs`.

The crate defines the "Calling", "Deciding" and "Showing" groups as they are answered today. The kernel is not changed: the new test starts a site, calls the five describing routes and a failing command, and reads every answer with the crate's types, refusing unknown fields. A change to an answer that the crate does not know then fails the build.

- [ ] Tests first: `every_command_description_reads`, `a_refused_command_reads_as_a_problem_with_its_code`, `the_inbox_reads`, `every_view_document_reads`, `every_record_schema_reads`, `the_crate_has_no_other_dependency`.
- [ ] Implement, run the crate's tests and `cargo test -p karb-server --test contract_matches`, commit `feat(contract): the shared contract crate, checked against a running site`.

### Stage 2: the dashboard's types are generated

**Files:** a small tool under `tools/` that writes TypeScript from the crate's schemas; `web/dashboard/src/lib/types.ts` split into a generated file and what is the dashboard's own; a test that the generated file is current.

- [ ] Tests first, implement, `pnpm -C web/dashboard check` and `test`, commit `feat(dashboard): API types come from the shared contract`.

### Stage 3: the kernel uses the crate's types (`core-change`)

The kernel's own copies of the wire types become the crate's. The kernel shrinks: the pull request carries a negative line claim. The hub depends on the contract and no longer on the kernel.

- [ ] The server's two safety suites and `kernel_invariants.rs` pass unchanged. Commit `refactor(core): wire types come from the shared contract`.

### Stage 4: the envelope's labels

After the envelope's spine has merged (stage 8, Part A): its labels move to the crate, so a channel adapter or a device names a type and a trust level with the same words the kernel checks. The kernel still derives trust at the door; the crate only names it.

### Stage 5: a device that runs commands

The "Running" group, with the host agent as its first consumer and a desktop as its second. A device dials out, proves who it is with its key, lists what it can do as typed tools, and is sent only commands signed for it. Its plan is written when the desktop shell's turn comes, with #589 as its source.

## Rules

- No name, phone, message text or key in any type's `Debug` or error text.
- A type that carries personal data says so in its doc line, so a client knows what it may log.
- Provider traits (SMS, payment, AI, messenger) stay in the kernel in this plan. Moving them is decision C5.
- Both deploy targets. No network at build time beyond the usual registry.

## Not here

- The desktop app, the Android app and the MCP adapter themselves: each gets its own plan and reads this crate.
- A Rust HTTP client. The crate builds and reads messages; sending them is the caller's.
- Any change to what an answer contains.

## Decisions for the founder

The first option of each row is the default this plan is written for.

| # | Question | Options | Default |
|---|---|---|---|
| C1 | The crate's licence | **(a)** Apache-2.0, as `fleet-proto` and as the README promises for the plugin API, so a private app may link it. (b) AGPL-3.0, like the kernel | (a) |
| C2 | Where it lives | **(a)** in this repository, as `crates/contract`; apps in their own repositories depend on it by tag. (b) its own repository from the start | (a) |
| C3 | How other languages get the types | **(a)** generated from the crate's JSON Schemas, the generated file committed and checked. (b) written by hand, with the match test only | (a) |
| C4 | `fleet-proto` | **(a)** stays as it is until a second device uses the "Running" group. (b) folded into the contract in stage 1 | (a) |
| C5 | Provider traits | **(a)** stay in the kernel for now; revisited with #611. (b) move to the contract in stage 3, so a provider crate no longer builds the kernel | (a) |
| C6 | Order against the envelope | **(a)** stage 1 and 2 now, beside the envelope's spine; stage 4 after it. (b) wait for the spine first | (a) |
