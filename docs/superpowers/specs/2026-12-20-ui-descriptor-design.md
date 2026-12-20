# One descriptor for the UI catalog

**Date:** 2026-12-20 · **Status:** draft, for the founder's review (issue #618; the independent assessment is #619) · **Builds on:** FD-27 (`2026-12-08-ui-catalog-design.md`), the block contract (`crates/core/src/site/blocks.rs`), `2026-12-17-module-sections-design.md`.
**Changes no code.** Each step below is its own PR.

## 1. Intent

FD-27 says every visible thing has one description, and the editor panel, the agent's operations, the gallery and the tests are generated from it. That holds inside each half of the system. It does not hold across them: the same idea is written in two formats, and a screen still wires its own data. This document names the one format both halves use, so that a person, the agent, a module and a pack all compose from the same list.

## 2. Today (measured on `dev`, 2026-12-20)

| Part | Where | Description format |
|---|---|---|
| Public blocks | `crates/core/src/site/blocks.rs` | `BlockDef`: JSON Schema props, variants, hint, group, fixture; `describe()` returns JSON |
| Dashboard entries | `web/dashboard/src/lib/components/**/*.catalog.ts` | `CatalogEntry` (TypeScript): props as prose, variants, tokens, data and operation contract, fixtures |
| Forms | `web/dashboard/src/lib/SchemaForm.svelte` | JSON Schema plus `x-` keywords, served by Rust |

**The `x-` vocabulary already exists.** It was never written down in one place. Counts of each quoted keyword in `crates/`, `packs/` and `web/dashboard/src` (schemas and their tests together), so read them as relative weight, not as exact field counts:

| Keyword | Uses | On | Meaning |
|---|---|---|---|
| `x-label` | 416 | field | Persian label |
| `x-widget` | 174 | field | which form widget |
| `x-hint` | 107 | field | one line under the field |
| `x-order` | 68 | object | visible fields, in order |
| `x-labels` | 48 | field | Persian label per `enum` value |
| `x-ref` | 33 | field | id of a row of another entity |
| `x-hidden` | 31 | field | saved, never shown |
| `x-icon`, `x-description`, `x-section` | 30, 30, 25 | entity | menu icon, one line, menu section |
| `x-menu`, `x-menu-order`, `x-menu-advanced` | 4, 9, 7 | entity | menu placement |
| `x-show-when` | 8 | field | shown while other fields hold given values |
| `x-blocks`, `x-block-groups` | 4, 2 | field | the block catalogue for a page editor |
| `x-timezone` | 3 | field | site timezone, added by the server |

So the descriptor is not a new format. It is this vocabulary, completed and enforced.

## 3. Gaps

1. Dashboard entries describe props as prose (`type: 'string'`), so nothing can be generated from them except the gallery text.
2. The data contract (`shape`, `fields`, `source`) is prose too; a screen binds data by hand.
3. Rust has no list of dashboard entries, so the agent cannot be told which pattern fits which entity.
4. A keyword can be misspelt in a schema and nothing fails.

## 4. Approaches

| | How | Trade-off |
|---|---|---|
| A | Keep two formats, add a test that compares them | Cheapest; the two still drift in meaning, and nothing new is generated |
| **B (recommended)** | JSON Schema plus the `x-` vocabulary is the one format. Rust owns the vocabulary (one file listing each keyword, where it may appear and its value type) and checks every schema it serves at boot. Dashboard entries gain a `schema` field in the same format beside their prose | One new Rust file outside the kernel line budget if it lives in `server`; dashboard entries are migrated one at a time |
| C | Rust owns every description and generates the TypeScript | Strongest guarantee; a dashboard-only component then needs a Rust change, which slows the kit and pushes UI detail into Rust |

## 5. Design (B)

**5.1 The vocabulary file.** One table in Rust: keyword, target (field, object, entity, block), value type, one line of meaning. A boot check walks every schema the server serves and stops the boot on a keyword that is not in the table or has the wrong value type. The same table is exported as JSON for the dashboard and the agent.

**5.2 New keywords, added only when a consumer needs them** (KERNEL.md rule of two):

| Keyword | On | Meaning | First consumer |
|---|---|---|---|
| `x-pattern` | entity | the dashboard pattern that shows it (`list-detail`, `report-panel`) | the composed detail screen (issue #618, B5) |
| `x-shape` | data source | `scalar`, `series`, `ranking` or `records` | `ReportPanel`, `StatCard` |
| `x-command` | object | the command a form or action runs, by name | `EntityForm` |
| `x-permission` | field, entity | the permission needed to see or change it; Rust still decides | `DataTable` masking |

None of these is added by this document. Each arrives with its consumer's PR.

**5.3 Dashboard entries.** `CatalogEntry` gains an optional `schema: ObjectSchema` for its props, in the same format as a block's `schema`. The gallery renders a property panel from it with `SchemaForm`, which proves the description is complete. The prose `props` list stays until an entry has a schema, then it is derived.

**5.4 Widgets.** `SchemaForm` picks widgets from a registry (`widgets/registry.ts`, done in the foundation PR). A module or pack registers a widget by name; the vocabulary table lists the built-in names so a schema naming an unknown widget fails the boot check instead of silently becoming a text field.

**5.5 Composition.** A dashboard screen composed from data uses the same document shape as a public page: an ordered list of `{type, variant, props}` where `type` is a catalog id. No nesting until a second consumer needs it. The Studio timeline (a later section of the Studio spec) reuses this shape and adds time.

## 6. Order of work

1. Foundation PR: catalog entries for the kit's atoms, a test that keeps the kit and the catalog in step, and the widget registry (no behaviour change). Six kit components wait for the fixture format to hold an open overlay or a store: dialog, sheet, tooltip, toaster, language switch, page header.
2. The vocabulary table and boot check in `server`, with today's keywords only.
3. `schema` on three dashboard entries (`stat-card`, `button`, `entity-form`) and the generated property panel in the gallery.
4. `x-pattern` with the composed entity detail screen.

## 7. Kernel impact

Steps 1 to 3 do not touch `crates/core`. Step 4 adds one keyword to entity schemas, which modules emit; if a core entity needs it, that is one line each and needs the `core-change` label.

## 8. Not decided here

Whether Rust should generate the TypeScript types for the vocabulary (approach C in part); whether packs may declare dashboard compositions; motion keywords (issue #618, C6).

## 9. Consequences if wrong

The vocabulary check is strict, so a schema that passes today with a misspelt keyword would stop the boot after step 2. Mitigation: the first release logs instead of stopping, and the test suite runs the strict mode. Reversal: the table and check are additive; removing them changes no stored data.
