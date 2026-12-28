# Journeys: data-driven guided paths from A to B

**Date:** 2026-12-17 · **Status:** APPROVED by the founder on 2026-12-17 (all four open points accepted as recommended). Landed in `docs/superpowers/specs/` by a docs-only PR. The implementation plan is `docs/superpowers/plans/2026-12-18-journeys-implementation.md` (approved 2026-12-18); no code until a worker starts Task 0 and the founder names the worker session.
**Issue:** #453 (decision note of 2026-12-17 is the input) · **Author:** lead session (report and design role)

## 1. Intent
KarBaft already has one guided path: sample customer 7 takes a person from "I want to open a business" to "I hold every permit". The same shape recurs wherever someone goes from A to B in steps: export and import, learning a skill, running a business, supply chains, lead gathering. This spec defines one general capability, called **journeys**, so each of those is content on top of it, not a new application.

## 2. Decisions already made (founder, 2026-12-17)
| Question | Decision |
|---|---|
| Who runs a journey | The visitor. The owner may watch progress. Staff-run later. |
| Second consumer | Export / import |
| One module or several | One module, `journeys`. Industry content lives in packs. |
| AI or curated | Curated first. AI may draft steps; a person approves. |

## 3. Goals, non-goals, anti-goals
- **Goals:** one engine for many journeys; a journey is data, not code; the same journey renders as list, checklist and roadmap; shareable by link; Persian-first.
- **Non-goals (now):** staff-run or team journeys; payments inside a journey; live integrations with government portals; AI composing journeys alone.
- **Anti-goals:** a generic workflow builder nobody can explain; a kernel change before two real consumers; sample customer 7 bent out of shape to fit the model.

## 4. The model: four layers
| Layer | Meaning | In sample customer 7 today (for grounding) |
|---|---|---|
| **Things** | Typed records with facts. They exist without any journey. | 4,902 licences; their items (documents, conditions, costs, checks); authorities; sectors |
| **Journey** | A named path: ordered **steps**, each with what it needs and what it produces. | The roadmap stages: base checks, licence-specific checks, documents, conditions, costs, issuance |
| **Rules** | Small declarative conditions over **facts about the person**. | Dependency edges (`required`, `conditionally_required`); "for another applicant" marking; online add-on only when selling online |
| **Views and actors** | Ways to look at a journey, and who acts. | Finder, compare, assessment wizard, shareable roadmap with ticks. Actors: visitor, owner, the assistant |

**Key separation:** a journey **definition** (data, shared, versioned) is never mixed with a journey **run** (one person's answers and ticks). A public run needs no account: its answers live in the address, as sample customer 7 does today (`/roadmap?l=…&who=…`). A private run (a business's export in progress) is stored on the site and falls under the personal-data rules (retention, audit on export, redaction before any AI call).

**Pure core:** building a roadmap from a definition plus answers is a pure function (no I/O, no AI). This is how sample customer 7 already works (`buildCatalogRoadmap`), and it is what makes it testable and shareable.

## 5. The two consumers
1. **Licences (visitor).** Things: licences and items. Journey: assessment to roadmap. Facts: applicant type, province, selling online. Public, stateless. Already designed in `2026-12-17-rah-andaz-on-karbaft-design.md`.
2. **Export / import (visitor first).** Things: products, destinations, required registrations and documents. Journey: "I want to export X to Y" to a checklist of registrations, documents, costs and timing. Facts: product kind, destination, company or individual. *Illustrative: the real content must come from the founder and must be verified; this spec does not claim trade-law facts.*

Both must run on the same engine without special cases. If one needs a special case, we stop and revisit the model before building.

**Later consumers (checked for fit, not built):** learning paths (prerequisite graph; the same step and rule shape with "time" and "resource" as step fields) and lead-to-close (private runs).

## 6. Architecture (proposal)
- **One module `journeys`.** It owns definitions, rules, the pure roadmap builder, the run storage for private journeys, and the public pages (ADR 0026).
- **Things stay in their own modules.** `licenses` remains the licence catalogue. It exposes its items to `journeys` through a small, module-level interface (a "step source"), not the kernel. Export/import data would be a second source.
- **Naming:** `licenses` keeps its name. It is an honest name for a licence catalogue. The earlier idea of renaming it is dropped; the user-facing brand («راه‌اندازی» or similar) belongs to the pack, not to the crate. *This reverses an earlier suggestion; the founder can overrule.*
- **Kernel:** no change. Per KERNEL.md, a capability enters the kernel at its second consumer and is frozen at its third. Journeys starts inside a module. If a second consumer works without changing the interface, we propose it for the kernel then, not before.
- **Packs:** a pack seeds journey definitions and things for an industry (permits, export, learning). Manifests seed; the dashboard owns.
- **Constraints carried over:** no module script on public pages (ADR 0026), so everything is server-rendered with state in the query string; JS budget FD-51 (10/35/100 KB); Persian, RTL, Jalali dates; no foreign runtime dependencies.

## 7. AI
- **Curated first.** Definitions are written and reviewed by people.
- **AI as drafter:** the assistant may propose steps or rules from sources; a person approves through the existing approval flow (engine, ADR 0025). Every AI proposal records who asked, which model and which sources.
- **AI as explainer:** a view actor that explains a step in simple or deep language. It reads the definition and the run; it never edits either without approval.

## 8. Order of work (each stage ends on a preview, checked before the next)
0. **Approve this spec.** Founder decides the open points in section 10.
1. **Licences on the model.** Sample customer 7 stage 1 is merged; stage 2 (search, filters, compare, sectors) continues as a *things* feature, unaffected by this spec.
2. **Journey definition and the pure builder**, proven by rebuilding the sample customer 7 roadmap and passing its ported tests. Check: a sampled set of licences gives the same roadmap as today.
3. **Public pages for journeys** (assessment, roadmap, shareable link).
4. **Second consumer: export/import**, content supplied by the founder. Check: no special case in the engine.
5. **Private runs** for owners, with the personal-data rules.
6. **Learning paths** as a third consumer, which is the moment to propose the kernel promotion.

## 9. Risks and unknowns
- The export/import content is the founder's knowledge; without it the second consumer cannot be proven.
- Browser-saved progress (sample customer 7 uses `localStorage`) needs script. ADR 0026 forbids module script, so options are server-rendered forms, a small approved widget, or an account.
- Whether Persian search needs a full-text index at this size is unverified (also open in the sample customer 7 spec).
- Rule language: start with a tiny fixed set (requires, applies-if) and resist a general expression language.

## 10. Founder decisions on the open points (2026-12-17)
1. **Progress without script: ACCEPTED.** Version 1 saves progress as a shareable link (answers and ticks in the address). Browser-saved progress is out of version 1.
2. **Export/import content: ACCEPTED.** The assistant drafts the first journey from sources; the founder corrects it. Nothing in it is stated as trade-law fact until the founder confirms.
3. **Naming: ACCEPTED.** `licenses` keeps its name; the user-facing brand lives in the pack.
4. **Stop rule: ACCEPTED.** If the second consumer needs a special case in the engine, work pauses and the model is redesigned.

## 11. What this spec does not change
Production builds stay on the `leads` feature; licences is not live until the founder's go; no cut-over of any site is implied.
