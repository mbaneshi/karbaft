# Project management on GitHub: design

**Status:** proposal for the founder, 2026-12-15. Nothing here is applied yet. Project: <https://github.com/users/mbaneshi/projects/25> (today: private, empty, default fields only). Repo: public, 141 open issues, 2 workflows, no milestones, no issue forms.

## 1. Goal

One place where the founder sees **what is live, what is next, what waits on them, and what is parked and why**, with the agent (Claude sessions) doing the bookkeeping. GitHub is the single source of truth (global rule); we use its primitives instead of inventing a tracker.

**Non-goals:** a CRM (customer and lead data never goes into this public repo: it lives in karbaft.ir's own CRM, #377); a second tracker; ceremony for its own sake.

## 2. The map: our business → GitHub primitive

| Business concept | GitHub primitive | Notes |
|---|---|---|
| Vision, north star | Project README + pinned Discussion | `VISION.md` stays the long form |
| Founder decisions (FD-n) | Docs stay canonical; each open one is an issue with `Gate = founder` | "Needs founder" view = the founder's inbox |
| Order of work (FD-42) / lanes (FD-43) | **Horizon** and **Lane** single-select fields | Now / Next / Later; lanes below |
| Epic → feature → task | **Sub-issues** (Parent issue + Sub-issues progress, already on the board) | No separate "epic" tracker |
| Release (v0.18.4) | **Milestone** per release + generated release notes (`.github/release.yml`) | Milestone = what ships in the next tag |
| Weekly rhythm | **Iteration** field (1 week) | Current iteration = "this week" |
| "Names its box" (FD-24) | **Box** field: engine / control room / customer space | Required on every feature |
| Work that waits on something | **Gate** field + `blocked by` issue dependency | founder go · UI/AI/rebrand · Enamad/Zibal · external |
| Parking lot (`PARKING.md`) | Discussions category **Ideas**, promoted to an issue by "Create issue from discussion" | `PARKING.md` stays as the checked-in index |
| Production steps needing the founder's go | `Gate = founder-go` + saved view | FD-50 lists what the agent may do alone |
| `core-change` approval (ADR 0024) | Existing label + `core-change.yml` | Already enforced by the `label` check |
| Security | Private vulnerability reporting, Dependabot alerts, secret scanning + push protection, CodeQL | Public repo: reports must not wait in public issues |
| Progress and health | Project **Insights** charts + weekly **status update** | On track / at risk / off track, written by the agent |
| Public "what's new" | Releases + Pages (gh-pages exists) | Later; customer-facing |

## 3. Status flow (one field, mirrors how we really ship)

`Inbox → Backlog → Ready → In progress → In review → Merged → Live`, plus `Parked`.

- **Ready** = has a spec/acceptance line and a Box and a Lane (the agent can pick it up).
- **Merged** = on `dev`. **Live** = running on karbaft.ir (and demos). The gap between them is exactly the release step, which today is invisible.
- **Parked** = deliberately not now, with a `Gate` saying what unblocks it (today: UI, AI, rebranding for #377, #378, #380, #381, #198).

## 4. Fields

| Field | Type | Values |
|---|---|---|
| Status | single select | as §3 |
| Horizon | single select | Now · Next · Later |
| Lane | single select | Engine · Control room · Packs · Landing & sign-up · Onboarding · Payments & SMS · Content · Platform ops · Personal AI |
| Box | single select | Engine · Control room · Customer space |
| Priority | single select | P0 (breaks money/security) · P1 · P2 · P3 |
| Size | single select | XS · S · M · L · XL (agent estimates; XL must be split) |
| Gate | single select | none · founder-go · founder-review · UI/AI/rebrand · Enamad/Zibal · external |
| Iteration | iteration | weekly |
| Target release | built-in Milestone | vX.Y.Z |
| Spec | text | link to the spec or ADR |

Built-in fields stay: Assignees, Labels, Linked PRs, Milestone, Repository, Parent issue, Sub-issues progress.

## 5. Labels (small, orthogonal)

- **Type:** `bug`, `enhancement`, `documentation`, `research`, `security`, `chore`.
- **Area:** `area:core`, `area:server`, `area:dashboard`, `area:modules`, `area:providers`, `area:deploy`, `area:docs`, `area:content`.
- **Process:** `core-change` (exists), `needs-spec`, `good first issue` (exists).

Priority, status, lane and gate live in **fields, not labels**, so views and charts can use them.

## 6. Saved views

| View | Layout | Filter / group |
|---|---|---|
| **Waiting on founder** | Table | `Gate` in founder-go, founder-review; sorted by Priority |
| **This week** | Board | current Iteration, grouped by Status |
| **Roadmap** | Roadmap | by Milestone, grouped by Lane |
| **Now / Next / Later** | Board | grouped by Horizon |
| **Triage inbox** | Table | Status = Inbox or no Lane/Box |
| **Parked and why** | Table | Status = Parked, grouped by Gate |
| **Security & P0** | Table | label `security` or Priority P0 |
| **Release** | Table | Milestone = next, grouped by Status (Merged vs Live) |
| **Ready for an agent** | Table | Status = Ready, Gate = none |

## 7. Automation

**Built-in project workflows (no code):** auto-add issues and PRs from the repo; item closed → Merged; PR merged → Merged; reopened → In progress; auto-archive Live items after 14 days.

**Repo files (a PR, reviewed like code):**
- `.github/ISSUE_TEMPLATE/*.yml` issue forms: bug, feature (asks Box, Lane, acceptance), decision-needed, security-pointer (points to private reporting), plus `config.yml` with contact links.
- `.github/CODEOWNERS`: `crates/core/**`, `deploy/**`, `.github/**` → the founder (matches ADR 0024 and FD-50).
- `.github/dependabot.yml`: cargo, pnpm (`web/*`), github-actions; weekly, grouped.
- `.github/release.yml`: release-note categories from labels.
- `SECURITY.md`: how to report privately.
- `.github/workflows/project-sync.yml`: sets Box/Lane defaults from labels and moves cards on `release published` → Live (via the GraphQL API; token scoped to the project).
- `.github/workflows/codeql.yml` and `dependency-review.yml`.

**Done by hand once (settings):** private vulnerability reporting, secret scanning + push protection, Dependabot alerts, and converting branch protection to a **ruleset** (same required checks: `check`, `dashboard-e2e`, `site-e2e`, `label`).

## 8. Rituals (light)

- **Monday:** the agent posts a project **status update** (what went live, what merged, what waits on the founder, risks) and proposes the week's Iteration.
- **On every release:** milestone closed, items → Live, release notes generated.
- **Friday housekeeping:** stale worktrees and branches, Parked review (has its Gate cleared?).

## 9. Rules that protect us (public repo)

- No customer, lead or prospect names, phone numbers, keys, IPs or merchant ids in issues, PRs, project fields or comments. The sales pipeline lives in karbaft.ir's CRM.
- Issues link to specs; they do not inline them.
- The agent may add and move items and post updates; it never changes branch rules, secrets or workflows without a reviewed PR.

## 10. Options and what they cost

1. **Stay a personal repo (recommended now).** Projects v2, sub-issues, milestones, Discussions, Actions, Dependabot, CodeQL, rulesets all work. Missing: org-only features (to verify before relying on any): issue types, organisation-wide projects and fields, merge queue.
2. **Move to a GitHub organisation** (natural moment: the rebranding). Unlocks issue types and a merge queue (which would remove the "merge the moment it is CLEAN" babysitting under strict protection). Cost: transfer, new remotes, token and identity files, links. Decide together with the rebrand.
3. **Environments with required reviewers** for a future `deploy` workflow: the founder's go becomes a button. Not useful until deploys run from Actions (today they run through `karbaft-ops` / `karb-host-ops`).
4. **Build provenance / signed releases** (artifact attestations) to harden the SHA256SUMS manifest the upgrade wrappers rely on. Needs release builds in Actions (today: local docker buildx).

## 11. Rollout

1. **Day 1 (founder runs, or approves a script):** create fields and views on project 25; create labels and milestones; turn on the security settings.
2. **Day 1 (a PR):** the repo files in §7.
3. **Day 2:** the agent triages the 141 open issues into the fields (Lane, Box, Horizon, Gate, Status), starting with everything marked on hold.
4. **Week 2:** first status update; adjust fields that nobody uses.

## 12. Open questions for the founder

- Your own ideas for this (to merge into §2–§6).
- Personal repo for now, or organisation at the rebrand (§10)?
- Is the lane list in §4 right?
- Weekly iteration and the Monday status update: yes or lighter?
- May the agent triage the 141 issues straight into the board once the fields exist?

## 13. Verified feature availability (checked 2026-12-15)

Method: API probes on this repo (read-only) plus GitHub's own docs and changelog. "Unverified" means only a third-party source said so.

| Feature | Personal account `mbaneshi` | Evidence |
|---|---|---|
| Issue types (Task, Bug, Feature; customisable, up to 25) | **Yes** | API lists 3 types on this repo; docs: defaults exist for every user account |
| Sub-issues, hierarchy view (8 levels), Parent and progress fields | **Yes** | Hierarchy view GA 2026-03-19 |
| Issue dependencies (blocked by / blocking, ≤ 50 each) | **Yes** | GA 2025-08-21, Free plan; `gh issue create --blocked-by`, search `is:blocked` |
| "Relates to" link | **Yes (preview)** | changelog 2026-08-06 |
| Projects: table / board / roadmap, custom fields, multi-select (GA), iterations, status updates, templates, built-in workflows, import items by query | **Yes** | docs; project 25 exists with 13 default fields. Limits: 50 fields, 50,000 items |
| Auto-add workflow | **Yes, capped by plan** | Free 1, Pro 5 per project; workaround: import by query + Actions |
| Historical Insights charts | **Unverified** for personal accounts | docs say "Team and Enterprise Cloud for organizations" |
| Issue statuses and repository boards | **Preview** (2026-11-23) | Backlog, Todo, In progress, In review, Done, Not planned, Duplicate; linking a draft PR moves an issue to In progress |
| Issue fields (Priority, Effort, dates; max 25) | **Unverified** | GA for organisations 2026-07-02. Personal-account GA (2026-11-11) only in third-party posts; API returned 404 for this repo. Check Settings → Planning |
| Merge queue | **No** | docs: not available for personal-account repos |
| Auto-merge | **Yes, currently off** | repo setting `allow_auto_merge=false`. Behaviour with "up to date" required: unverified |
| Rulesets | **Yes, none today** | branch protection is used instead |
| Secret scanning, push protection, Dependabot updates | **Available, all off today** | repo security settings read via API |
| Discussions | **On** | categories: Announcements, General, Ideas, Polls, Q&A, Show and tell |
| Existing projects | 26 on the account | includes "Master Roadmap — Foundation / Product / Ventures" (#14) |

Sources: GitHub changelog (issue fields GA 2026-07-02; hierarchy view GA 2026-03-19; dependencies 2025-08-21; multi-select and "Relates to" 2026-08-06; statuses and repository boards 2026-11-23) and docs on projects, merge queue, auto-add limits and issue types.
