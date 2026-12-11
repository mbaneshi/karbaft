# RFC: private control channel (WireGuard) + host agent, for site status and "create site" (driven by #191, #190)

**Status:** open for input (PR review is the discussion; comment per question Q1–Q7). **Audience:** founder, future operators, security reviewers. **Decision owner:** founder. **Drives:** [#191](https://github.com/mbaneshi/karbaft/issues/191) (host agent, create site) and [#190](https://github.com/mbaneshi/karbaft/issues/190) (site registry + live status). Epic [#189](https://github.com/mbaneshi/karbaft/issues/189).

> Host-specific details (exact firewall rules, sudo configuration, listening ports) are verified but kept in private ops notes, not here: this repository is public.

## §1 — Verified current state (2026-12-11)

**Topology (FD-24 three boxes):** the **control room** (karbaft.ir, itself a karb site) runs on one Iranian server. Customer sites run on a second Iranian server (the **site host**), one `karb@<site>` systemd unit per site, managed by `deploy/karb-ctl` (run as root). Two customer sites exist there today, at preview addresses.

| Fact | How verified |
|---|---|
| The two servers reach each other directly: ~14.5 ms, 0% loss, TCP reachable | `ping`, `nc` from each side |
| Tailscale between our machines does **not** connect directly from Iran: traffic goes through Tailscale's DERP relay in Warsaw (~196 ms), the node flaps "offline", and two SSH/scp sessions timed out on 2026-12-11 | `tailscale status`, `tailscale ping` → `via DERP(waw)`, "direct connection not established" |
| Both kernels ship the WireGuard module; `wireguard-tools` is not installed on either | `modinfo wireguard`, `dpkg -l` |
| Both hosts run a host firewall, default deny inbound; only SSH/HTTP/HTTPS are open; no UDP service listens | `ufw status`, `ss -lun` |
| Site status exists only as local commands: `karb-ctl status` (per host: version, ready, newest backup) and `karb status` (per site: outbox, providers, backup age). There is **no** network API for it | `deploy/karb-ctl`, `crates/server/src/status.rs` |
| `/readyz` is loopback-only by design (404 through a proxy) | `crates/server/src/health.rs` (D2) |
| A narrow machine-credential pattern already exists: the Bale hub's bearer token is stored hashed, authorises exactly one route, and every failure is a bare 401 | `crates/server/src/api/bot.rs` |
| Root on the control-room server already goes through a narrow wrapper (OPS-1: one NOPASSWD command, everything else needs the founder's password) | `deploy/karbaft-ops`, `deploy/SUDOERS-PROPOSAL.md` |
| Cross-server trust already in use: a forced-command SSH key pulls control-room backups to the site host | OPS-1 install record |
| Off-site backup copies of customer sites go to a private Bale group, encrypted to a key held only by the operator | `deploy/karb-offsite` (#186) |

Today a site is created by a person with root SSH running, in order: `karb-ctl provision`, `user add`, a media upload over the site API, `pack apply`, a restart, and API fix-ups (runbook from 2026-12-11). Nothing in the control room knows the sites exist.

## §2 — Why this RFC exists

The roadmap (#189) wants the control room to see every site (#190), then to create sites itself (#191), then to let strangers sign up (#195). The obvious paths are each wrong in a different way:

- **Keep using root SSH from a laptop.** It doesn't scale, it can't be audited per action, and the next step (self-serve) would mean the web app holding a root SSH key.
- **A public status endpoint on every site.** It adds an internet-facing surface and one secret per customer site, growing with every customer.
- **Put both servers on our tailnet (founder's first idea).** The idea of a private network is right, but Tailscale from Iran relays through Warsaw: the control path would leave the country, depend on a foreign relay that can be filtered, and break the "critical path stays Iranian" rule (FD-21). It also measured as unreliable.

So the open question isn't *whether* to have a private channel and an agent, but **which channel, which trust model, and which command set**, chosen before any of it touches production.

## §3 — Open decision points

### Q1 — The private channel

| Option | For | Against |
|---|---|---|
| **A. Direct WireGuard tunnel between the two servers** (preferred) | No third party; stays inside Iran; in-kernel; tiny config; ~14 ms | We manage keys and the peer list ourselves; one more UDP port per host (restricted to the peer's IP) |
| B. Tailscale (current tailnet) | Already installed on the site host; ACLs | Relays via Warsaw from Iran (measured); foreign coordination service in the control path |
| C. Headscale (self-hosted Tailscale coordinator) + direct WireGuard | Tailscale ergonomics, no foreign coordinator | A whole service to run for two hosts; NAT traversal not needed here |
| D. No tunnel: agent on public HTTPS with mutual TLS | No extra network layer | Agent is internet-reachable; mTLS client-cert handling in the control room; larger exposure |

### Q2 — Direction

| Option | For | Against |
|---|---|---|
| **A. Pull: the control room calls the agent** (preferred, founder's "do it by API") | One API for status and actions; the control room decides when | The control room must reach every host |
| B. Push: each host reports to the control room | The host needs no listener | Actions still need a pull path, so you end up with both |
| C. Pull, plus a missing-report alarm in the control room | Silence (host down, tunnel down) becomes an alert | Small extra state |

Proposal: **A with C's alarm**. The control room polls every 5 minutes; a host unreachable for 15 minutes raises an alert to the operators' Bale group.

### Q3 — Authentication on top of the tunnel (defence in depth)

| Option | For | Against |
|---|---|---|
| A. Bearer token (hashed at the agent, like the bot token) | Precedent in the codebase; simple | A token stolen from the control room works until rotated; no replay protection |
| **B. Every request signed by the control room (Ed25519) over method, path, body hash, timestamp and a nonce; the agent holds only the public key** (preferred) | A compromised site host can't forge commands to other hosts; replay is blocked (±60 s window plus a nonce cache); no shared secret on the host | Slightly more code on both sides |
| C. Mutual TLS inside the tunnel | Standard | Certificate lifecycle for two machines is heavier than B, and the tunnel already gives transport encryption |

### Q4 — What the agent may do (privilege)

| Option | For | Against |
|---|---|---|
| A. Agent runs as root | Simplest | One bug = root on the host |
| **B. Agent runs as an unprivileged user; it may run only `karb-ctl <allow-listed subcommand>` through sudo, with validated arguments (the OPS-1 pattern)** (preferred) | The blast radius is the allow-list; sudo logs every call | Each new command means a sudoers change, which is reviewed |
| C. Agent only triggers pre-defined systemd units | Very narrow | Arguments (site name, pack) are awkward to pass safely |

### Q5 — The command set, in stages

- **v1 (this RFC, for #190): read only.** `status` (all sites: version, ready, newest backup age, newest off-site copy age, disk free) and `ping`. No personal data, ever.
- **v2 (separate approval, for #191): lifecycle.** `provision` (from a site spec, #201), `apply-pack`, `upgrade`, `backup`, `restart`. Each job is idempotent (a job id), audited on both sides, and reports each step.
- **Never:** delete a database, run an arbitrary command, read site data, touch the host firewall or users.

### Q6 — Implementation

| Option | For | Against |
|---|---|---|
| **A. `karb-agent`: a small Rust binary in this workspace, released with karb** (preferred) | Same tests, same release and hash checks, same review | More code than a script |
| B. A shell script behind `socat`/`systemd-socket` | Fast to write | Signature checks and argument validation in shell are a footgun |

### Q7 — Where status lands in the control room

A `customer_site` record (CRM module, linked to `crm_business`) plus a poller task in the control room that stores the latest report per host and site, shown as a list in the dashboard. Open: whether the poller lives in the karb server (feature-gated to the control-room role) or in a separate small service next to it.

## §4 — Already decided (not open here)

- The control room talks to customer sites only through APIs; customer data never leaves the customer's database (FD-24). Status carries no personal data.
- The critical path stays on Iranian infrastructure (FD-21).
- Nothing in this design deletes a database.
- Root changes on the control-room server need the founder's password (OPS-1); this RFC adds one allow-listed path, it does not widen sudo.
- Payments stay off (#175); self-serve sign-up (#195) is out of scope until v1 and v2 are running.

## §5 — Best-practice prompt (for external review)

```
Context: Two Linux servers (Ubuntu 24.04 and 26.04) in the same country, ~14 ms apart, each with a public IPv4 and a default-deny host firewall. Server 1 runs a web "control room" (a Rust/axum app). Server 2 hosts many small customer websites, each a systemd service managed by a root-only lifecycle script (provision, upgrade, backup, restore). Today an operator SSHes in as root to run that script. We want the control room to (v1) read the status of every site and (v2) create/upgrade sites, without making anything new reachable from the internet. A hosted mesh VPN relays through another country from here, so we prefer not to depend on it.

Preferred direction: a direct WireGuard tunnel between the two servers (UDP port open only to the peer's IP); a small agent on server 2 that listens only on the tunnel address; every request signed by the control room with Ed25519 (method, path, body hash, timestamp, nonce), the agent holding only the public key; the agent runs unprivileged and may only invoke allow-listed subcommands of the lifecycle script via sudo with validated arguments; v1 read-only.

Questions:
1. Is a direct WireGuard tunnel plus a signed-request agent a sound design here, or is mutual TLS without a tunnel (or something else) better for a 2-to-10-host fleet run by one person?
2. Request signing vs bearer token vs mTLS inside the tunnel: which, and what replay protection is enough?
3. Agent privilege: unprivileged + sudo allow-list vs root vs systemd-unit triggers. What are the pitfalls of each (argument injection, sudoers wildcards)?
4. Pull (control room polls agents) vs push (agents report) for status and for commands.
5. Key management for a tiny team: WireGuard keys and the signing key: where they live, how to rotate, what to do if the control room is compromised.
6. Anything about Docker + ufw + WireGuard on the same host that could expose the agent port publicly by accident?

Constraints: one operator, two hosts now, maybe ten next year; Iranian providers only on the critical path; no foreign relay; open-source codebase (public); every root action must be auditable.
```

## §6 — How to respond

- Approve the PR that adds this file if the preferred options (Q1 A, Q2 A+C, Q3 B, Q4 B, Q5 staged, Q6 A) look right.
- Comment per question (Q1–Q7) on the PR, or on #191, to disagree, with the reason.
- External review answers go in a comment on #191. Every factual claim in them is checked live before it is used. The synthesis is appended to this file as §7.

## §7 — Synthesis (2026-12-11)

The founder chose to skip the external review. The load-bearing claims were checked against the code and the hosts instead:
- Ed25519 is available through `ring` 0.17, already in `Cargo.lock`. No new crypto dependency.
- `reqwest` and `axum` are already present for the client and the agent.
- Both kernels ship WireGuard.
- The direct path between the hosts was measured (above).
- `deploy/SUDOERS-PROPOSAL.md` records that a sudoers entry with no argument list allows any arguments. So the privilege boundary is a validating root wrapper, not sudoers patterns.

### Resolved questions

| Q | Resolution | Why |
|---|---|---|
| Q1 channel | **A: direct WireGuard**, `wg0`, a private /24 per fleet, one UDP port per host allowed **only from the peer's public IP** | Inside Iran, no third party, measured ~14 ms. Tailscale relays abroad (measured) |
| Q2 direction | **A + C: the control room pulls**; a host silent for 15 min raises an operator alert | One API for status and actions; silence is visible |
| Q3 auth | **B: Ed25519-signed requests** over `method`, `path`, `sha256(body)`, `timestamp`, `nonce`; ±60 s window; nonce cache for 120 s; the agent holds only the control room's public key (a list, for rotation) | No shared secret on the host; replay blocked; a compromised site host can't forge commands |
| Q4 privilege | **B, amended:** `karb-agent` runs as its own unprivileged user. Its only sudo right is one root-owned wrapper, `karb-agent-ops`, with a fixed verb set. The wrapper validates every argument itself (site name `^[a-z0-9-]+$` and listed in `instances`; versions and paths from fixed directories) and runs `karb-ctl`. sudoers names the wrapper and nothing else | The OPS-1 pattern, already reviewed; avoids sudoers argument patterns |
| Q5 commands | **v1: `ping`, `status`** (read only, no personal data). v2 (`provision`, `apply-pack`, `upgrade`, `backup`, `restart`) needs a separate founder approval. **Never** delete, shell, read site data, or touch the firewall or users | Staged exposure |
| Q6 implementation | **A: `karb-agent`** binary in this workspace, released and hash-checked like `karb` | Tests, review, one release flow |
| Q7 where status lands | A new **`fleet` module** (`crates/modules/fleet`, like `crm`): a `customer_site` entity linked to `crm_business`, plus a supervised poller task that runs **only** when the site config has a `[control_room]` section (karbaft.ir alone). Dashboard: «سایت‌های مشتری», a list with status | Reuses the entity, dashboard and supervision machinery; other sites carry no poller |

### Key handling

- **WireGuard private keys** are generated on each host and never leave it; only public keys are exchanged.
- **The control-room signing key** lives in the site's root-only credential directory (`/etc/karb/<site>.d/`, loaded through systemd `LoadCredential`, like provider keys). It's never in the repo, the event log or a backup export.
- **The agent's trust list** is `/etc/karb-agent/control.pub` (one or more public keys).
- **Rotation:** add the new public key to the agent → switch the control room → remove the old key. WireGuard keys rotate the same way: add the new peer, switch, remove the old.
- **If the control room is compromised:** with v1 the attacker gains only status reads. With v2 they gain the allow-listed lifecycle verbs, never deletion. Response: remove its key from the agent's list and its peer from `wg0`.

### Fallback

If the site host's provider firewall drops inbound UDP on the chosen port, try one alternative port. If UDP is blocked outright, carry the same agent API over an SSH local forward with a forced-command key: the existing cross-server pattern, slower to set up but proven. Signed requests make the transport interchangeable.

### Implementation outline (each step independently verifiable and reversible)

0. **Code (PRs to `dev`, no production change):**
   - `karb-agent`: the signed-request verifier with a test vector, the `ping` and `status` handlers, and the wrapper call;
   - `karb-agent-ops`, the root wrapper, with an argument-validation test suite like `deploy/test-ops.sh`;
   - systemd unit, sudoers line;
   - the `fleet` module: entity, poller with fake-agent tests, dashboard list.

   **Verify:** CI green; the agent refuses an unsigned, stale, replayed or wrongly signed request (tests).
1. **Tunnel (production, founder approval; root on the control-room server needs the founder's password):**
   - install `wireguard-tools` on both hosts;
   - create the keys and `wg0` on each;
   - add a ufw rule allowing UDP from the peer's IP only.

   **Verify:** `wg show` gives a recent handshake; ping over the tunnel works both ways; the UDP port is unreachable from a third machine.
   **Rollback:** `wg-quick down wg0`, remove the ufw rule.
2. **Agent (production, site host):**
   - create the `karb-agent` user;
   - install the wrapper, sudoers and unit;
   - bind to the tunnel address only;
   - add a ufw rule allowing the agent port **from the control room's tunnel address on `wg0` only**.

   **Verify:** a signed `ping` over the tunnel → 200; an unsigned one → 401; the port is closed on the public IP (checked from a third machine).
   **Rollback:** stop and disable the unit.
3. **Control room (release + config):**
   - a release with the `fleet` module;
   - `[control_room]` config holding the agent endpoint, with the signing key in the credential directory.

   **Verify:** the dashboard lists `rayangeo` and `maedemidwife` with correct version, readiness and backup ages; stopping a site shows "not ready" within one poll.
4. **Alarm:**
   - a host silent for 15 min sends a message to the operators' Bale chat;
   - a site not ready for 2 polls does the same.

   **Verify:** stop the agent and the alert arrives; start it and recovery is noted.

**Approval asked:** this synthesis (Q1–Q7, the key handling) plus doing step 0 now. Steps 1–3 each get their own "go" at the time, with the exact commands shown first.

## §8 — Design qualities: portability, extensibility, maintainability, flexibility (founder, 2026-12-11)

These amend §7. Where they conflict, §8 wins.

### The shape that delivers all four: three layers, each replaceable

```
 ┌─ control room (fleet module) ────────────┐        ┌─ host (karb-agent) ──────────────────┐
 │ registry · poller · jobs · dashboard     │        │ verb registry → karb-agent-ops → karb-ctl
 └───────────────┬──────────────────────────┘        └───────────────┬──────────────────────┘
                 │   1. MESSAGES: karb-fleet-proto (shared crate)    │
                 │      typed requests/replies, versioned, signed    │
                 │   2. TRANSPORT: pluggable                         │
                 │      wireguard+http (default) · ssh-forward ·     │
                 │      https+mtls · agent-dial-out (NAT'd hosts)    │
                 │   3. PRIVILEGE: per-verb, enforced on the host    │
                 └───────────────────────────────────────────────────┘
```

### Portability

- **On-prem hosts behind NAT are first-class.** The protocol has two connection modes over the same signed envelope:
  - `listen`: the agent serves and the control room calls. For servers with a reachable address, like today's site host.
  - `dial-out`: the agent opens an outbound connection to the control room and receives requests over it (a long-poll or WebSocket). For a mini PC in a business, behind its router.

  v1 implements `listen`. The envelope, the IDs and the auth are designed so `dial-out` adds a transport, not a protocol change. (FD: every feature works in both deploy targets.)
- **Nothing host- or provider-specific in the agent.** No Arvan, Traefik or Docker assumptions. It knows only `karb-ctl`, systemd and its own config. Host specifics (proxy, firewall) stay in `karb-ctl`'s `ctl.env` and the ops docs.
- **One static binary, like `karb`:** musl, x86_64 and aarch64, no runtime dependencies. Any Linux with systemd ≥ 247.
- **The transport is configuration, not code paths in handlers:** `transport = "wireguard-http" | "ssh-forward" | "https-mtls" | "dial-out"`. The WireGuard tunnel itself stays outside the agent, so swapping it doesn't touch the agent.

### Extensibility

- **A verb registry, not a growing `match`.** Each verb is one entry:
  - name and version,
  - argument schema (serde + JSON Schema),
  - side-effect class (`read`, `lifecycle`; `destructive` doesn't exist),
  - required privilege,
  - handler.

  Adding a verb = one registry entry + one wrapper case + tests. The control room's job runner is the same for every verb.
- **Capability discovery:** `GET /v1/capabilities` returns the agent's version, its verbs with their versions, and its enabled transports. The control room enables UI and jobs from that answer, so a new agent and an old control room (or the reverse) degrade gracefully instead of failing.
- **One generic job model:** `job_id` (idempotency key), verb, args, steps with status, result, audit. v2 lifecycle verbs, and later host types (a backup host, a local-inference host, an on-prem mini PC), plug into the same model.
- **Events, later:** an agent can push typed events (a backup finished, a site stopped) over the same envelope, without a new channel.

### Maintainability

- **One source of truth for the wire:** the `karb-fleet-proto` crate holds the message types, the signing and verification, the canonical serialisation, and **fixed test vectors**. Both the agent and the control room depend on it, so they can't drift.
- **The privilege boundary stays small and dumb:** `karb-agent-ops` is a short root wrapper with a verb `case` and argument validation, plus its own test suite (like `deploy/test-ops.sh`). All logic lives in Rust, unprivileged.
- **Compatibility policy:**
  - The API is versioned in the path (`/v1`).
  - The control room supports agent versions N and N-1.
  - Verbs carry their own version.
  - Breaking changes come as a new verb version, never an in-place change.
- **Operable by one person:**
  - `karb-agent --self-test`: config, keys, wrapper, `karb-ctl` reachability;
  - `karb-agent --version` and the version in `status`;
  - structured JSON logs;
  - every job recorded on both sides with the same `job_id`.

  Docs and runbook land in the same PRs as the code (`deploy/README.md`).
- **Declarative host config** (`/etc/karb-agent/agent.toml`: transport, listen address, trusted keys, allowed verbs). No hidden state; a host can be rebuilt from its config plus the inventory.

### Flexibility

- **Per-host policy:** `allowed_verbs` in the agent config. A host can be read-only (for example a customer's on-prem box where only the owner may change things) even when the control room could ask for more.
- **Several trusted keys:** the trust list holds several control-room public keys, which covers rotation, a second operator, and moving the control room.
- **Fleet storage behind a trait in the control room:** SQLite now (the karbaft.ir site), with room to move the control room to its own service and the central Postgres (FD-24) later, without touching the agent or the protocol.
- **Pull or dial-out per host,** chosen in the inventory, not in code.

### Amended step 0 (code)

1. `karb-fleet-proto`: types, signing, canonical serialisation, test vectors, capability types.
2. `karb-agent`:
   - the `listen` transport (HTTP bound to a configured address),
   - verb registry with `ping`, `status`, `capabilities`,
   - `--self-test`,
   - `agent.toml`.
3. `karb-agent-ops` + test suite; systemd unit; sudoers line.
4. `fleet` module: `customer_site` entity, poller over a `Transport` trait (WireGuard-HTTP first, a fake for tests), storage behind a trait, dashboard list.
5. Docs: deploy README section; the runbook gets "register a host".

`dial-out`, `ssh-forward` and `https-mtls` are later transports: designed now, built when a host needs them (the first on-prem customer for `dial-out`).

## §9 — Amendments from the step-0 final review (2026-12-11)

Made before any agent was deployed, so no compatibility cost:
- **The signed string is host-bound and signs the logical path:** `KARB-FLEET-V1\n{host_id}\n{METHOD}\n{path_and_query}\n{hex(sha256(body))}\n{timestamp}\n{nonce}`. The control room signs with the configured host id; the agent verifies with its own `host_id`. A request captured for one host is refused by every other host. A host `base_url` must have path `/` (no prefix, query or fragment).
- **`disk_free_bytes` is `Option<u64>`:** `None` means unknown (the disk check failed); a real `0` means full.
- **Transport name:** `http` everywhere (WireGuard stays outside the agent).
- **Timeouts:** the control room's transport timeout (30 s) is longer than the agent's ops timeout (20 s), so a slow `karb-ctl` is not misread as an unreachable host.
- **The fleet page and `/v1/fleet/status` exist only on the control room** (`[control_room]` configured). Elsewhere the API answers 404 and the menu hides the entry.
- **The offsite status file is world-readable** (`0644`, names and hashes only), so the unprivileged agent can report it.
