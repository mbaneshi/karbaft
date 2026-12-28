# RFC: the foreign lane on foreign-host (aiautobiz): foreign-host as a deploy target, first client in Dubai (driven by #474)

**Status:** approved by the founder on 2026-12-18, together with ADR 0029 (accepted). Nothing is built yet; slice S1 may start. **Decision owner:** the founder. **ADR:** `docs/adr/0029-foreign-lane.md`. **Drives:** #474.

> **Changed since (2026-12-27):** some engine parts are in `dev`: the `lane` setting (`crates/core/src/config.rs`), the host agent's outbound mode (#761 and its siblings), money and payments version 2 (#748). Consent-gated page tags are not built.

> This repository is public. Host-specific details (addresses, firewall rules, ports, users, sudo configuration, the client's identity) are kept in private ops notes and are left out on purpose, as in `2026-12-11-host-agent-wireguard-rfc.md`.

## 1. Verified current state (2026-12-17)

| Fact | Source |
|---|---|
| A host is `karb-ctl` plus one systemd unit and one SQLite database per site, listed in `/etc/karb/instances`, with a reverse proxy in front (Caddy on hosts we provision, Traefik on `host`) | `deploy/README.md` ("karb-ctl: sites on one host"), ADR 0020 |
| The control room reaches a host through `karb-agent`: signed requests (Ed25519), an allow-list of verbs, a sudo wrapper; today only the read verbs `ping`, `status`, `capabilities`. The lifecycle verbs stay off until the founder's go | `deploy/agent.toml.example`, host agent RFC §3 (Q3 to Q5), #206 |
| Tailscale from Iran relays through Warsaw and flaps (measured 2026-12-11). Direct WireGuard between the two Iranian servers works (about 14.5 ms). **A direct link from Iran to a host abroad has never been measured** | host agent RFC §1 |
| `karb-offsite` sends encrypted site copies to a **private Bale group** (an Iranian platform) | `deploy/karb-offsite`, #186 |
| A site's language is configurable: `languages.base` (default `fa`) and extra `enabled` languages, served under `/en`, `/ar` prefixes with hreflang, canonical and sitemap per language. Slices 2a and 2b (translations, pages, block text) are built. **Slice 2c (foreign phone numbers) is not.** Arabic and right-to-left quality for a foreign client is not yet verified | ADR 0028, language-layer design §7 |
| The `shop` module has categories with per-category attribute sets, variants and public pages (ADR 0026). The only payment provider is `zibal`; there is no foreign payment adapter | `crates/modules/shop`, ADR 0026, commerce design §5.6 |
| Providers today: bale, kavenegar, openai_compat, s3, smsgate, zibal. `s3` is an S3-compatible object-store adapter | `crates/providers/*` |
| The first foreign client (a Dubai business) has been **running outside this repository since 2026-12-17**: a Next.js app behind a reverse proxy and Cloudflare on `foreign-host`, one SQLite-like store, about 15 pages in English and Arabic, 14 blog posts, a catalogue of about 115 items, a lead form and admin, consent-gated analytics and ad tags with server-side conversion events, and a dormant online checkout | founder's report and the client's own repository |
| `foreign-host` is a small host (about 2 GiB of RAM, 2 GiB of swap, about 19 GB of disk free). A Next.js app uses 200 to 430 MiB there. KarBaft sites measured 17.5 MB idle each (ADR 0020), so a pilot of one to three sites fits; beyond that the host is a stop-gap, and it is no place to run builds (a Next.js image build used almost all of its memory) | ops notes, ADR 0020 |
| **The CPU has no AVX2 and no BMI2** (an Ivy Bridge Xeon: it has SSE4.2, POPCNT and AVX). A `karb` binary built for `x86-64-v3` or `target-cpu=native` dies there with "illegal instruction". The binary for a foreign host must target generic `x86-64` (v1 or v2) | read-only check of the CPU flags on the host, 2026-12-17 |
| The host has systemd 259 and cgroup v2, so per-site `MemoryMax` limits work as on the Iranian hosts. It has no `karb` user, no `/etc/karb` and no `/var/lib/karb` yet: the layout is created by `karb-ctl provision`, not by hand | ops notes |
| Outbound connections over **IPv4** to the Telegram, Meta (Instagram and WhatsApp), Let's Encrypt, Cloudflare and Stripe-class APIs work. **There is no IPv6 egress** and no public IPv6 address, so every webhook and API call must work over IPv4 | ops notes, checked again on 2026-12-17 |
| Latency from the host to the two Iranian servers over the public Internet, no tunnel, one time of day: about 84 to 87 ms round trip, 0% loss. Throughput is not measured. The WireGuard kernel module is available on the host, but `wg` is not installed and there is no tunnel | ops notes, 2026-12-17 |
| Time sync (chrony) and automatic security updates are healthy on the host | ops notes |

**Not verified:** whether UAE data-protection rules limit keeping a UAE client's personal data on a server in Germany, and what the client's contract says. This RFC does not assess it; see Q4.

## 2. Why this RFC exists

The founder wants the foreign lane to be KarBaft, not a second stack. Three obvious paths each go wrong:

- **Bend the Iran-lane rules for one client.** Quiet exceptions erode the guarantees the Iran lane exists for (cutoffs, filtering).
- **Leave the client on its own stack.** It works today, but it is a customer outside the product, and the foreign lane never gets proven.
- **Rebuild the client's site on KarBaft in one go.** The site is live and earns leads; a rebuild that regresses its search rankings or its ad tracking costs the client more than it proves.

So the questions are how a host abroad is operated, which rules apply there, and how the client moves across without a second rebuild.

## 3. Goals, non-goals, anti-goals

**Goals**
1. A foreign host operated exactly like `host`: agent, narrow wrappers, one SQLite per site, the founder's go for production steps.
2. The first client runs on KarBaft, moved in slices with no loss of search ranking, lead capture or ad attribution.
3. A written lane rule so the Iran lane is untouched.

**Non-goals (this RFC)**
- Building anything. k3s. The foreign messaging relay (its own RFC). Choosing a payment, SMS or AI provider. Selling the foreign lane to more clients.

**Anti-goals** (a failure even if everything ships): Iranian customers' data and a foreign client's data in one database or backup set; the Iran lane depending on a foreign host; an Iran-lane page rendering a third-party script; the client's site losing its search position or its lead flow during the move.

## 4. Decisions

Each question has options, a recommendation (**R**) and the founder's say. Items marked *proposed* were put forward by the drafting session; the founder accepted them with this RFC on 2026-12-18.

**Q1. Shape of the third deploy target.** (a) **R** A `foreign` host in the same model as `host`: `karb-ctl`, systemd units, SQLite per site, Caddy, `karb-agent`. (b) Containers on k3s now: rejected, it adds an orchestrator for one client. (c) One virtual machine per client: rejected, it multiplies hosts to operate.

**Q2. Where the lane rule lives.** (a) **R** ADR 0029, plus one pointer line in `.claude/CLAUDE.md` added by the PR that marks the ADR accepted. (b) Edit the "Iranian providers only" hard constraint now: rejected, the founder said this issue does not change that text.

**Q3. Control channel between the control room (Iran) and a host abroad.** Options: direct WireGuard from the Iranian server; a connection the host opens outward (it reports, and polls for jobs); Tailscale (already installed on the host, but it flaps from Iran); no channel (manual operation only). **R** Do not choose before the measurement the founder approved on 2026-12-17. The first reading is encouraging: about 84 to 87 ms round trip with no loss over the public Internet, one time of day, no tunnel (section 1), but throughput and other times of day are not measured. Design the host to **work without the control room** (it never needs Iran to serve its sites), and accept whichever channel the measurement supports, pull (as in the host agent RFC) or push. The host agent RFC's signing and allow-list rules apply unchanged.

**Q4. Isolation and where a foreign client's data lives.** **R** One database per client; a foreign client's data only on foreign hosts; backup sets never shared with Iranian customers; the control room keeps status only. Export audit, retention and redaction before any AI call follow the existing personal-data rule. **Open and unverified:** the legal position of keeping UAE client data in Germany and the client's contract. The founder or counsel confirms before the client's real data (leads) moves into a KarBaft database.

**Q5. DNS and Cloudflare.** **R** The client's domain stays in the founder's own registrar and Cloudflare account. The agent never touches DNS or Cloudflare. Any DNS change needs the founder's go, as in #474 item 3.

**Q6. Adapters per market.** **R** Follow the 2026-12-17 ports-and-adapters rule: SMS, payments and AI for the UAE come from partners **chosen by what this client's contract demands**, added behind the existing adapter contracts. This RFC names none. The Iran adapters are unchanged. The shop starts with "catalogue and a request form"; online payment waits for a chosen adapter.

**Q7. Third-party tags on the foreign lane.** The first client uses analytics and an ad pixel with server-side conversion events behind a consent banner; the Iran rule forbids foreign scripts. *Proposed:* **R** allow them on foreign-lane sites only, listed in the site's configuration, loaded only after consent, kept outside the 2 KiB first-party decorative script budget (ADR for the UI catalog, FD-27), and absent by default. A test pins that no `iran` site renders one.

**Q8. Language setup for the first client.** *Proposed:* English as the site's base language, Arabic enabled as the second language with right-to-left layout. Slices 2a and 2b give `/en` and `/ar` style prefixes, but English-as-base means the base language has no prefix, whereas the client's live URLs are `/en/...` and `/ar/...`. Keeping those exact URLs (search ranking depends on them) is therefore a **requirement on the language layer**: either a site setting that prefixes the base language too, or permanent redirects with identical canonical and hreflang. Decide in slice 3 with the language-layer owner before any page moves. If keeping the `/en/...` URLs with English as the base needs a change to the language layer, that is a kernel change: it needs the founder's `core-change` label (ADR 0024) and is not assumed here.

**Q9. Offsite backups for foreign sites.** **R** Not the Bale group. An S3-compatible object store abroad through the existing `s3` adapter, encrypted to a key only the operator holds (the same scheme as `karb-offsite`). Provider choice is open. The founder decided on 2026-12-17 to skip backups for the client's current stack for now; this RFC records that KarBaft sites on a foreign host should not go live without a destination.

**Q10. k3s.** Later, as an option. Triggers worth watching: more sites than one host's RAM holds, or a need for high availability. Until then, keep the static binary plus systemd and the existing container image portable.

**Q11. Channels (Telegram, WhatsApp, Instagram).** Out of scope; their own RFC. This RFC only reserves that the relay may run on a foreign host, behind the same signed-agent trust model, with data minimisation and redaction before any AI call.

## 5. Design

```
visitor ─▶ Cloudflare (client's zone, founder's account)
              ▼
      foreign host  ── reverse proxy ──┬─▶ karb@<client>     (one SQLite, lane = foreign)
      (same model as host)             └─▶ (during migration) the old app, by path
              ▲
     karb-agent (signed, allow-listed)   ◀── control room (Iran) when a channel exists (Q3)
```

- **Strangler routing.** While the client moves, the reverse proxy sends each path either to the old app or to the KarBaft instance. A path moves only after it passes the parity checks below.
- **One instance per client.** Name, port and data directory follow `karb-ctl`. The site configuration carries the lane flag, the languages (`base`, `enabled`), the listed third-party tags (Q7) and the provider adapters (Q6).
- **Operation.** Provision, upgrade, backup and rollback use `karb-ctl` through narrow wrappers, never an open shell from the control room.

## 6. Pilot slices

| Slice | What moves | Acceptance, before the next slice |
|---|---|---|
| S0 | Nothing: the client's app runs as it does today | Already true (2026-12-17) |
| S1 | A KarBaft instance on the foreign host, English base and Arabic enabled, a theme in the client's brand, nothing routed to it. The binary is built for generic `x86-64`; outbound adapters are tested over IPv4 only | Instance healthy via `karb-ctl status` and `smoke`; Arabic and right-to-left page rendering reviewed by a native reader; Q4's legal check done |
| S2 | Lead forms and the admin (stage pipeline, export). The client's existing leads are imported once | Form posts create a lead in the KarBaft database; a test lead per form; the import count matches the source |
| S3 | Content pages and the blog (same URLs, titles, hreflang, canonical, structured data) | Per-page parity checklist: status code, title, description, canonical, hreflang, structured data and sitemap entry identical to the live page; Q8 settled |
| S4 | The catalogue (boards and accessories) in the `shop` module with its public pages | Every item reachable at its current URL; product structured data and share images present; the request form works |
| S5 | Consent-gated tags and attribution, then retire the old app | Q7 built and its test passes; conversion events still reach the ad platforms; the old app is switched off only on the founder's go |

Online checkout stays dormant until Q6 names a payment adapter.

## 7. Roles (who does what)

| Role | Holder | May | May not |
|---|---|---|---|
| Approver | the founder | approve this RFC and the ADR; **assign the work**; give the go for DNS, tunnels, agent installs, production steps | |
| Coordinator | the lead session | propose and order the work for the founder to assign, split #474 into issues, keep the order | assign work itself, implement features |
| Single merger and releaser | the release-agent session | merge PRs, tag, own v0.18.9 and timing | design or build |
| Host operator | the session on the foreign host | host facts, read-only monitoring, host tasks from an approved issue | change the host on its own initiative |
| RFC author | the drafting session | write the ADR and RFC locally | push or open a PR before v0.18.9 |
| Builders | one worker per slice | one worktree, one issue, one draft PR | merge |

Only one session touches the foreign host at a time; each change is announced before and confirmed after.

## 8. Risks

| Risk | Mitigation |
|---|---|
| The release binary is built for a newer CPU than the host has and crashes on start | build the foreign-host artifact for generic `x86-64` (v1 or v2), and have `karb-ctl smoke` run it on the host before the symlink moves; the release-agent tests the first foreign binary on the foreign host before any foreign release |
| A webhook or API client assumes IPv6 and fails silently on the host | test every outbound adapter over IPv4 only in S1 |
| A single small host is a single point of failure | per-site backups to a destination abroad before a site goes live (Q9); sites are small (17.5 MB idle) so a rebuild is quick |
| The control channel from Iran does not work | the host works without the control room (Q3); measure first |
| The client's search ranking or ad tracking drops during the move | per-path parity checklist and strangler routing (S3 to S5); the old app stays until the founder's go |
| Arabic and right-to-left quality is below the client's standard | native review in S1; slice 2b only covers visible text so far |
| A third-party script reaches an Iran-lane page | test pinned in S5; scripts are off by default and per-site |
| Client data is subject to rules that forbid keeping it in Germany | Q4 check before real data moves |

## 9. Approaches considered

1. **Leave the client on its own stack.** Rejected: the foreign lane is never proven.
2. **Rebuild on KarBaft at once.** Rejected: the site is live; one regression costs more than the proof is worth.
3. **Move in slices behind the proxy (this RFC).** Chosen.

## 10. Open items for the founder

Done on 2026-12-18: the founder approved this RFC and ADR 0029, and accepted the three proposals (English base with Arabic second, Q8; the foreign-lane tag carve-out, Q7; all five slices planned). Q8's requirement on the language layer (keep the client's `/en/...` and `/ar/...` URLs) stands and is settled in slice 3.

### 10.1 Still gated: approval unlocks nothing on its own

- **Every production step** (deploys, DNS changes, tunnels, agent installs, anything customer-facing) needs the founder's go (FD-50).
- **Slice S1** starts only when the founder says go, and its acceptance includes the legal check (Q4).
- **A backup destination** abroad (Q9) is needed before any KarBaft site on the foreign host goes live; until then it is an accepted gap.
- **The control channel** (Q3) waits for the approved Iran-to-host measurement.
- **No provider is named** (Q6); the UAE adapters are chosen per client demand.
- Approval changes nothing on the foreign host, in DNS or in Cloudflare.

Still open:

1. The legal check on a UAE client's data in Germany (Q4), before real client data moves into a KarBaft database.
2. The backup destination (Q9). The founder skipped backups for the client's current stack on 2026-12-17; this is the one accepted gap on the checklist in section 11.1.
3. After the Iran-to-host measurement, the control channel (Q3).

## 11. Definition of done

Two checklists: when the foreign host counts as in place (like `host`, for sites outside Iran), and when the client's previous app may be retired. A box is ticked only with evidence (a command's output, a test, a screenshot), not by assertion.

### 11.1 The host is in place

- [x] ADR 0029 and this RFC are approved (2026-12-18).
- [ ] `karb-ctl provision`, `upgrade`, `rollback` and `smoke` work on the foreign host, with a binary built for generic `x86-64` (the host's CPU has no AVX2 or BMI2, so a newer build dies with "illegal instruction").
- [ ] `karb-agent` is installed with the read verbs only, and the control room shows the host's sites and their status.
- [ ] The operator needs no broad shell: routine steps go through narrow wrappers, and every production step still needs the founder's go (FD-50).
- [ ] The control channel (Q3) is measured and chosen, and the host keeps serving its sites when the control room cannot reach it.
- [ ] A foreign client's data is in its own database, there is no Iranian customer data on the host (Q4), and every site on it carries the lane flag.
- [ ] A backup destination abroad exists and one restore has been rehearsed (Q9). **Accepted gap until the founder chooses a destination.**
- [ ] An upgrade and a rollback have been rehearsed on a real foreign site.

When the first four boxes are ticked, the host is *ready*. The lane is *proven* only when the next checklist is complete.

### 11.2 The lane is proven

A real foreign business runs on it: the first client's site is served by KarBaft from the foreign host through all five slices (S1 to S5), with **0 differences** against the recorded baseline of its live pages for every path, and its previous app is retired (11.3). This follows KarBaft's own rule that a lane counts as done only when a real business of that kind runs on it.

### 11.3 Retiring the client's previous app

The previous app is switched off only when all of these hold:

- [ ] Slices S1 to S5 are accepted, and the parity comparison against the recorded baseline shows **0 differences** on every recorded page (148 HTML pages when the baseline was taken, 2026-12-17).
- [ ] A test lead from each form reaches KarBaft, and the owner alert reaches a channel that works abroad (not the Bale group).
- [ ] The consent-gated tags are checked in a real browser: analytics and ad conversion events still arrive.
- [ ] Leads created in the previous app since slice S2 are imported once more, so none is lost.
- [ ] The previous app has stayed on standby (not routed, one proxy line from being routed again) for a **watch period of 14 days**. *Proposed; the founder may change it.*
- [ ] The search console shows no new coverage or canonical errors.
- [ ] The founder gives an explicit go.

Order after the go: stop the previous app's container; keep its image and data volume for 30 days; remove its proxy route and its manual deploy scripts; then retire the client's old cloud project after its own hold. Freeing the host's memory (the previous app uses 200 to 440 MiB of a host that has about 2 GiB) is a benefit, not a condition.
