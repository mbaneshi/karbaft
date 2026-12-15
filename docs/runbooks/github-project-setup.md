# GitHub project setup: the steps a script cannot do

Design: [`2026-12-15-project-management-design.md`](../superpowers/specs/2026-12-15-project-management-design.md). Project: <https://github.com/users/mbaneshi/projects/25>.

Order: (1) run `scripts/gh-project-setup` (dry run first, then `--apply`); (2) do this page; (3) the agent triages the open issues into the board.

## 1. In the project (Settings and views)

**Add the Iteration field:** Project → ⋯ → Settings → New field → *Iteration*, 1 week, starting on Monday.

**Built-in workflows** (Project → ⋯ → Workflows), switch on:
- *Item closed* → Status = **Merged**
- *Pull request merged* → Status = **Merged**
- *Item reopened* → Status = **In progress**
- *Auto-add to project* (repo `mbaneshi/karbaft`, filter `is:issue,pr is:open`) → Status = **Inbox**. Free plan allows 1 auto-add workflow, Pro 5.
- *Auto-archive* (filter `status:Live updated:<@today-14d`)

**Import what exists:** Add item → *Import from query* → `repo:mbaneshi/karbaft is:open` (issues and PRs).

**Views** (+ New view). Filters use the project filter syntax.

| View | Layout | Filter | Group / sort |
|---|---|---|---|
| Waiting on founder | Table | `gate:founder-go,founder-review -status:Live,Merged` | sort Priority |
| This week | Board | `iteration:@current` | columns: Status |
| Now | Table | `horizon:Now -status:Live,Merged,Parked` | group Lane; show at most 3 "In progress" |
| Roadmap | Roadmap | `-status:Live,Parked` | group Lane; dates: Iteration or Target date |
| Next and Later | Board | `horizon:Next,Later` | columns: Horizon |
| Triage inbox | Table | `status:Inbox` or `no:lane` | sort Created |
| Parked and why | Table | `status:Parked` | group Gate |
| Security and P0 | Table | `label:security` or `priority:P0` | sort Updated |
| Release | Table | `milestone:v0.19.0` | group Status |
| Ready for an agent | Table | `status:Ready gate:none` | sort Priority |

Turn on **Hierarchy** in the table views (View menu): epics → features → tasks through sub-issues.

**Charts:** Insights → New chart → *Current iteration burn-up*, and *Items by Status*, by Lane. (Historical charts may need a paid plan for organisations; check.)

**Save it as a template:** Project → ⋯ → *Make a copy* → *Mark as template*, so the setup is reusable for other ventures.

## 2. In account settings

- **Settings → Planning → Issue types:** keep Bug / Feature / Task. Try adding *Epic*, *Research*, *Decision* (limit 25).
- **Settings → Planning → Issue fields:** if the page exists, tell the agent: Priority, Effort and the date fields can then replace the project fields of the same name.

## 3. In the repo (Settings)

- **Code security:** turn on *CodeQL default setup* (Rust and JavaScript/TypeScript), and *Dependency graph*. (`scripts/gh-project-setup security` already sets secret scanning, push protection, Dependabot updates, private vulnerability reporting, auto-merge, and delete-branch-on-merge.)
- **Discussions:** keep *Ideas* for the parking lot; pin one Discussion: "How we work" linking the project and this runbook.
- Do **not** convert branch protection to a ruleset yet; do it as its own change, with the same four required checks (`check`, `dashboard-e2e`, `site-e2e`, `label`).

## 4. Check

- `gh project field-list 25 --owner mbaneshi` shows Horizon, Lane, Box, Priority, Size, Gate, Spec and Iteration.
- A test issue opened with the *Feature* form lands in the project as **Inbox**.
- Closing that issue moves it to **Merged**.
