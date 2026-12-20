# 0032 — Definition: one checked `x-` vocabulary, one description for blocks and records · two-way

**Status.** Accepted 2026-12-20 with the UI primitives program (#670; map `docs/superpowers/plans/2026-12-20-ui-primitives.md`, primitive 1; plan `docs/superpowers/plans/2026-12-20-ui-primitives-stage1-definition.md`), built in stage 1. A kernel change: it needs the founder's `core-change` label. The number is provisional: the next free one at the time of the PR (0031 is held by the AI program's jobs stage).

**Context.** A page block and a record type were each described by a JSON Schema with `x-` annotations for the dashboard and the agent, but nothing checked the annotations: a misspelt keyword (`x-lable`) or an unknown widget silently became a plain text field. The keywords were listed only in a doc comment in `sdk.rs` and in the dashboard's `types.ts`, and the two lists could drift. Which block text a translation may replace lived in a side table (`SPECS` in `site/translatable.rs`), apart from the schema it described. Blocks and records were served in two different shapes, neither with a version.

**Decision.**

1. **One closed table of `x-` keywords lives in the kernel** (`VOCABULARY` in `crates/core/src/definition.rs`), beside the schemas it checks: each keyword's name, where it may appear, the type of its value and one plain line on its meaning. The values `x-widget` may name (`WIDGETS`, the dashboard's list in the same order) and the values `x-type` may name (`TYPES`) are tables too.
2. **A module whose block or record schema breaks the table does not boot.** An unknown keyword, a value of the wrong type, an unknown widget or an unknown semantic type stops `ModuleRegistry::build` with the module, the type and the JSON pointer named. The walk reads schemas, not data: it never descends into a keyword's value and treats the keys under `properties` and `$defs` as names. Every schema is compiled into the binary, so a bad keyword fails CI before a binary exists.
3. **A keyword enters the table only with its consumer.** This stage adds one, `x-translatable`. The dashboard may name no keyword the kernel does not know, and its widget list must equal `WIDGETS` (tests in `crates/core/tests/definition.rs`).
4. **Which text is translatable is a keyword, not a table.** A block field marked `x-translatable: true` is text an owner wrote that a translation may replace; `SPECS` is gone and the translation layer reads the block's schema (`block_translatable`). The marks equal the old table field for field and in order.
5. **Blocks and records are described by one `Definition` record with a version**: kind (`block` or `record`), type, version, label, hint, description, icon, group, region (where a block may go), schema, variants, slots (empty until composition, map stage 5) and fixtures. `BlockDef` and `EntityDef` each produce one. The served block entry's `fixture` became the list `fixtures`; every reader moved in the same pull request. A record's `/v1/modules` entry keeps all its keys and gains the others.

**Consequences.**
- A misspelt keyword is a CI failure, not a silent text field.
- Nothing stored changes and no page renders differently: the golden files and translation output are unchanged.
- The agent-readable field list of the AI program becomes a keyword when that stage comes (map decision U14, `x-agent`); `x-permission`, `x-pattern`, `x-shape` and `x-command` wait for their stages.
- Merging the block catalogue and the module registry into one registry of Definitions is not done here; nor are Definitions for settings groups, module public pages or the dashboard's catalogue entries.
- The migration hook for a Definition arrives with the first version 2; until then every version is 1.
- Where a keyword may appear (`On`) is documented, not checked, in this stage.
- Reversal: the table and the boot check are additive; removing them puts back a doc comment and the `SPECS` table, and a served block entry's `fixtures` back to `fixture`.
