# 0030 — Journeys: a staged roadmap from catalogue items, nothing dropped · two-way

**Status.** Accepted 2026-12-18 (design `docs/superpowers/specs/2026-12-17-journeys-design.md` and plan `docs/superpowers/plans/2026-12-18-journeys-implementation.md`, both approved by the founder). Built: the pure builder, the licences source and the two public pages. In dev default features only; not in production builds or the ship script until the founder says so. The number is provisional: the next free one at the time of the PR.

> **Changed since (2026-12-27):** FD-60 (2026-12-22) puts `journeys` in the production build of karbaft.ir, with the other default features.

**Context.** Sample customer 7 turns a licence's catalogue items into a staged roadmap (checks, documents, conditions, costs) for one kind of applicant. KarBaft needs the same path on its own site (issue #453: a general journeys capability, sample customer 7 first), without copying sample customer 7's code and without a second catalogue.

**Decision.**

1. **One module, `journeys`, with a pure builder.** `build(definition, items, facts) -> Roadmap` takes plain structs and returns plain structs: no database, no clock, no `core::sdk`. A journey is data (`Definition`: stage order, which item kinds each stage holds, audience words). Every item lands once, in the first stage that holds its kind; an unknown kind goes to a trailing "other" stage.
2. **Nothing is dropped, reworded or hidden.** An item whose words name another applicant (foreign, company, person) is only *marked* `for_applicant = false`. An absent or unknown applicant marks nothing. Text is carried byte for byte (Persian digits, half-spaces, Arabic variants).
3. **Sources are adapters.** The licences adapter reads a licence's items through one new public read function in the `licenses` crate (`items`). A second catalogue is a new adapter, not a change to the builder.
4. **One recorded module edge, `journeys` to `licenses`** (`ALLOWED_MODULE_EDGES`, F22). A public-page loader receives only a read-only snapshot and cannot run another module's command, so there is no kernel route to a licence's items; reading `licenses` tables directly would be hidden coupling. Reversal: when a kernel route exists, drop the edge and the adapter reads through it.
5. **Two public pages, ADR 0026.** `/assessment?l=<licence>` asks which kind of applicant; `/roadmap?l=<licence>&who=<applicant>` shows the roadmap. The answers live in the address, so the address is the save: no script, no cookie, no account. The roadmap page is `noindex` (its address holds a visitor's answer). An unknown licence, a missing or over-long `l`, or markup in the query is not found or the default view, never an error. Both pages are pinned in `REVIEWED_PUBLIC_PAGES` (`h0_safety`).
6. **Not built yet:** the base-kit stage, by-authority checks and "licences with the same requirements" (they need the licences import v2), the `requires` and `applies_if` rule edges and the sitemap entry for `/assessment` (it would add one address per licence, 4,902; to be decided with the founder).

**The start of the flow (2026-12-22, built).** Without a licence in the address, `/assessment` is where the visitor finds one: a search box and the sectors, answered by the licences module's own finder (`list_page`, through the existing module edge), with every result leading to the choice of applicant. `/roadmap` without a licence points there. Both stay script-free; a site with no catalogue has neither page. The licences crate gained one more plain read function for this, `has_licences`.

**Consequences.**
- No kernel change: no file under `crates/core/src` changes; the only core file touched is the allow-list line in `crates/core/tests/architecture.rs`.
- A new journey (a permit, a course, onboarding) is a definition plus a source adapter.
- The first consumer is licences; a second consumer (export/import) is what would justify moving anything into the kernel (KERNEL.md, two consumers to enter, three to freeze).
- Reversal: the module is additive. Removing it drops one crate, one allow-list line and two reviewed-page entries.
