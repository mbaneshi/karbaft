# Independent architecture review — 2026-12-07 (Fable)

> **Errata:** see [`ERRATA.md`](ERRATA.md) (accepted corrections). **Founder decisions** were recorded on 2026-12-07 in [`FOUNDER_DECISIONS.md`](FOUNDER_DECISIONS.md).

> **Name:** these records predate FD-33 (2026-12-10), which renamed the engine `ground` → `karb`. They keep the old name as written.

**Reviewed commit:** `1ef5c169b73bdcdc477e10c427902432f99caebe` (review reference `arch-review-v1.0-rc.1`; the tag was not present on the repository the reviewing session could reach, so verification is by commit hash).
**Reviewer:** an independent AI architect session (Claude, "Fable"), read-only, with builds, tests and isolated experiments on temporary databases.
**Status of this directory:** a permanent historical record. Nothing here amends an ADR or the candidate baseline directly; [`PROPOSED_AMENDMENTS.md`](PROPOSED_AMENDMENTS.md) proposes, [`FOUNDER_DECISIONS.md`](FOUNDER_DECISIONS.md) lists what needs approval. **No decision in this directory is approved** unless the founder marks it so.

## Documents

| File | What it is | Authority |
|---|---|---|
| [`PASS_A.md`](PASS_A.md) | The complete independent assessment, written **before** reading `docs/architecture/`, `docs/adr/`, `VISION.md`, `KERNEL.md`, `PARKING.md` or the specs. Preserved unchanged, except that session-local scratch directory paths were replaced with `<session-scratchpad>` | Verified facts, inferences and recommendations as labelled inside |
| [`PASS_B.md`](PASS_B.md) | The complete comparative assessment: Pass A versus the existing research, the founder's updated context (Karbaft brand, deployment model, design-system brief), new experiments, and final recommendations | Same |
| [`COMPARISON_MATRIX.md`](COMPARISON_MATRIX.md) | The position taken on every material decision (AGREE / AGREE WITH AMENDMENT / DISAGREE / MISSING FROM BASELINE / PREMATURE / REQUIRES EVIDENCE / FOUNDER DECISION), with evidence, plus the contradictions found between documentation, implementation and proposal | Extracted from Pass B §B and kept as the maintained version |
| [`FOUNDER_DECISIONS.md`](FOUNDER_DECISIONS.md) | Decision register: each open decision with options, the reviewer's recommendation and consequences | The decision register: FD-1 onward, approved entries dated (it grew past this review; FD-46 on 2026-12-13) |
| [`PROPOSED_AMENDMENTS.md`](PROPOSED_AMENDMENTS.md) | Exact text proposed for `ARCHITECTURE_BASELINE.md`, ADR amendments and new ADRs | Proposals |
| [`IMPLEMENTATION_HANDOFF.md`](IMPLEMENTATION_HANDOFF.md) | Revised H0 plan, roadmap with runnable exit tests, dependencies, acceptance criteria, and the handoff for the implementation agent | Recommendations, conditional on the decisions above |

Pass A and Pass B are complete reports and therefore overlap with the four satellite documents; the satellites are the versions to maintain, the passes are the record.

## Executive summary

**Verified fact.** At the reviewed commit the platform is a small, disciplined kernel: every mutation is a named command checked by policy and an autonomy gate, executed in one SQLite `BEGIN IMMEDIATE` transaction, and appended to a hash-chained event log; agent writes are quarantined into human-approved changesets with pure-replay preview. The CI-equivalent pipeline passed in the reviewing session (317 Rust tests, 138 dashboard tests, clippy `-D warnings`, fmt, svelte-check clean). A release build measured 17.5 MB idle RSS per instance; 20 instances ran in 367 MB; a single instance sustained ~850 writes/s; `VACUUM INTO` produced a verifiable backup under write load in 13 ms.

**Verified fact.** It is not production-ready for a paying customer at this commit: no backup/restore/export, no password change or session revocation, the agent can run every `Auto` command directly (only four page commands are proposal-gated), personal data sits in the immutable event log and the outbox, retention is declared but never enforced, health is `SELECT 1`, and the deploy script has no gate.

**Inference.** The existing research (`AUDIT.md`, `REVIEW_ROUND_2.md`, `COMPOSITION.md`, `SYSTEM_ARCHITECTURE.md`, `ARCHITECTURE_BLUEPRINT.md`, `FINAL_REVIEW.md`, `ARCHITECTURE_BASELINE.md`) reaches the same spine independently and is sharper than Pass A on privacy. Pass A and the baseline agree on roughly 80 % of material decisions (27 AGREE, 12 AGREE WITH AMENDMENT, 2 DISAGREE, 5 MISSING FROM BASELINE, 2 PREMATURE).

**Recommendation.** Approve the candidate baseline with the amendments in [`PROPOSED_AMENDMENTS.md`](PROPOSED_AMENDMENTS.md): move the `site` module out of core as the SDK's reference implementation; module-qualify entity and command identifiers before `/v1` freezes; add password/session commands, a same-site origin check, `/readyz` and the instance lifecycle scripts to H0; adopt one process per business instance under systemd template units with cgroup limits on a shared Iranian VPS; defer the control plane, host agent and self-service demos; found the Karbaft design system on one token source shared across surfaces with separate theme manifests.

## Label vocabulary

The passes use short tags; the satellites use the labels below. Mapping:

| Label in satellites | Tags in the passes | Meaning |
|---|---|---|
| **Verified fact** | [V] code read, [M] measured | Read in source or observed in a build, test or experiment in the reviewing session |
| **Inference** | [I], [D] documented | Follows from verified facts or from repository documents; not directly exercised |
| **Recommendation** | [R] | The reviewer's judgement |
| **Proposed decision** | FOUNDER DECISION | Needs the founder's explicit approval |
| **Approved decision** | — | Only where the founder has marked it; none in this directory at the time of writing |
| **Deferred** | Defer / [D] in the baseline | Intentionally not now; the trigger to revisit is stated |
| **Unresolved** | [U], REQUIRES EVIDENCE | Could not be determined from the repository or this session |
| External evidence | [S] search-result text, [K] prior knowledge | Not verified against a primary source in this session (see limitations) |

## Verification limitations and disclosures

1. **Tag.** `arch-review-v1.0-rc.1` was absent from the accessible repository; the commit was fetched by hash.
2. **Upstream artifacts.** PR #14 (deploy gate) and issue #13 live in the canonical repository and could not be inspected. At `1ef5c169` `deploy/deploy.sh` contains no gate; the baseline's `[I]` tag for H0-0 applies to a later commit.
3. **Exposure.** `.claude/CLAUDE.md` was auto-loaded before Pass A and contains prior decisions; findings that coincide with it are marked `[CLAUDE.md-exposed]` in Pass A. The loaded copy was the one at `0acdcad`; the copy at the reviewed commit already carries the corrections the baseline §19 describes (see Pass B §0.3).
4. **External sources.** Primary documentation sites (caddyserver.com, sqlite.org, w3.org, bits-ui.com and others) were blocked by the session's network policy. Industry comparisons rest on search-result text or prior knowledge and are labelled so. No recommendation depends solely on an external claim.
5. **Experiment conditions.** Release builds were glibc, not the musl/scratch image; the host was a 4-core container, not an Iranian VPS; load came from a local Python client. Numbers indicate orders of magnitude and should be re-measured per Pass B §E.6 on the target VPS class.
6. **No browser was driven** against the dashboard; dashboard assessment is from source and jsdom tests.
7. **No real provider** (Bale, AvalAI) was contacted.
8. **Repository changes.** The review made none. This directory was added by a documentation-only pull request; application code, tests, dependencies, migrations, infrastructure, ADRs and the candidate baseline are untouched.
