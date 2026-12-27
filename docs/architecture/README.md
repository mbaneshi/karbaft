# Architecture documents: which one to read

**Current:** [`ARCHITECTURE_BASELINE.md`](ARCHITECTURE_BASELINE.md) (v1.0, approved FD-1), together with the ADRs in [`../adr/`](../adr/README.md), the kernel ledger [`../../KERNEL.md`](../../KERNEL.md), the founder decisions in [`reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`](reviews/2026-12-07-fable/FOUNDER_DECISIONS.md), and the generated [`SYSTEM_MAP.md`](SYSTEM_MAP.md) (checked by a test). Where these disagree with anything below, they win; where they disagree with the code, the code is the fact and the document needs fixing.

**Work that is easy to miss** (other branches, closed or waiting pull requests, things in `dev` that are switched off): [`../KNOWLEDGE_MAP.md`](../KNOWLEDGE_MAP.md). Who keeps the repository in order, and how a new session takes that over: [`../operations/REPOSITORY_STEWARD_MANDATE.md`](../operations/REPOSITORY_STEWARD_MANDATE.md).

**Order of work:** FD-65 (2026-12-26): deep refactoring comes before handing the app to customers. It replaces the FD-42 order and the FD-43 lanes. What is being worked on now: `NOW.md` on the branch `supervisor`. The phases E/S/W, horizons H0–H4, waves and primitive rows in older documents are history.

**Historical (research records, kept as written; names from before FD-33 say `ground`):**

| File | What it was |
|---|---|
| `AUDIT.md` | 2026-12-07 audit at `98834a9` |
| `REVIEW_ROUND_2.md` | reply to the external reviewer, same day |
| `ARCHITECTURE_BLUEPRINT.md` | consolidation before the baseline |
| `COMPOSITION.md` | component model research |
| `SYSTEM_ARCHITECTURE.md` | system description at the same snapshot |
| `FINAL_REVIEW.md` | final review before the baseline |
| `AUDIT_DELTA_2026-12-13.md` | what had changed since the audit, 2026-12-13 |
| `reviews/` | dated review rounds and the 2026-12-10 engineering handover |
