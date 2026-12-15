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
| Work that waits on something | **Gate** field + `blocked by` issue dependency | founder-go · founder-review · Enamad/Zibal · external |
| Parking lot (`PARKING.md`) | Discussions category **Ideas**, promoted to an issue by "Create issue from discussion" | `PARKING.md` stays as the checked-in index |
| Production steps needing the founder's go | `Gate = founder-go` + saved view | FD-50 lists what the agent may do alone |
| `core-change` approval (ADR 0024) | Existing label + `core-change.yml` | Already enforced by the `label` check |
| Security | Private vulnerability reporting, Dependabot alerts, secret scanning + push protection, CodeQL | Public repo: reports must not wait in public issues |
| Progress and health | Project **Insights** charts + weekly **status update** | On track / at risk / off track, written by the agent |
| Public "what's new" | Releases + Pages (gh-pages exists) | Later; customer-facing |

## 3. Status flow (one field, mirrors how we really ship)

`Inbox → Backlog → Ready → In progress → In review → Merged → Released → Live`, plus `Parked` and `Done`.

- **Ready** = meets the Definition of Ready (§14).
- **Merged** = the PR is on `dev`. **Released** = a version was cut (`ship-karb`). **Live** = deployed and **verified** on karbaft.ir or the demo hosts (smoke test passed). A published release does not prove a successful deployment, so Live is set only after the upgrade check.
- **Done** = finished without code (research, docs, an ops step). **Parked** = deliberately not now, with a `Gate` saying what unblocks it.
- A closed issue is **not** automatically Merged: issues are also rejected, duplicated or superseded. Only the built-in *pull request merged* workflow sets Merged. A rejected or duplicate issue is closed with its reason and archived.

```mermaid
flowchart TD
    A[Inbox] --> B[Ready] --> C[In progress] --> D[In review]
    D -->|changes requested| C
    D --> E[Merged] --> F[Released] --> G{Deploy verified?}
    G -->|yes| H[Live]
    G -->|no| I[Investigate] --> G
    A --> J[Parked] --> B
```

## 4. Fields

| Field | Type | Values |
|---|---|---|
| Status | single select | as §3 |
| Horizon | single select | Now · Next · Later |
| Lane | single select | Engine · Control room · Packs · Landing & sign-up · Onboarding · Payments & SMS · Content · Platform ops · Personal AI |
| Box | single select | Engine · Control room · Customer space |
| Priority | single select | P0 (breaks money/security) · P1 · P2 · P3 |
| Size | single select | XS · S · M · L · XL (agent estimates; XL must be split) |
| Gate | single select | none · founder-go · founder-review · Enamad/Zibal · external |
| Iteration | iteration | weekly |
| Target release | built-in Milestone | vX.Y.Z |
| Spec | text | link to the spec or ADR |
| Who | single select | Founder · Claude · Codex · Other (agents share the founder's GitHub account, so this field is the only record of who is on it) |
| Outcome | single select | Cost per site · RAM per site · Qualified leads · Time to first site · Reliability · AI cost per operation · Paying customers · none |

Built-in fields stay: Assignees, Labels, Linked PRs, Milestone, Repository, Parent issue, Sub-issues progress.

## 5. Labels (small, orthogonal)

- **Type:** `bug`, `enhancement`, `documentation`, `research`, `security`, `chore`.
- **Area:** `area:core`, `area:server`, `area:dashboard`, `area:modules`, `area:providers`, `area:deploy`, `area:docs`, `area:content`.
- **Process:** `core-change` (exists), `needs-spec`, `good first issue` (exists).

Priority, status, lane and gate live in **fields, not labels**, so views and charts can use them.

## 6. Saved views (the founder's five-minute morning)

| View | Layout | Filter / group |
|---|---|---|
| 🎯 Today | Board | `iteration:@current status:"In progress","In review"` (at most 3 deliverables in progress) |
| 🔴 Waiting on me | Table | `gate:founder-go,founder-review -status:Live,Done` |
| 🤖 Agent work | Table | `who:Claude,Codex -status:Live,Done`, grouped by Who |
| 🔍 Needs review | Table | `is:pr is:open` |
| 🚧 Blocked | Table | blocked-by links (`is:blocked` if the project filter accepts it) or `-gate:none` |
| 🚀 Ready to ship | Table | `status:Merged,Released` (merged or released, not yet verified Live) |
| 📈 Business outcomes | Table | `-no:outcome`, grouped by Outcome |
| 🅿️ Parking lot | Table | `status:Parked`, grouped by Gate |
| 🗺️ Roadmap | Roadmap | by Milestone, grouped by Lane |
| 📥 Triage inbox | Table | `status:Inbox` or `no:lane` |

## 7. Automation (start small)

Automating a personal project from Actions needs a token with project access (the built-in `GITHUB_TOKEN` cannot reach user projects). That is a credential to keep and rotate, so **we start without it** and automate only what proves repetitive.

**Built-in project workflows (no code, no token):** *pull request merged* → Merged; *item reopened* → In progress; auto-add from the repo (plan-limited, so the first fill is *import by query*); auto-archive Live after 14 days and Done after 7. **Not** *item closed → anything* (see §3).

**Repo files (a PR, reviewed like code):** issue forms (bug, feature, decision), CODEOWNERS, Dependabot, release-note categories, SECURITY.md. **Later, if needed:** a workflow that sets Released/Live from the release and upgrade steps (needs the token above).

**Settings (founder, once):** private vulnerability reporting, secret scanning + push protection, Dependabot alerts, CodeQL default setup. **Auto-merge** is enabled as a separate step after CI has proved reliable; the ruleset conversion is its own change.

## 8. Rituals (light)

- **Monday:** the agent posts a project **status update** (what went live, what merged, what waits on the founder, risks) and proposes the week's Iteration.
- **On every release:** milestone closed, items → **Released**, release notes generated. Items move to **Live** only after the deployment is verified (smoke test passed).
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

## 12. Decisions (founder, 2026-12-15)

- **Project 25 ("KarBaft") is the only KarBaft project.** No other project is referenced or related to it.
- **Lanes:** Shop and Research are kept (Research may later become a work type).
- **No blanket UI/AI/rebrand gate.** The 31 personal-AI, AI-OS and UI-research items are in the **Backlog** alongside everything else (none are Parked), so they are visible and evaluated with all other work.
- **Gate records only a real blocker or approval** (`founder-go`, `founder-review`, `Enamad-Zibal`, `external`). Genuine technical dependencies stay as *blocked by* links.
- **Backlog inclusion does not authorize implementation.** An item is built only after it reaches **Ready**, which includes the explicit approvals it needs (kernel: `core-change` label; production: FD-50; AI, UI and brand direction: the founder).
- **Ready means nothing blocks it** (Gate = none). Issues waiting on Enamad/Zibal (#175, #319, #320) are Backlog until their gate clears. Eight Ready items remain.
- **Issue closures** (verified against the issues): close #22, #52, #192. Keep open: #268 (no record posted on #191), #269 (PR #205 still open), #332 (README note and preflight not in the repo), #363 (follow-up open). Review before closing: #191, #237, #270.
- **Less automation first; auto-merge and delete-branch-on-merge only as a separate, later step.**
- **Re-runnable scripts:** statuses are replaced only on an empty project; triage validates everything first and keeps manual edits; both are covered by `scripts/test-gh-project`.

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

Sources: GitHub changelog (issue fields GA 2026-07-02; hierarchy view GA 2026-03-19; dependencies 2025-08-21; multi-select and "Relates to" 2026-08-06; statuses and repository boards 2026-11-23) and docs on projects, merge queue, auto-add limits and issue types.

## 14. Definitions, outcomes and agents

**Definition of Ready** (an agent can pick the issue up without asking): the business problem; what is in and out; acceptance criteria; dependencies and approvals (Gate), including the explicit approval the item needs (kernel, production, or the founder's product, AI, UI or brand direction); how it will be tested; how it will be verified in production; Box and Lane set. **Being in the Backlog never authorizes implementation.**
**Definition of Done:** merged with CI green; the acceptance criteria met; docs and the kernel ledger updated if touched; released; **verified Live** (or Done for non-code).

**Business outcomes.** Merged PRs are not progress by themselves. Each deliverable may name one **Outcome** (cost per site, RAM per site, qualified leads, time to first site, reliability, AI cost per operation, paying customers); the 📈 view shows work tied to a measurable result. Principle to defend in review: build shared capability from real use, and do not widen the product faster than customers can validate it.

**Agents.** One lane per worktree (FD-23). The `Who` field records who is on an item. An independent second reviewer (a different agent or model) on risky changes reduces self-confirmation, The coding agent that works in this repository uses the founder's GitHub account, so the `core-change` label and FD-50 stay the real control. A second agent reports that it works through its own GitHub identity and fork, which would make contributions distinguishable (reported by that agent; not verified by us).

*Revision note:* §3, §4, §6, §7 and §14 were revised after an independent review of this proposal on 2026-12-15 (closed ≠ merged, released ≠ live, less automation first, definitions, outcomes, founder views).
