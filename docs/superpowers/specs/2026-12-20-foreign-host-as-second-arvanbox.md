# Spec: the foreign host as a second site `host` (control room provisions, checks and wires domains abroad)

**Status:** draft, for the founder's review and for `lead` to schedule. Nothing here is built. **Decision owner:** the founder. **Builds on:** ADR 0029 (foreign lane), `2026-12-17-foreign-lane-on-ger-rfc.md` (slice S1 done), `2026-12-11-host-agent-wireguard-rfc.md`, ADR 0020.

## 1. Intent

The founder's words (2026-12-20): treat the foreign host as the site `host`. The dashboard sets a client's domain, checks the client's site and provisions sites, the same way it does in Iran, but for the outside-Iran lane (aiautobiz). Then add the foreign adapters, for our own sites and for clients, as was done for Iran.

So the aim is **one control room, two lanes**: an `iran` host and a `foreign` host look the same to the dashboard. A foreign site gets the same dashboard, leads, CRM and domain setup as an Iranian one. Only the host, the DNS provider and the allowed providers differ.

## 2. Goals, non-goals, anti-goals

**Goals**
1. The control room can provision, upgrade, back up, roll back and health-check a site on the foreign host through the signed agent, with no open shell.
2. A site's domain can be set from the dashboard: the dashboard shows the exact record to create, then checks it and obtains the certificate through the host's proxy.
3. Foreign adapters (messaging relay, payment, SMS, AI) plug in behind the existing adapter contracts, allowed on `foreign` sites only.
4. Our own aiautobiz sites and a client's site use the same path.

**Non-goals**
- Choosing a payment or SMS partner (ADR 0029 point 3: per client, per contract).
- Moving the first client's site (slices S2 to S5 of the RFC run on top of this, not inside it).
- Any change to Iran-lane rules.

**Anti-goals** (a failure even if it works)
- The foreign host needing the control room to keep serving its sites.
- A foreign client's data, backups or personal data reaching the Iran lane or the control room beyond status.
- An Iran-lane site loading a foreign script or calling a foreign provider.
- The agent touching DNS or holding a DNS credential.

## 3. Current state (2026-12-20)

- The foreign host runs the Karbaft binary under `karb-ctl`, one systemd unit and one SQLite database per site, a reverse proxy, and a first preview site for the first foreign client. It was installed and refreshed by hand, one operator at a time, with a backup before each refresh.
- The signed `karb-agent` is **not** installed on it. There is no control channel from the control room (RFC Q3 is unmeasured and undecided).
- DNS for `aiautobiz.ir` is hosted at ArvanCloud, with a wildcard record. It is **not** behind Cloudflare. Records are set by hand by the founder. (The RFC's Q5 assumed the client's own zone and Cloudflare; that holds for the first client's real domain, not for `*.aiautobiz.ir`.)
- Today the proxy on the host gets certificates from a Cloudflare-facing setup for the client domain. A direct, non-Cloudflare name needs the proxy to obtain its own certificate.
- Foreign adapters: none exist. Providers today are bale, kavenegar, openai_compat, s3, smsgate and zibal.

## 4. Approaches

1. **Host calls out (recommended).** The agent on the foreign host opens an outbound HTTPS connection to the control room, reports status and polls for signed jobs. No inbound port is needed for control. If Iran cannot be reached, the host keeps serving. Trade-off: jobs are not instant (poll interval), and the control room needs a public endpoint abroad-reachable.
2. **Direct WireGuard from the Iranian server.** Instant and simple to reason about, but depends on the international path staying open and on the first measurement.
3. **Tailscale.** Already installed on the host, but it flaps from Iran. Fine as the operator's own path, not as the product's control channel.
4. **No channel, manual only.** What exists today. Does not scale past the first client.

Recommendation: 1, with 3 kept as the operator's break-glass path. This stays *proposed* until the measurement the founder approved on 2026-12-17 has covered other times of day and throughput (RFC Q3).

## 5. Design

```
control room (Iran) ◀── outbound HTTPS, signed ── karb-agent (foreign host)
   dashboard: sites, domains, health, jobs            allow-listed wrappers only
                                                      karb-ctl · proxy · systemd
foreign host serves its sites with or without the control room
```

- **Site model.** A site record already carries a lane. The host record gains `lane=foreign` and a DNS provider field (`arvan` for aiautobiz names). The dashboard's site screens do not branch on lane.
- **Provision.** One job, `provision-site`, that does what the operator did by hand: create the instance, apply the theme pack, create the admin (the password is generated on the host and never leaves it), start, health-check. Takes a backup first when a site exists.
- **Domain set.** The job `set-domain` adds the proxy block and asks for a certificate. The dashboard first shows the record to create at the DNS provider and polls until it resolves to the host. The agent never edits DNS; for `aiautobiz.ir` the founder creates the record at Arvan, or a later, separately approved Arvan API key does (founder's go).
- **Preview gate.** A new site starts behind a login and a noindex header at the proxy. Opening it publicly is a separate, explicit action.
- **Health.** The dashboard's site check (status codes of listed pages, certificate expiry, journal error count, last backup age) runs through the agent and reports status only, no customer data.
- **Adapters.** Each foreign adapter implements the existing contract, is named in the site configuration, and is refused on an `iran` site by configuration review and by test.
- **Isolation.** One database per client, no backup set shared across lanes, offsite backups for foreign sites never go to the Bale group (RFC Q9).

## 6. Slices (each one issue, one draft PR, founder's go before anything touches the host)

| Slice | What | Acceptance |
|---|---|---|
| G0 | Measure the channel (RFC Q3): more times of day, throughput | A written reading; the founder picks the channel |
| G1 | `karb-agent` on the foreign host with a minimal allow-list (status, health) | Control room shows the host's status; the host serves with the channel cut |
| G2 | `provision-site` and `upgrade-site` jobs, backup first | A throwaway site is created and removed from the dashboard; nothing manual |
| G3 | `set-domain` for an Arvan-hosted name, proxy certificate, preview gate | `<name>.aiautobiz.ir` serves a site behind the gate over a real certificate |
| G4 | Foreign host screens in the dashboard (sites, domains, health) | Same screens as an Iran host, lane shown |
| G5 | First foreign adapter(s) behind the contracts, chosen by the first client's contract | Test pins that no `iran` site can enable one |

## 7. Decisions for the founder

1. Q3 channel: accept "host calls out" as the target, subject to G0? (recommended: yes)
2. Domain records for `aiautobiz.ir`: keep creating them by hand at Arvan for now, or approve an Arvan API key later for G3? (recommended: by hand until G3 is proven)
3. Preview gate: login at the proxy for every new site. (recommended: yes, public opening is a separate step)

## 8. Risks

| Risk | Mitigation |
|---|---|
| The channel is unreliable from Iran | the host never depends on it; jobs are idempotent and polled |
| A mistaken record or proxy block exposes a preview | gate and noindex are on by default at creation |
| The agent's allow-list grows into a shell | every wrapper is named and reviewed; no free-form command job |
| The first adapter choice leaks a foreign dependency into the Iran lane | lane check at configuration load and a pinned test |

## 9. Left to the builder

Job wire format and signing (reuse the host-agent RFC), the poll interval, the exact wrapper names, and the dashboard layout.
