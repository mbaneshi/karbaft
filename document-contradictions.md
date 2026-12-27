# Documents that contradict each other

Checked 2026-12-27 against `FOUNDER_DECISIONS.md` (FD-64 to FD-69 as written in #1391) and `dev` `fab0ce819`.

**Corrected, no decision needed**

| Where | It said | The decisions or the code say | Corrected in |
|---|---|---|---|
| index pages of architecture, specs, roadmap | order of work is FD-42 and FD-43 | FD-65 | #1396 |
| `.claude/CLAUDE.md` | the same | FD-65 | #1390 |
| envelope plan, phase 1 | the owner approves in Bale | FD-32, FD-56 (3): only in the dashboard | #1396 |
| `docs/guides/contract.md` | points at a design not in `dev` | the text is in #815 | #1396 |
| `countries/README.md`, line 3 | the same | the text is in #1380 | not yet: a file outside `docs/` starts every code check, so it should ride with a code change |
| four plans | decision records under old numbers | 0043, 0045, 0047; none for the envelope | #1396 |
| 14 specs, 11 record rows, baseline, kernel ledger | "not built" for built work | the code | #1395 |

**The founder's to settle**

| # | Question | What the decisions file supports |
|---|---|---|
| 1 | Three Cell documents | silent; see `cell-choice.md` |
| 2 | `VISION.md` describes a system for Iran | FD-52 and FD-57: global-first; FD-52 says it amends `VISION.md`, the text was never changed |
| 3 | "Open source" while the repository is private | FD-56 (6): such a claim must match the licence of each part |
| 4 | The SDK should be Apache-2.0 but sits inside the AGPL kernel (#615) | FD-56 (6) and ADR 0013: Apache-2.0 for the SDK |
| 5 | About 15 kernel parts have one user; the rule says two (#601) | the rule stands; FD-57 judges size case by case. Session 3 is on `KERNEL.md` |
| 6 | Records 0049, 0051, 0834 say "proposed", their code is in `dev` | silent |
| 7 | The foreign channels design says its change to ADR 0029 is accepted, and also that it is still to be accepted | silent |
| 8 | FD-49 and FD-51 are quoted but have no row; FD-61 and FD-62 wait in #851 | FD-52 itself mentions the first two as missing |

2 to 8 can wait. Only 1 and 4 get more expensive as more is built.
