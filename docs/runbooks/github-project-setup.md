# GitHub project setup: the steps a script cannot do

Design: [`2026-12-15-project-management-design.md`](../superpowers/specs/2026-12-15-project-management-design.md). Project: <https://github.com/users/mbaneshi/projects/25>.

Order: (1) run `scripts/gh-project-setup` (dry run first, then `--apply`); (2) do this page; (3) run `scripts/gh-project-triage` (dry run first, then `--apply`): it validates the whole mapping first and **keeps values you already set** (`--overwrite` replaces them). Re-running `gh-project-setup statuses` is safe: it does nothing when the options already match, and refuses once the project has items (use the UI, or `--force-statuses`).

## 0. Rules for the board

- **Backlog inclusion does not authorize implementation.** AI, UI and rebranding items sit in the Backlog next to everything else so they are visible and can be evaluated. An item is built only after it is moved to **Ready**, and Ready includes the explicit approvals it needs: the founder's `core-change` label for the kernel (ADR 0024), the founder's go for production steps (FD-50), and the founder's direction for product, AI, UI and brand choices.
- **Gate** records only a real blocker or approval: `founder-go`, `founder-review`, `Enamad-Zibal`, `external`. Genuine technical dependencies are native *blocked by* links between issues.
- Project **#25** is the only KarBaft project.
- After changing either script, run `scripts/test-gh-project` (it uses a fake `gh`, so it never touches GitHub).

## 1. In the project (Settings and views)

**Add the Iteration field:** Project → ⋯ → Settings → New field → *Iteration*, 1 week, starting on Monday.

**Built-in workflows** (Project → ⋯ → Workflows). Start small, no token needed:
- *Pull request merged* → Status = **Merged**. (Not *item closed*: an issue can be rejected, duplicated or superseded without code.)
- *Item reopened* → Status = **In progress**
- *Auto-add to project* (repo `mbaneshi/karbaft`, filter `is:issue,pr is:open`) → Status = **Inbox**. Free plan allows 1 auto-add workflow, Pro 5.
- *Auto-archive*: `status:Live updated:<@today-14d`, and a second one for `status:Done updated:<@today-7d`.

**Released and Live are set by hand** (or by the agent when the founder hands it a go-ahead): Released when `ship-karb` cuts the version, **Live only after the upgrade smoke test passes**. A published release does not prove a successful deployment.

**Import what exists:** Add item → *Import from query* → `repo:mbaneshi/karbaft is:open` (issues and PRs).

**Views** (+ New view). Filters use the project filter syntax.

| View | Layout | Filter | Group / sort |
|---|---|---|---|
| 🎯 Today | Board | `iteration:@current status:"In progress","In review"` | columns: Status. Keep at most 3 in progress |
| 🔴 Waiting on me | Table | `gate:founder-go,founder-review -status:Live,Done` | sort Priority |
| 🤖 Agent work | Table | `who:Claude,Codex -status:Live,Done` | group Who |
| 🔍 Needs review | Table | `is:pr is:open` | sort Updated |
| 🚧 Blocked | Table | `is:blocked` (if the project filter accepts it; otherwise `-gate:none`) | group Gate |
| 🚀 Ready to ship | Table | `status:Merged,Released` | sort Updated |
| 📈 Business outcomes | Table | `-no:outcome` | group Outcome |
| 🅿️ Parking lot | Table | `status:Parked` | group Gate |
| 🗺️ Roadmap | Roadmap | `-status:Live,Done,Parked` | group Lane; dates: Iteration or Target date |
| 📥 Triage inbox | Table | `status:Inbox` or `no:lane` | sort Created |

Turn on **Hierarchy** in the table views (View menu): epics → features → tasks through sub-issues.

**Charts:** Insights → New chart → *Current iteration burn-up*, and *Items by Status*, by Lane. (Historical charts may need a paid plan for organisations; check.)

**Save it as a template:** Project → ⋯ → *Make a copy* → *Mark as template*, so the setup is reusable for other ventures.

## 2. In account settings

- **Settings → Planning → Issue types:** keep Bug / Feature / Task. Try adding *Epic*, *Research*, *Decision* (limit 25).
- **Settings → Planning → Issue fields:** if the page exists, tell the agent: Priority, Effort and the date fields can then replace the project fields of the same name.

## 3. In the repo (Settings)

- **Code security:** turn on *CodeQL default setup* (Rust and JavaScript/TypeScript), and *Dependency graph*. (`scripts/gh-project-setup security` already sets secret scanning, push protection, Dependabot updates, private vulnerability reporting and delete-branch-on-merge. **Auto-merge and delete-branch-on-merge** are a separate step, `scripts/gh-project-setup --apply merge`, to run once CI has proved reliable.)
- **Discussions:** keep *Ideas* for the parking lot; pin one Discussion: "How we work" linking the project and this runbook.
- Do **not** convert branch protection to a ruleset yet; do it as its own change, with the same four required checks (`check`, `dashboard-e2e`, `site-e2e`, `label`).

## 4. Check

- `gh project field-list 25 --owner mbaneshi` shows Horizon, Lane, Box, Priority, Size, Gate, Who, Outcome, Spec and Iteration.
- A test issue opened with the *Feature* form lands in the project as **Inbox**.
- Merging a PR that closes it moves it to **Merged**; closing an issue by hand does not.
