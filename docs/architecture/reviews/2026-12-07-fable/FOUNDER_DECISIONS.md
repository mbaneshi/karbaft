# Founder decision register

Status legend: **Proposed decision** (needs founder approval) · **Approved decision** (founder has approved) · **Deferred** · **Unresolved**. Each entry gives the options, the reviewer's **recommendation**, and the consequences. Evidence is in [`COMPARISON_MATRIX.md`](COMPARISON_MATRIX.md) and [`PASS_B.md`](PASS_B.md). Decisions already listed by the candidate baseline (§18) are repeated here only where this review adds to them.

| # | Decision | Options | Recommendation | Consequences of the recommendation | Status |
|---|---|---|---|---|---|
| FD-1 | Approve `ARCHITECTURE_BASELINE.md` as v1.0 with the amendments in [`PROPOSED_AMENDMENTS.md`](PROPOSED_AMENDMENTS.md) | (a) approve with all amendments; (b) approve without some; (c) reject | (a) | No new runtime service; adds the `site` migration, namespacing, H0-10…16, the operating model and the design-system section to scope | **Approved decision** (2026-12-07) |
| FD-2 | Module-qualified identifiers (`leads.lead`, `leads.lead.create`) with short aliases while unambiguous | (a) namespace now, before `/v1` freezes; (b) keep global names and a well-known registry; (c) namespace tables only (status quo) | (a) | API-visible rename with aliases; small now, large after a third module or an outside module | **Approved decision** (2026-12-07) |
| FD-3 | Move the `site` module out of `ground-core` as the SDK's reference implementation (five steps, Pass B §C.3) | (a) in H1; (b) after a second rich module; (c) never | (a) | 1–2 weeks with no user-visible feature; makes the SDK boundary honest and gives blocks a second provider | **Approved decision** (2026-12-07) |
| FD-4 | Control plane as a `ground` instance, host agent, self-service demos (platform spec Phase S items 4–7) | (a) defer until ≥5 paying customers and record the Phase S timebox outcome; (b) build now | (a) | Customer one is onboarded by the founder with scripts; the north-star self-service demo is not the C0 gate | **Approved decision** (2026-12-07) |
| FD-5 | Shared reverse proxy | (a) Caddy with a generated Caddyfile now, on-demand TLS with an `ask` endpoint when domains exceed ~50; (b) Traefik as in the platform spec | (a) | Repository already ships Caddy; no switch cost | **Approved decision** (2026-12-07) |
| FD-6 | Operating model on the shared VPS | (a) systemd template units with `DynamicUser`, `StateDirectory`, `MemoryMax`, `MemoryHigh`, `CPUQuota`, `TasksMax`, shared immutable binary per tag; docker image kept for customer-owned hosts; (b) container per instance as default; (c) multi-tenant process | (a) | One unit file and one script; no registry dependency; isolation by Linux user and cgroup | **Approved decision** (2026-12-07) |
| FD-7 | Initial per-instance limits and host ceiling | `MemoryMax=96M`, `MemoryHigh=64M`, `CPUQuota=50%`, 40 instances per 4-core/8 GB VPS until measured otherwise (Pass B §E.4–E.6) | as stated | Ceiling rises only with the measurement protocol | **Approved decision** (2026-12-07) |
| FD-8 | Backup policy | RPO 1 h vs 24 h; off-host target inside Iran (second host or Arvan object storage); encryption key custody; retention window stated in the privacy notice | RPO 24 h nightly at launch, hourly `VACUUM INTO` when the first customer with daily leads arrives; key held off-host by the founder | Disk for backups × window; a stated retention promise | **Approved in part** (2026-12-07): frequency approved; off-host destination **Unresolved** |
| FD-9 | H0 additions H0-10…H0-16 and moving K5 (proposer ∩ approver) to H1 | accept / reject per item | accept | ≈6 added days before customer one; K5 is moot with one role | **Approved decision** (2026-12-07) |
| FD-10 | Design system: share token structure and primitives across all five surfaces, separate theme manifests; adopt a headless accessible primitive library pending an RTL and Persian-calendar check; Orosi light and dark first | (a) as stated; (b) keep admin and public tokens separate (Round 2 §G); (c) build all primitives | (a) | Reverses Round 2 §G; adds a token generator, a component lab and axe/contrast/screenshot gates | **Approved decision** (2026-12-07) |
| FD-11 | Erasure and retention semantics | baseline approach (allowlisted payloads, no chain rewrite, `lead.erase`, `secure_delete`, WAL truncate); chats 90 d, changesets 365 d, backups 30 d | confirm | Already approved in `REVIEW_ROUND_2.md` §O for the mechanism; the retention numbers remain open (baseline D3) | **Approved decision** (2026-12-07) |
| FD-12 | Brand and documentation | rename Houshkar → Karbaft in the platform spec, ADR 0018/0019 and CLAUDE.md; Ground stays the engine; hostnames `<biz>.karbaft.ir`; marketing site static on `gh-pages` or a Ground instance | rename; static marketing first | Documentation PR by the maintainer | **Approved decision** (2026-12-07) |
| FD-13 | Third-party native modules | first-party only until a second maintainer exists (baseline decision 5) | confirm | Trust tier table in `FINAL_REVIEW.md` A7 holds | **Approved decision** (2026-12-07) |
| FD-14 | Toman vs rial display default per site | decide with the first commerce consumer | storage rials regardless (ADR 0003) | — | **Deferred** (2026-12-07) |
| FD-15 | Secrets at rest / `key_file` | (a) delete `key_file`, document plaintext-on-disk with 0600 and OS protection; (b) implement encryption with a key-management story | (a) now; (b) only with a concrete cloud threat model | Removes a parsed-but-ignored security option | **Approved decision** (2026-12-07) |
| FD-16 | Phase S items moved to W | record formally that SMS-code login, provisioning host agent, demos, Connections + metering, wildcard certificate and smsgate failover moved to Phase W per the spec's own timebox rule | record | Status honesty in `docs/PRIMITIVES.md`, the spec and CLAUDE.md | **Approved decision** (2026-12-07) |

## Unresolved (not decidable from the repository)

- Pricing per instance and per metered service.
- Whether Bale-only notifications are acceptable to the first customers before SMS exists.
- Which local model and machine serve onprem AI during cutoffs.
- Whether the first brochure sites need media uploads (logo, a few images) before a store module; likely yes.
- RTL keyboard behaviour, Persian-calendar support and licence of the candidate primitive library (primary documentation unreachable in the reviewing session).
- Availability of a container registry reachable from Iran (only relevant if containers are chosen in FD-6).

## Founder decisions recorded 2026-12-07

The founder answered each item directly in the maintainer's session on 2026-12-07; this section records those answers verbatim in substance. Where an approval carries a qualification, the qualification governs over the recommendation text in the table.

| # | Decision as approved |
|---|---|
| FD-1 | Approve `ARCHITECTURE_BASELINE.md` as v1.0 with the amendments in `PROPOSED_AMENDMENTS.md`, **plus the two corrections in [`ERRATA.md`](ERRATA.md)** (agent reach is a latent gap closed by H0-1, not a production blocker; the cross-origin check is a hard prerequisite for shared `*.karbaft.ir` hosting) |
| FD-2 | Module-qualified identifiers with short aliases while unambiguous, before `/v1` freezes (H1) |
| FD-3 | Move `site` out of `ground-core` in H1, **after the first paying customer** |
| FD-4 | Defer the control plane, host agent and self-service demos until five paying customers |
| FD-5 | Caddy with a generated Caddyfile; on-demand TLS with `ask` when domains exceed about 50 |
| FD-6 | systemd template units per business instance; the docker image stays for customer-owned hosts |
| FD-7 | `MemoryMax=96M`, `MemoryHigh=64M`, `CPUQuota=50%`; 40 instances per 4-core/8 GB VPS until measured on the target VPS |
| FD-8 | **Nightly** backups at launch (RPO 24 h); hourly `VACUUM INTO` once a customer with daily leads arrives; encryption key held off-host by the founder. **Off-host destination inside Iran: unresolved**; H0-6 builds the backup command with a pluggable target |
| FD-9 | Accept H0-10 to H0-16 in the order of the reviewer's final recommendations (origin check, agent default `Ask`, privacy chain H0-2/3/4, task supervision, backup/restore, password and sessions, `/readyz`, lifecycle scripts, deploy by tag, invariant tests and privacy notice, fixture and hygiene). Security items in H0; operations items (`/readyz`, lifecycle scripts, deploy by tag) may run as a parallel track but are required before the first customer. K5 moves to H1 |
| FD-10 | Shared token structure and primitives with separate theme manifests; headless primitives only after an RTL and Persian-calendar check; Orosi light and dark first. **Build after the first paying customer** |
| FD-11 | Erasure mechanism as already approved; retention: agent chats 90 days, changesets 365 days, backups 30 days |
| FD-12 | Karbaft replaces Houshkar **as the product brand only**; the Houshkar lead-engine name is unchanged; Ground remains the engine name; static marketing site first |
| FD-13 | First-party native modules only until a second maintainer exists |
| FD-14 | Deferred to the first commerce consumer; storage in rials regardless |
| FD-15 | Remove `key_file`; document secrets as plaintext on disk with mode 0600 and OS protection |
| FD-16 | Record formally that Phase S items 4 to 7 moved to Phase W under the spec's timebox rule |

## Later founder decisions

| # | Date | Decision |
|---|---|---|
| FD-12a | 2026-12-07 | **Amends FD-12.** The marketing site `karbaft.ir` runs as a `ground` instance on arvan-box ("customer zero") instead of a static site, so each H0 operations piece is exercised on a real host before a paying customer. Its build carries no lead surface until H0-3 (deploy gate H0-0). Deployment (RFC for #22, preferred options accepted 2026-12-07): a build **without the `leads` module** behind a precise deploy gate; the host's **existing Traefik** (ADR 0020 amended); systemd unit `ground@karbaft` with the ADR 0020 limits; A records for `karbaft.ir` and `www` with the Arvan CDN off, `www` → apex; a clean `dev` commit SHA until deploy by tag (H0-14); manual backups until H0-6 |
| FD-17 | 2026-12-07 | **Every one of our own websites moves to `ground` as a proof consumer, one at a time,** with the architecture unchanged (one instance and one database per site). Order is set by how much of a site's needs paying customers share: **karbaft.ir** first (customer zero), then the H0 privacy chain and backups, then an own site whose gaps are shared customer needs (SEO, sitemap, Open Graph, media, a Markdown importer), then **mbaneshi.ir** once multilingual content (en/fa/ar, hreflang) has its own ADR and spec. Each site runs in shadow at a preview host and is compared URL by URL before its cutover (an `rfc-flow` production deploy). Markdown in git stays each site's source of truth until its cutover. Extends ADR 0018 |
| FD-17a | 2026-12-07 | **Refines FD-17's order** after an inventory of the owner's sites: (1) `karbaft.ir`; (2) **our own** static sites (dideeno, the aiautobiz landing page, iranmaam), site model only; (3) the H0 privacy chain (H0-2…H0-4, H0-8); (4) **client** sites with contact forms, each only with the client's agreement and after H0-3; (5) Phase W capabilities driven by migrating sites (phone OTP, SMS with failover, scheduler, then payment intent and a credit ledger, then blob storage); (6) `mbaneshi.ir` and `farzanica.ir` last (multiple locales, importers, full SEO). Evidence of demand from code outside `ground` does not admit a kernel primitive: "two to enter" counts consumers running on `ground`. Owner alerts stay on Bale (no Telegram adapter: foreign provider). Messengers keep polling for `onprem` and may add webhooks for `cloud`. Moving public sites off the lab host is server migration outside `ground` (ADR 0018), tracked separately |
