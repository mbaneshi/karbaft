# Data of the Repository Steward

Not code and never merged. The register of assignments and the handoff are the pinned issue named
«Repository Steward: register and handoff»; the role is `docs/operations/REPOSITORY_STEWARD_MANDATE.md`.

| File | What |
|---|---|
| `prs.tsv` | every open pull request at the baseline: group, label given, head commit, evidence |
| `issues.tsv` | every open issue at the baseline, with the labels it had **before** the steward changed any |
| `issues-reviewed.tsv` | written by the issue batch: one line per issue read |

Baseline: 2026-12-26 22:20 UTC, `dev` at `fab0ce819`. Open: 121 pull requests, 511 issues. No pull request had a label before.

Method for pull requests: `git merge-base --is-ancestor`, `git merge-tree` (does merging change anything; does it conflict),
`git cherry`, and a count of added lines that are nowhere in `dev`. Ancestry is proof. A line count is only a hint.
