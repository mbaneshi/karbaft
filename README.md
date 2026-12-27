# Data of the Repository Steward

Not code and never merged. The register of assignments and the handoff are issue #1393
(«Repository Steward: register and handoff»); the role is `docs/operations/REPOSITORY_STEWARD_MANDATE.md`.

| File | What |
|---|---|
| `prs.tsv` | every open pull request at the baseline: group, label given, head commit, evidence |
| `issues.tsv` | every open issue at the baseline, with the labels it had **before** the steward changed any |
| `issues-reviewed.tsv` | written by the issue batch: one line per issue read |
| `closed-items.tsv` | **what each closed item means:** status, what is left, home |
| `closing-list.md` | the proposal of 2026-12-27 and its outcome |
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

## A closed item is not a finished item

Each item closed on 2026-12-27 from the closing list has one label and a last comment with the same status:

| Label | Meaning |
|---|---|
| `closed: completed` | what was asked is in `dev` or in the decisions file. Says nothing about release or use |
| `closed: consolidated` | the requirement goes on in the issue or pull request that the comment names |
| `closed: deferred` | not built and not dropped; reopen when it is wanted |
| `closed: rejected` | decided against, or its reason is gone |

The 57 items the steward closed before that list (41 pull requests, 16 issues) got the same labels and comments on 2026-12-28 (Tehran); what was left over of eight of them is kept in #297 #610 #670 #803 #834. Items closed by others have no such label. Never read "closed" alone as built, dropped or unnecessary.
