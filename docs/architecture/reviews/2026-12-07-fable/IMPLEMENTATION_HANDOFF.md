# Implementation handoff — revised H0 and roadmap with runnable exit tests

Everything here is a **recommendation** conditional on the decisions in [`FOUNDER_DECISIONS.md`](FOUNDER_DECISIONS.md). Facts marked **verified** were read in code or measured at commit `1ef5c169`. Scope lines come from `../../REVIEW_ROUND_2.md` §N/§O (the approved H0) and `../../ARCHITECTURE_BASELINE.md` §11/§14; this document adds, re-prioritises and sequences. Nothing in "do not" starts without a founder decision.

## 1. Reconciliation of the six production blockers with H0

| Blocker (Pass A §F) | H0 item | Status at `1ef5c169` (verified) | Change |
|---|---|---|---|
| No backup/restore/export | H0-6 | not built | keep; add off-host encrypted copy and an automated restore test; export → H1 (configuration first) |
| No user/role/password/session management | none | `ground user add` only | **add H0-10**; roles UI → H1 |
| Agent reach exceeds changeset coverage | H0-1 | `lead.*`, `faq_item.*`, `page.*`, `post.*` are `Auto` | keep; F1 iterates every registered command |
| Personal-data lifecycle absent; event log holds payloads | H0-2, H0-3, H0-4 + `lead.erase` | not built; `event_log.before/after` store full lead JSON; no `secure_delete` | keep as approved |
| No SMS/payment adapter | not H0 | traits and fakes only | agree: not needed for a paid website with Bale notifications |
| Observability | H0-9 | `/healthz` = `SELECT 1`; no gate in `deploy.sh` | keep; **add H0-12** `/readyz` |

## 2. Added H0 tasks

| # | Task | Why before customer one | Effort |
|---|---|---|---|
| H0-10 | `user.set_password` (Human only; `Ask` for agents; invalidates the user's other sessions), `user.revoke_sessions`, CLI `ground user set-password`; event-logged without values | the customer holds a password | 1 d |
| H0-11 | Reject mutating `/v1` requests that carry a session cookie from a cross-site `Origin`/`Sec-Fetch-Site`; keep SameSite=Lax and JSON-only as the second layer | gap is live (verified by experiment) | 0.5 d |
| H0-12 | `/readyz`: 503 unless DB writable, migrations current, outbox oldest-due < 15 min, failed outbox rows reported, last `audit verify` time | lifecycle scripts need a truth signal | 0.5 d |
| H0-13 | `scripts/instance` (`provision`, `upgrade`, `backup`, `restore`, `move`, `remove`, `status`), `deploy/instances.toml`, Caddyfile generator, unit limits (`MemoryMax`, `MemoryHigh`, `CPUQuota`, `TasksMax`) in `deploy/ground@.service` | this is how customer one is operated | 2 d |
| H0-14 | Release workflow on tag (musl binary + checksum); `deploy.sh` refuses dirty or untagged trees for production | the deployed artifact must be the tested one (today `deploy.sh` builds the working tree, verified) | 1 d |
| H0-15 | First migration fixture database captured at the first customer's release tag; test opens and serves it with the current binary (F8) | baseline §11 forbids upgrades without it | 0.5 d |
| H0-16 | `RESERVED_TABLES` += `outbox`, `notify_link_codes`; `key_file` removed or implemented | declared-not-enforced hygiene (verified) | 0.5 d |

## 3. Priority corrections

- **H0-7**: keep K1–K3 tests and the `notify::link` fix; **move K5** (proposer ∩ approver) to H1 with atomic changesets — moot with one role.
- **H0-8** (Persian privacy notice): keep; it gates the first lead.
- **Platform spec Phase S items 4–7** (SMS-code login, host agent provisioning, demos, Connections + metering, wildcard certificate, smsgate failover): **not H0, not H1** (FD-4, FD-16).

### Unnecessary for the first customer

Control plane as a `ground` instance; host agent; self-service demos; metering and billing; OpenAPI; Prometheus `/metrics`; private registry; three-way pack upgrade; module lock files; roles UI; Workspace shell; data visualisation.

## 4. Dependencies

```
H0-2 (AUDIT_VALUES allowlist, x-type phone) ─► H0-3 (safe payloads, cause column) ─► H0-4 (sweep, lead.erase, secure_delete, WAL truncate)
H0-1 (default Ask) ─────────────────────────────────────────────────────────────► F1
H0-5 (supervised tasks) ─► H0-4 (the sweep runs supervised)
H0-6 (backup/restore commands) ─► H0-13 (scripts call them) ─► H0-14 (upgrade = backup → switch → /readyz → rollback)
H0-12 (/readyz) ─► H0-13
H0-10, H0-11, H0-15, H0-16: independent
Deploy gate (H0-0) requires the H0-3 privacy test to exist
```

## 5. Security invariants to hold at launch

K1–K6 from `../../REVIEW_ROUND_2.md` §A.3 (amended), plus:

| # | Invariant | Check |
|---|---|---|
| S1 | Agents never approve (`changeset.approve` is `Never`; `agent_for` strips `changeset:*`) — verified today | existing tests |
| S2 | Visitors run only `<type>.intake` with `Auto` — verified today | existing tests |
| S3 | No personal value in logs, metrics or problem bodies | F2 extended to log capture |
| S4 | Secrets never enter the event log, exports or backup manifests | export test with sentinel token |
| S5 | Mutating `/v1` requests require a same-site origin (H0-11) | integration test: cross-origin → 403 |
| S6 | Cookie is `Secure` whenever `base_url` is https (verified) and production `base_url` is always https | `scripts/instance provision` refuses http |
| S7 | The agent reads no personal entity by default (`AGENT_READ = None`) | Round 2 §B acceptance tests |
| S8 | The `System` actor runs only an allow-listed command set | unit test over the allow-list |

## 6. Measurable acceptance criteria for the first paying customer

1. `cargo test` includes and passes F1 (agent context × every mutating command → only explicit `Auto` succeeds), F2 (sentinel lead → create, update, erase, purge → no sentinel in any live table or in the WAL after checkpoint), F3 (failure injection after write → no row, event or outbox change), F5 (backup → fresh dir → serve → same pages and leads; `audit verify` ok), F19 (terminal outbox failure listed and retryable).
2. `scripts/instance provision` yields a TLS-served instance in under 5 minutes on staging; `upgrade` to a deliberately broken tag rolls back automatically; `restore` of a nightly backup passes `audit verify`; `move` to a second host serves the same site and leads.
3. `/readyz` is 200 on every instance after a deploy and flips to 503 within 15 minutes of a forced terminal outbox failure.
4. Cross-origin JSON POST with a valid cookie → 403; same-site → unchanged behaviour.
5. Password change invalidates the user's other sessions (test).
6. The Persian privacy notice is published, stating retention, backup window and the Bale copy.
7. `docs/metrics.md` has a row for the launch tag: RSS idle and warm, p95 read and write, disk per instance, backup duration, instances per host.

### First customer versus fleet scale

| First customer (H0 + additions) | Fleet scale (H1–H3) |
|---|---|
| default-deny agent; safe payloads; retention and erasure; backup with restore test; supervision; password and session commands; origin check; `/readyz`; lifecycle scripts and inventory; deploy by tag; privacy notice | inventory-driven rolling upgrades; `/metrics` and alerts; on-demand TLS with `ask`; metering and billing; self-service onboarding; control plane if ever; roles UI; export → apply round-trip; `cargo deny`; fixture database per release |

## 7. Roadmap with runnable exit tests

| Step | Scope | Exit test |
|---|---|---|
| 0 | H0-11, H0-12, H0-16, H0-14 release workflow | integration tests: cross-origin 403, readiness 503; CI emits a checksummed musl binary on tag |
| 1 | H0-1, H0-2, H0-3, H0-4 (+ `lead.erase`), H0-5 | F1, F2, supervision panic test; `s1_exit`, `s2_exit` green |
| 2 | H0-6 `ground backup`/`restore`; H0-10 | F5; "other sessions invalid after password change" |
| 3 | H0-13 scripts, inventory, Caddyfile generator, unit limits; H0-15 fixture | provision → serve → upgrade → bad-tag rollback → restore → move, scripted end to end on staging; metrics row recorded |
| 4 | **First paying customer live (C0)** | all criteria in §6 green; one real lead; one real approved agent changeset |
| 5 | H1 kernel: logical SDK boundary and the three leaks; `site` migration steps 1–3; namespacing with aliases; module settings | fitness: no `site_` table name in `crates/server/src` SQL; block registry has two providers; `faq` settings group appears in the dashboard |
| 6 | H1 contracts: `/v1/describe`, output and error schemas, `Ctx` middleware with request id and spans, generated reads with `AGENT_READ`, atomic changesets with proposer ∩ approver, `site` steps 4–5 | F6 snapshot; agent `faq_item.create` → proposal with generic before/after card; `partial` status gone; `ground-core` exports no `site` symbol |
| 7 | Design system 1–3: token source, generator, Karbaft (Orosi) manifest, contrast CI; renderer registry, list columns, responsive Admin shell; primitives adopted; component lab with axe and screenshots | contrast script green for both modes; axe reports zero violations on the lab; screenshot baselines for orosi × {light, dark} |
| 8 | Dead-letter visibility; config export → `pack apply` round-trip (F18); `cargo deny`; fixture database per tag (F8) | F18, F8 green |
| 9 | Design system 4–5: public themes consume manifests; `Simple` mobile shell | public home within the Lighthouse budget; owner flow (login → leads → approve) passes at 360 px |
| 10 | H2: `x-ref`, declared filters and indexes, saved views, custom fields (`extra` column), due jobs (retention sweep migrates onto them) | a CRM-type customer runs on configuration only; a view saved by the agent through a changeset |
| 11 | Adapters: Kavenegar and second SMS; Zibal with payment-intent rows; storage port (local, Arvan); local-LLM contract run | contract suites green per adapter; "payment succeeded, response lost" reconciled by the polling test |
| 12 | Fleet: inventory-driven rolling upgrade, `/metrics`, nightly verify roll-up, on-demand TLS when domains exceed 50 | 10 staging instances upgraded with zero failed `/readyz`; one page of instance health |
| 13 | Design system 6–7: `Workspace` shell with the editor; data-visualisation primitives | editor passes axe and screenshots; lead-funnel chart renders RTL with a Jalali axis |

Steps 5–7 can run in parallel with coding agents. Step 4 is the first commercial gate; nothing after it starts before it passes.

## 8. Handoff notes for the implementation agent

**Read first:** `../../ARCHITECTURE_BASELINE.md` with [`PROPOSED_AMENDMENTS.md`](PROPOSED_AMENDMENTS.md) as approved by the founder, `../../REVIEW_ROUND_2.md` §N/§O, this document, `.claude/CLAUDE.md`.

**PR order (each independently reviewable, each with its named test):**
1. H0-11 origin check + H0-12 `/readyz` + H0-16 reserved tables and `key_file`.
2. H0-1 default `Ask` for generated create/update and `page.*`; F1 over every registered command.
3. H0-2 `AUDIT_VALUES` allowlist + `x-type: phone` registry with one normalizer (delete `is_normal_mobile` and the form's own call).
4. H0-3 safe payloads + `cause` column, hash-compatible; `audit verify` green on old rows.
5. H0-4 retention sweep + `lead.erase` + `secure_delete=ON` + `wal_checkpoint(TRUNCATE)`; H0-5 supervised tasks; F2.
6. H0-6 `ground backup|restore` via `VACUUM INTO`; F5.
7. H0-10 password and session commands.
8. H0-13 scripts, inventory, Caddyfile generator, unit limits; H0-14 deploy by tag; H0-15 fixture; staging run recorded in `docs/metrics.md`.
9. H0-7 K1–K3 tests + `notify::link` through `SettingsStore` + user/role events; H0-8 privacy notice text from the founder.
Then H1 per §7 steps 5–8.

**Keep green in every PR:** the full test suite (317 Rust + 138 dashboard at the reviewed commit); clippy `-D warnings`; after step 5, no `site_` table name in SQL outside the site module; after step 4, no personal value in any event payload; no foreign URL in rendered output.

**Measurement duty:** append a row to `docs/metrics.md` at each tagged release (RSS idle and warm, p95 read and write, disk per instance, backup duration, instances per host). Re-run the capacity protocol (Pass B §E.6) on the target VPS class before raising the host ceiling.

**Do not:** build the control plane, demos, metering, OpenAPI, Prometheus `/metrics`, a workflow engine or any UI framework migration; rename `/v1` identifiers except through the approved namespacing PR with aliases; copy a live WAL database as a backup; deploy anything without a tag and a passing `/readyz`.
