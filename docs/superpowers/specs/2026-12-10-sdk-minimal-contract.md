# SDK minimal contract (Wave 1, lane A1). Short spec

**Status:** built in #159 and #165 (#165 also built the module `Tx`, hooks and setup listed under "Not now" below). **Box:** 1 (engine). **Drives:** FD-37 P0.1; SDK assessment (2026-12-10) rows 3–6, plus `x-ref`. **Owner:** contract owner (sole editor of core/sdk and shared dashboard components during Wave 1).

## Business objective
New Karbs (first: `crm`) are built against one stable surface, and fast: scaffold, write entities, test with a testkit. They touch as little outside their folder as possible.

## Scope (NOW)
1. `karb_core::sdk`: re-exports what a module may use: `Module`, `ModuleBuilder`, `Entity`, `Command`/`Ctx`/`Autonomy`, the schema extension helpers, the error type. A CI test fails if `crates/modules/*` imports `karb_core::` outside `sdk`. `faq` and `leads` are moved onto it.
2. **References between entities (`x-ref`)**, needed by CRM: a field declared as a reference to another entity type (stored as its id). The server validates that the target exists; the dashboard renders a searchable picker and shows the target's title in lists. Minimal: single reference, no cascades. Deleting a referenced row is refused with a clear error.
3. **testkit** (feature `testkit`): one call builds a temp site with the given modules and an owner user, and returns a client for commands and queries. The leads tests are rewritten on it; time before and after is recorded.
4. **Module names out of the core:** reserved prefixes come from the registry, menu icon and label come from the entity schema (`x-icon`), not `reserved.rs`/`menu.ts`. The phase-E exit test goes green again.
5. **Scaffold** `just new-karb <name>` (or `scripts/new-karb`) plus a one-page guide `docs/guides/new-karb.md`.
6. Fix the doc drift the assessment found (KERNEL.md sweep, PRIMITIVES.md storage/payment/backup, the command.rs comment).

## Not now (NEXT, driven by consumers)
`Tx` handle for custom commands and hooks, domain error codes, command output schema, agent tools for module commands, jobs, SMS via outbox with wallet metering, K14 prefixes.

## Acceptance
- The boundary test is green; `faq`/`leads` import only `sdk`.
- `x-ref` works end to end (server validation, picker, title in lists) with tests.
- testkit cuts the leads test setup; the numbers are recorded in the PR.
- A scaffolded empty Karb compiles, appears in the dashboard, and passes its generated test.
- All gates green.
