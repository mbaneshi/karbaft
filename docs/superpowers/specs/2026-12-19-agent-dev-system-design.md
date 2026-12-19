# Agent development system: boundaries, identities and remote validation

**Status:** proposed 2026-12-19. The founder's decisions of 2026-12-19 are recorded in §1; everything
in §4–§6 is a design for the founder to approve, and nothing in them is switched on by this document.

**Goal.** A reliable, minimal, secure AI-native development system: agents work independently
inside boundaries that are *enforced*, not only written down. Architectural decisions, kernel
changes and production deploys stay with the founder (ADR 0024, FD-34, FD-50). The worktree
strategy (FD-23), the release-agent's role (CLAUDE.md, "One merger") and the approval gates stay
as they are. Existing infrastructure first; a new tool only where it solves a concrete problem
better than what we have.

## 1. Decisions (founder, 2026-12-19)

1. **Disk:** clean old Homebrew versions only after a dry run, keeping a rollback for critical tools (§7).
2. **Rust:** hybrid. The Mac stays a light development and agent-orchestration machine; heavy
   compilation and parallel validation run remotely, isolated from production (§5).
3. **Approval gates:** ship the agent guard hook now as a **temporary guardrail, not a security
   boundary**; design a proper identity and permissions model separating founder, development
   agents and release-agent (§4).
4. **Svelte:** the official Svelte MCP server for agents, and frontend validation that runs on its own.
5. **Zellij and gh:** upgrade only when every agent session is stopped and a rollback is kept (§7).
6. **Neovim, LazyVim, WezTerm:** unchanged for now.

## 2. Findings (audit of 2026-12-19)

| Area | Finding | Consequence |
|---|---|---|
| Approval gates | Agents act through the founder's GitHub account and keyring token | `core-change.yml` sees `mbaneshi` as the actor whoever applied the label |
| Approval gates | ADR 0024 names a "founder-owned local permission file" denying agents the label commands. **It does not exist** (no project, local or user Claude settings carry such a rule) | The ADR's first layer was missing; the guard hook in this PR supplies it |
| Approval gates | "Only the release-agent merges" is prose in CLAUDE.md, enforced by nothing | A session can merge by mistake |
| Approval gates (good) | Branch protection on `dev`: strict required checks (`check`, `dashboard-e2e`, `site-e2e`, `label`), admins included, no force push; CODEOWNERS; the token has no `workflow` scope | Keep all of it |
| Mac | M1, 8 GB RAM, 245 GB disk with **~3 GB free**; no Rust toolchain installed | `just check` and `just serve` cannot run; the work-plan rule (100 GB free before a cold build) cannot be met |
| Mac | `~/.local/bin/disk-guard.sh`, named in `docs/operations/work-plan.md` §7, does not exist | The documented automatic cleanup is not running |
| Validation | Rust is checked only in CI; `rust (test)` takes 13–18 min on `ubuntu-latest` | Slow feedback; strict protection multiplies it |
| Validation | Frontend checks need no Rust: `just check-web` ran in 70 s on the Mac (svelte-check 0 errors, 793 tests) | Agents can validate Svelte locally today |
| Infrastructure | `ubu-karb-ci` runner is registered and online, but `CI_RUNNER` is unset (work-plan §7: off until the trial) | Remote capacity exists and is unused |
| Infrastructure | `ubu` is reachable on the tailnet; this Mac has never trusted its SSH host key | Remote validation needs a founder-verified host key first |

## 3. What ships now (this PR)

- `scripts/agent-guard`, a Claude Code `PreToolUse` hook (wired in `.claude/settings.json`). For every
  agent session it blocks applying or removing `core-change`, changing repository variables or
  secrets, and merging or updating a PR branch unless the session was started with
  `KARB_AGENT_ROLE=release-agent`. Reads pass. It fails closed. Tests: `just test-agent-guard`.
- **Limits, stated plainly:** it reads the command text of Claude's Bash tool only. It does not see
  the GitHub web UI, other programs, or a command assembled by indirection, and an agent with
  write access to the repository could propose changing it (CODEOWNERS sends that to the founder).
  It is a guardrail against honest mistakes until §4 is in place, then it stays as a second layer.
- The founder's own merges are unaffected unless made through a Claude session; then start that
  session with `KARB_AGENT_ROLE=release-agent`.
- `just check-web` / `just check-rust` (`just check` runs both). `check-web` now matches CI's `web`
  job, including `tokens:check` and `lint:styles`, which the old `check` skipped.
- `.mcp.json`: the official Svelte MCP server (`https://mcp.svelte.dev/mcp`; docs lookup and
  `svelte-autofixer`). A development-time tool only, so the runtime rule on foreign services does
  not apply. If it is filtered from Iran, swap to the local package `npx -y @sveltejs/mcp`.
- Not in this PR, because `.github/` is the founder's: a CI step running `scripts/test-agent-guard`.

## 4. Identity and permissions model (design, founder decision)

### Principle

A boundary is real only when GitHub or the host enforces it for an identity. Today one identity
does everything, so every rule is a convention. The model gives each role its own identity with
only the rights that role needs; the existing checks then become proofs without being rewritten
(`core-change.yml` already rejects a label applied by anyone outside `CORE_CHANGE_AUTHORIZERS`).

### Roles

| Right | Founder (`mbaneshi`) | Development agents | Release-agent |
|---|---|---|---|
| Push branches, open PRs, comment, edit issues and the project | yes | yes | yes |
| Apply `core-change` that counts | **yes (only)** | no: applied by them it fails the check | no: same |
| Merge into `dev`, update PR branches | yes | **no** (enforced, below) | yes, only CLEAN PRs |
| Change `.github/`, workflows, variables, secrets, branch protection | **yes (only)** | no (no `workflows`, `administration`, `secrets`, `variables` rights) | no |
| Production (`karbaft-ops upgrade`, `karb-host-ops`) | yes | **no** credentials at all | only the FD-50 wrappers |
| Remote build host (§5) | yes | yes, as the build user only | yes, as the build user only |

### GitHub identities

- **Founder:** the existing account, admin, the only `CORE_CHANGE_AUTHORIZERS` entry.
- **Development agents:** one machine account (say `karbaft-dev-bot`) or GitHub App, repository role
  *write*, with a fine-grained token limited to this repository: Contents RW, Pull requests RW,
  Issues RW, Projects RW, Metadata R. No Workflows, Administration, Secrets or Variables permission.
- **Release-agent:** a second identity (`karbaft-release-bot`) with the same token rights, plus the
  right to merge, which GitHub grants through a ruleset (next point).
- **Enforcing "one merger":** a ruleset on `dev` with *Restrict updates*, whose bypass list holds
  only the founder and the release identity. The classic branch protection (required checks,
  strict, admins included) stays separate and keeps applying to everyone, the release identity too.
  *To verify on a scratch branch before relying on it:* that a non-bypass PR merge is refused and
  that the bypass does not skip the required checks of the separate protection.

### Credentials on the Mac (the second half of the boundary)

A token in a file or keyring that every process of the founder's macOS user can read is not
separated, whatever GitHub enforces. Two stages:

1. **Attribution and limits (first):** each agent session starts with its role's token in
   `GH_TOKEN` and `KARB_AGENT_ROLE`, from a small launcher; the founder's own token stays in the
   keyring for the founder's shell. Mistakes are now blocked by GitHub and attributed in the
   timeline. A malicious process on the same user could still read another token: this stage
   protects against error, not against compromise.
2. **Isolation (later):** development agents run where the founder's and the release tokens are
   not present: a separate macOS user, or Claude Code cloud sessions, or the build host of §5
   under its own user. The release-agent stays on the Mac in its own session.

### Rollback

Delete the ruleset; remove the bot accounts' access; sessions fall back to the founder's token.
The guard hook keeps the conventions in the meantime.

## 5. Remote validation (design, uses existing infrastructure)

### What we have

- `ubu`: the lab and staging host (ADR 0018), 8 CPUs, on the tailnet, already registered as runner
  `ubu-karb-ci` (user `karbci`, Docker). `docs/ci-runner.md` describes three runners for
  parallel jobs, the fork rule, and the trial still to do.
- Not candidates: `arvan-box` and the karbaft.ir host (production, personal keys), `webcad` (our
  operations, ~2.3 GB free RAM), `ger` (foreign lane).

### Stage A: switch on the runner we already have (no new tool)

Agents get remote, parallel Rust validation by pushing their branch and opening a **draft PR**
early; CI is the validator and GitHub records every result. This is the trial `docs/ci-runner.md`
and work-plan §7 already call for.

1. Founder verifies `ubu`'s SSH host key over a trusted path and checks capacity (`nproc`,
   `free -g`, `df -h`): three runners need about 60 GB of build caches.
2. Trial one job type, then set `CI_RUNNER=karb-ci`; compare `rust (test)` times with the 13–18 min
   baseline; keep it only if clearly faster and stable.
3. Rollback: `gh variable delete CI_RUNNER` (jobs return to `ubuntu-latest`).

### Stage B: interactive remote checks, only if Stage A's loop is too slow

`just check-rust-remote` sends the worktree to a dedicated `karbdev` user on `ubu` with `rsync` over
SSH and runs fmt, clippy and the tests there, one target folder per worktree. Plain SSH and rsync,
nothing new to install on the Mac.

- `karbdev`: no sudo, no Docker group, no access to staging's files or to the runner's folders,
  an SSH key used for nothing else, resource limits so the runners keep their share.
- Rollback: delete the recipe and the user.

### Isolation from production, and one risk to settle first

Neither stage gives the build host any production credential, and no production host builds.
But `docs/ci-runner.md` notes that Docker access is root on the host, and ADR 0018 places
**staging** on the same `ubu`. Code pushed by agents runs there. Before Stage A the founder
decides: staging holds nothing of value (no real provider keys, no customer data), or staging
moves, or the runner moves to a fresh VM on `ubu` with nothing else on it.

## 6. Visibility of agents needing attention

Zellij 0.46 (released 2026-11) adds an attention inbox across sessions and forwards desktop
notifications (0.45.1). After the upgrade in §7: verify how a waiting Claude session reaches the
inbox before building a layout around it. Until then, the *Now* issue stays the single place for
state and the founder's queue (working agreement, point 1).

## 7. Workstation changes (prepared, not applied)

- **Homebrew cleanup:** `brew cleanup --dry-run` lists 533 old formula versions, about 33.9 GB, mostly
  libraries (folly, wangle, fizz, watchman, llama.cpp). Clean every formula **except** the critical
  set, which keeps its previous versions for rollback: `zellij gh neovim git node pnpm just sqlite
  fish jj lazygit starship`. Current versions are never removed by cleanup.
- **Upgrades (Zellij 0.44.0 → 0.46.1, gh 2.89.0 → 2.108.0)**, only with every agent session stopped:
  1. `zellij list-sessions` shows none running, no Claude session is mid-task.
  2. Save the working binaries: `cp "$(command -v zellij)" ~/.local/bin/zellij-0.44.0` and
     `cp "$(command -v gh)" ~/.local/bin/gh-2.89.0`. Then `brew upgrade gh zellij`.
  3. `zellij setup --check` and `gh auth status`; start one session and check the keybinds
     (`clear-defaults=true` in `config.kdl`).
  4. Rollback: run the saved binary (`~/.local/bin/zellij-0.44.0`), or reinstall the old version
     from the Cellar copy that the cleanup above keeps. Sessions created by 0.46 do not reattach
     under 0.44, so stop them first.

## 8. Open questions for the founder

1. Machine accounts or GitHub Apps for the two agent identities (§4)?
2. Is staging on `ubu` safe to share with the runner, or does one of them move (§5)?
3. After Stage A, is Stage B needed at all?
