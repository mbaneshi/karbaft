# `data/business/pricing/`

Pricing standard: `docs/business/2026-12-18-pricing-standard.md`. Ontology and the seven books: `docs/business/2026-12-18-commercial-ontology.md` §4. Decisions: `docs/business/2026-12-18-pricing-decisions.md`.
Principles approved in **FD-53**. **No monetary price in this folder is approved.** FD-47 stands.

| File | Holds | Status |
|---|---|---|
| `units.csv` | pricing units per product category | v0 |
| `price-book-reference.csv` | the founder addendum's EUR ladder and add-on ranges | every row `hypothesis`, `publication_allowed=false` |
| `book-1-platform.csv` … `book-7-markets.csv` | the seven price books | not created until the first price is researched (#525–#531) |
| `assumptions.csv` | every assumed input (cost, hours, volume) with its source and owner | header only |
| `approvals.csv` | the commercial approval register: price id, version, effective date, approver, grandfathering | header only; filled only by founder approval |

A price row always carries `market`, `currency`, `book`, `effective_from`, `status` (the lifecycle in the standard, §13) and `approved_by`.
