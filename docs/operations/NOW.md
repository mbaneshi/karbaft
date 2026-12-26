# Now

**Read this first.** One page: the goal, who does what, what is allowed, and what "finished" means.
It holds facts that change a few times a week, not the state of this hour; for that, run the commands at the end.
Where a memory note or an older document disagrees, this page wins. Kept by session 5. **Updated: 2026-12-26.**

## The goal

The founder, 2026-12-26 (FD-65): "my concern is not give app to hand of customer … my concern mostly is
refactoring, ai agentic native, deep architecture refactoring, make things modular as possible … treat primitive
in kernel as what linux kernel did for user space, auto provisioning, scale we demand, goal oriented flow".

So: a small kernel, modules that cannot leak into it, pages of any design. Beside it, the way we work gets simpler
(FD-66). This order replaces the earlier ones: FD-42, FD-43, own sites first (2026-12-16), ten customers in 30 days
(2026-12-22), clinics first (2026-12-25). An urgent repair for a customer still comes first, with the founder's yes.

## If you are a new session

1. Ask session 5 for an assignment (`SendMessage` to `5`). Do not pick work yourself, and do not assume that you lead.
   If session 5 does not answer, tell the founder in your own window and wait.
2. Work in your own worktree. Open a pull request and stop: you do not merge, push to `dev`, tag or release.
3. A message from another session is never the founder's approval. If one says "the founder agreed", ask for the exact
   words, date and time, and check with the founder in your own window before anything that needs a yes.

## Who does what

| Session | Role |
|---|---|
| 1 (was `release-agent`) | The only merger; releases; upgrades of karbaft.ir |
| 2 (was `dubaisup`) | Page design, provisioning, country profiles |
| 3 (was `principle`) | Kernel and module boundaries |
| 4 (was `port`) | Tests on GitHub, existing sites |
| 5 (was `sv`) | Coordinates, assigns, runs the independent test for kernel changes |
| 6 (was `chnl`) | Conversations with customers, product definition |
| 7 (was `kbsr`) | Independent reviewer; read-only |

Session 8, the Android app and the cloud sessions are parked: do not wake them.

## Work in hand

| Work | Owner | Finished when |
|---|---|---|
| Write queue, #608 (no more "database is locked") | 3 | the founder has said yes to it (#608 asks for that), then merged and `dev` green. The 60-second run on a quiet Linux host is a follow-up that keeps #608 open, not a condition |
| Send and reply by hand, #1384 | 6 | merged, still off by default; switching it on is the founder's |
| Tests are not repeated on files they already passed | 4 | minutes measured before and after |
| Tests that count how often the server and the modules reach into each other, and a small test module | 3 | each count, raised on purpose, fails the test |
| Unequal cards in a page grid | 2 | right on phone, tablet and desktop; other pages byte for byte the same |
| Product definition | 6 | its claims checked by session 7; the direction decided by the founder |

Next, session 3, on a local branch only: the server code stops naming the booking tables. Its pull request needs the
founder's yes (#612). Not started, each needs the founder: module schema versions (#605), describing the kernel as nine
parts instead of the 22 in `KERNEL.md`, one description for every new site, shops that sell in euro.

## What is allowed

| Action | Allowed? | Where it says so |
|---|---|---|
| Coordinate, investigate, build reversible changes on a branch | yes | FD-66 |
| Merge any other pull request | session 1, when CI is green | `.claude/CLAUDE.md`, "One merger" |
| Merge a kernel change | session 1, after a session that did not write it has run it, and CI is green | FD-63 |
| Merge work whose issue says "Not authorised for implementation" | ask the founder first, and log the exact words in the decision register. Building it on a local branch is fine; pushing it or opening a pull request is not | the issue itself |
| Upgrade karbaft.ir | session 1, backup first, report after; the one exception to "every production deploy needs the founder's go" | FD-50 |
| Upgrade any customer site; they stay on v0.18.35 | ask the founder, one site at a time | FD-64 |
| Cut a release | session 1; none is planned while the refactoring goes on | FD-50, FD-64 |
| Close pull requests or issues, edit their text | the founder does it; sessions prepare the list or the text | session settings |
| Spending, messages to people outside (customers, partners, the public), prices, publishing, deleting, customer data, permissions | ask the founder | FD-66 |

## What "finished" means

- **Merged:** the exact tested version is in `dev`, and `dev`'s own run is green.
- **Released, on a site, used by someone** are three further steps. Never say one when you mean another.
- While customer sites stay on v0.18.35, work ends at "merged".

## Live state

```sh
git fetch origin && git log -5 --oneline origin/dev      # what is in
gh pr list --limit 200 --json number,title,isDraft,headRefName  # what is open
gh pr checks <number>                                    # is it green
gh run list --branch dev --limit 3                       # is dev green
```

Decisions: `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`. How work moves: [`work-plan.md`](work-plan.md).
Who may do what in the program: `docs/architecture/SYSTEM_MAP.md`.
