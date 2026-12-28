# Native previews swap Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** replace each frozen preview on the host with the native pack rebuilt from KarBaft blocks, one site at a time, with a proven way back, so the founder reviews the native site at the same address.

**Architecture:** `karb pack apply` only adds what is missing, so a swap is: back up the preview, recreate the instance from scratch on the same host and port, apply the native pack, check, and keep the backup as the rollback. One ops script (outside the repo, next to `provision-preview.sh`) does it, dry-run by default; this plan is the runbook around it.

**Tech Stack:** bash, `karb-ctl` (`backup`, `remove`, `provision`, `pack-apply`, `smoke`, `restore`), Traefik dynamic files, `scripts/site-parity.cjs`.

**Spec:** `docs/superpowers/specs/2026-12-17-native-coverage-design.md` (§3.1 packs, §7 question 7: may native packs replace the frozen previews). Parent plan: `2026-12-17-native-coverage-plan.md`, stage 0. Epic #421.

## Global Constraints
- **Founder's yes first, per site** (spec §7, question 7). Previews stay private and `noindex`; no DNS change, no cut-over (#429). Every production step on the host needs the founder's go; the script never runs unattended.
- **Dental sites (sample-customer-4, sample-customer-3, sample-customer-5):** patient photos need recorded consent that covers the new host before the native pack (which carries the photos) is applied.
- **Never the live sites.** Only `<name>.karbaft.ir` previews on the host (instances 18600 to 18714). Never touch `karbaft.ir`, the old box or a customer-facing host.
- Not during a release: read `~/.local/share/karbaft-ops/locks/` first; run nothing while a release lock exists or the release-agent has `dev` frozen. The swap changes no repo code and needs no release.
- A backup that has not been restored once on a scratch name is not a rollback (task 1).
- Data on a preview (test leads, edits made in the dashboard) is lost by a swap unless exported first; the script lists it before it acts.
- Never print `.env` or secrets; the script reads none.

## Review Focus
1. The backup is missing, empty or not restorable at the moment of `remove`: the script must refuse and change nothing (task 2).
2. `provision` or `pack apply` fails half-way after the old instance was removed: the script restores the backup and reports it, never leaves the host empty (task 2).
3. The noindex router file or the `/etc/karb/instances` line is lost in the swap: the preview becomes indexable or unreachable (task 2).
4. The native pack's image set differs from the old (missing or extra media): the post-check lists the difference (task 2).
5. A swap run twice, or on a name that is not a preview: it refuses (task 2).

## Task 1: Rehearsal on a scratch site (no customer data)
**Files:** none in the repo; scratch name `swaprehearsal` on the host, removed at the end.
- [ ] Provision `swaprehearsal` from the small `sample-customer-10` pack with `provision-preview.sh` conventions (next free port, noindex file).
- [ ] `karb-ctl backup swaprehearsal`; note the file and size. `karb-ctl restore` it under a second scratch name; `karb-ctl smoke` both. Expected: both answer 200 with the same home title.
- [ ] Remove both scratch instances, their `/etc/karb/instances` lines and noindex files. Expected: `karb-ctl status` lists neither.

## Task 2: The swap script
**Files:** Create `swap-preview.sh` (ops tooling, outside the repo, executable); the usage is copied into the epic comment.
**Interfaces:** Produces `swap-preview.sh <site> [--apply]`; reads the native pack from `sites-native/<site>/pack` (or `pack.json` plus `media/`), the preview line from `/etc/karb/instances`; writes `sites-native/<site>/SWAP.md` (backup file, hash, times, result).
- [ ] Dry run (no `--apply`) prints, changes nothing: the preview's host and port, the data on it (counts of leads and pages), the backup it would take, the pack's page and media counts, `pack apply --dry-run` output on a scratch copy, and which refusals would fire.
- [ ] Refusals (Review Focus 1 and 5): site not listed as a preview in `/etc/karb/instances`; host not `*.karbaft.ir`; a release lock present; a missing noindex file; no `--apply`.
- [ ] `--apply` steps, each verified before the next: backup and check its size and SHA-256; copy the pack to `/etc/karb/<site>.pack`; `remove`; `provision` on the same port and label; `pack apply`; restart the service; re-create the noindex file (Review Focus 3); wait for 200 and the `X-Robots-Tag: noindex, nofollow` header.
- [ ] On any failure after `remove`: restore the backup, restart, re-check 200 and noindex, write the failure into `SWAP.md`, exit non-zero (Review Focus 2).
- [ ] Post-check: run `scripts/site-parity.cjs` against the old snapshot and print coverage and the missing lines; list media in the old backup that the new site does not serve (Review Focus 4). Coverage under 95 % without a written reason is reported as "swapped, not approved".
- [ ] Test it on `swaprehearsal` for the success path, and with a deliberately broken pack (a bad `pack.json`) for the failure path: the old site must be back, serving 200, with its original home title. Expected: both paths end as described.

## Task 3: The swap order, one site per founder yes
- [ ] **First, small and no personal data:** `sample-customer-10`, then `sample-customer-9` (landing as real hero and cards). Done when the preview serves the native pack, noindex, parity reported, and the founder has looked.
- [ ] **Next:** `sample-customer-1` (home only; its library is NC-20, so the preview keeps no library until then: ask the founder whether that is acceptable before swapping, because it removes pages that exist today).
- [ ] **Hold:** `sample-customer-8`: the native pack was built from the source folder, not the live offer page (spec discrepancy, parked by the founder). No swap until the source is settled.
- [ ] **Dental, only with consent recorded for the new host:** `sample-customer-4` (home plus works section), `sample-customer-3`, `sample-customer-5` (18 topic pages; list the linked cards that lose their link first).
- [ ] After each swap: write the site's readiness line in epic #421 (the NC items it still needs) and keep `SWAP.md`.

## Task 4: Rollback drill and runbook
**Files:** Create `docs/guides/preview-swap.md` (short runbook: preconditions, dry run, apply, rollback by `karb-ctl restore`, what is lost).
- [ ] Rollback drill on the first swapped site: restore its backup, confirm the old home returns, then swap again. Expected: both directions work and take under five minutes.
- [ ] Keep each backup until that site's cut-over is decided (#429); then delete only on the founder's word.

## Self-review
Spec coverage: question 7 (replace previews, private, one at a time, dental consent) maps to Global Constraints and task 3; parity measurement to task 2; readiness lines to task 3. The plan changes no code, so it needs no `core-change` label and no release; the only repo file is the runbook in task 4. Open for the founder, before task 3 starts: yes or no per site; whether `sample-customer-1` may lose its library pages on the preview; the dental photo consent; the `sample-customer-8` source.
