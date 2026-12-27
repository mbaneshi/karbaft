# Data of the Repository Steward

Not code and never merged. The register of assignments and the handoff are issue #1393
(«Repository Steward: register and handoff»); the role is `docs/operations/REPOSITORY_STEWARD_MANDATE.md`.

| File | What |
|---|---|
| `prs.tsv` | every open pull request at the baseline: group, label given, head commit, evidence |
| `issues.tsv` | every open issue at the baseline, with the labels it had **before** the steward changed any |
| `issues-reviewed.tsv` | written by the issue batch: one line per issue read |
| `closing-list.md` | **2026-12-27:** what the steward proposes to close, one list, with evidence |
| `prs-decisions.tsv` | every open pull request with one decision: merge, take over, park, close, founder |
| `issues-all.tsv` | all 496 open issues: kind, state, the issue it belongs to, order of work. Replaces `issues-reviewed.tsv` for reading |
| `branches.tsv` | all 586 branches: which hold nothing that is not in `dev`, which hold something of their own |
| `cell-choice.md` | the three Cell documents on one page, with a recommendation |
| `document-contradictions.md` | what was corrected and what only the founder settles |
| `country-research.tsv` | the 197 country issues |

Baseline: 2026-12-26 22:20 UTC, `dev` at `fab0ce819`. Open: 121 pull requests, 511 issues. No pull request had a label before.

Method for pull requests: `git merge-base --is-ancestor`, `git merge-tree` (does merging change anything; does it conflict),
`git cherry`, and a count of added lines that are nowhere in `dev`. Ancestry is proof. A line count is only a hint.

**How a branch was judged (2026-12-27):** its head is in `dev`; or `git cherry` finds no patch left; or merging it changes nothing; or its pull
request was merged as one commit at exactly this head. The last is GitHub's record, not git ancestry. Nothing is deleted. A closed or open pull request may stand on a branch of the first kind, so look at `NOW.md` ("Keep the branches") first.
**Order in `issues-all.tsv`** is the steward's proposal under FD-65, not a decision; the supervisor assigns.
