# RFC: private control channel (WireGuard) + host agent, for site status and "create site" (driven by #191, #190)

**Status:** Q1–Q7 decided (§7, FD-38); step 0, the read-only host agent and site status, built in #206; §10 (the first write verb) is still a draft. **Audience:** founder, future operators, security reviewers. **Decision owner:** founder. **Drives:** [#191](https://github.com/mbaneshi/karbaft/issues/191) (host agent, create site) and [#190](https://github.com/mbaneshi/karbaft/issues/190) (site registry + live status). Epic [#189](https://github.com/mbaneshi/karbaft/issues/189).

> **Changed since (2026-12-27):** §10 is approved with changes (FD-48; answers in §10.8), and its verbs `provision`, `job`, `suspend` and `resume` are built (#274).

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

   **Verify:** the dashboard lists `sample-customer-11` and `sample-customer-16` with correct version, readiness and backup ages; stopping a site shows "not ready" within one poll.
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

## §10 — Amendment, DRAFT for the founder's review (2026-12-13): the first write verb, `provision`, and `job`

**Status:** **approved by the founder on 2026-12-14 (FD-48), with the changes in §10.8.** Code (§10.6 step 0) may start; every production step still needs the founder's go. **Decision owner:** the founder. **Drives:** #191, #201 and step 4 of the landing design (`2026-12-11-landing-self-serve-design.md`, §5.3 and §9.3). §7 said the lifecycle verbs need their own approval; this section is that request, for two verbs only.

### 10.1 Verified current state (2026-12-13)

From the code on `dev`. **The hosts were not looked at for this draft:** whether steps 1–3 of §7 (tunnel, agent, control room) are installed, what the inventory holds, and how much disk is free must be checked on the hosts before approval, with the founder's go.

| Fact | Where |
|---|---|
| The agent serves three verbs, all reads, all `GET`: `ping`, `status`, `capabilities` | `crates/agent/src/verbs.rs` |
| The agent's only path to root is `sudo -n /usr/local/sbin/karb-agent-ops status`. The sudoers line names that exact argument; the wrapper accepts exactly one argument, `status`, closes stdin and runs `karb-ctl` under a clean environment | `deploy/karb-agent.sudoers`, `deploy/karb-agent-ops` |
| The agent gives a root operation 20 s; the control room gives the agent 30 s | §9, `crates/agent/src/lib.rs` |
| `karb-ctl provision <site> <binary> [label]` needs the site to be in `/etc/karb/instances` already (`site host port`), refuses a site that is already provisioned, installs the binary, writes the config, units and key directory, starts the unit, waits up to 60 s for readiness, and writes the Traefik route | `deploy/karb-ctl` |
| It does **not** add the inventory line, choose a port, apply a pack, upload media or create the owner's account. Those are still the hand steps of the runbook | `deploy/karb-ctl`, runbook of 2026-12-11 |
| A site name must match `^[a-z0-9][a-z0-9-]*$`. `karb-ctl remove` exists and does not delete a database | `deploy/karb-ctl` |
| `karb pack apply` has `--dry-run` and no way to pass a business name into a pack | `crates/server/src/main.rs` |
| karb has no one-time "set your password" link for an operator account | `crates/core/src/auth.rs`, `crates/server/src/api/` |
| The only pack directory in the repository is `packs/professional` | `packs/` |

### 10.2 Why this needs its own decision

"Create site" turns values typed by a stranger on a public page (a site name, a business name) into work done as root on the host that holds every customer's data. The obvious ways to build it each have a failure that is easy to miss:

- widening the sudoers line to accept arguments lets the agent's user run the wrapper with anything;
- putting a business name on a command line, or into a shell variable that is later expanded, is command injection waiting for the right apostrophe;
- holding the HTTP request open while the site is built runs into the 20 s and 30 s limits and leaves no record when it is cut;
- two requests at once can be given the same port;
- a build that fails half-way leaves a name taken and a unit half-installed.

### 10.3 Open decision points

Each has a recommendation. They are open: say which you disagree with.

**Q8. How does the request reach root?**

| Option | For | Against |
|---|---|---|
| A. Arguments to the wrapper; sudoers names the wrapper with no argument list | The pattern Q4 described | Any argument is allowed by sudo; every check rests on the wrapper's parsing of a command line |
| **B. A spool directory, and a root service that reads it (recommended)** | The agent gets **no new sudo right**: sudoers stays exactly as it is. Nothing a visitor typed is ever on a root command line. The spool is also the record of what was asked | One more unit to install; the root service must treat every file in the spool as hostile |
| C. The request on the wrapper's stdin | No spool | Needs a new sudoers line and a parser for stdin in a root shell script |

With B: the agent writes one small job file to `/var/lib/karb-agent/jobs/`. A systemd path unit owned by root starts a root service, the **job runner**, which checks the file (a regular file, owned by the agent's user, under a size cap, not a link) and its contents, then does the work. The agent never calls `sudo` for a write.

**Q9. What is in a job file, and who reads the free text?**

Recommended: the job file is a few `key=value` lines with a fixed set of keys, each value matched against its own pattern by the runner: `id` (32 hex digits), `verb` (`provision`), `site` (`^[a-z][a-z0-9-]{2,30}$`, not in a root-owned list of reserved names), `pack` (`^[a-z][a-z0-9-]{1,30}$`, and a directory of that name must exist under the root-owned packs directory). An unknown key, a repeated key or a value that does not match refuses the whole job.

The business name and the city are free text in Persian. **The root runner never reads them.** The agent writes them to a second file beside the job, and the runner passes only that file's path, built from the job id, to `karb pack apply --vars <file>`, which runs as the site's own unprivileged user and parses it as data. No shell ever sees the text.

**Q10. How does a long job report back?**

| Option | For | Against |
|---|---|---|
| A. Keep the HTTP request open | Simple | Breaks the 20 s and 30 s limits; nothing is recorded if it is cut |
| **B. `provision` answers at once with a job id; a read verb `job` reports the state (recommended)** | Fits the signed request/response model; the control room's poller already exists | Two verbs instead of one |
| C. The host pulls jobs from the control room | No inbound write | A second direction in the protocol; kept as the fallback |

With B: `POST /v1/provision` returns `202` and the job id. The control room supplies the id, so sending the same request twice gives the same job, not two sites. `GET /v1/job?id=…` returns the runner's state file: `queued`, then one line per finished step (`allocated`, `provisioned`, `pack_applied`, `owner_created`, `ready`), or `failed` with the step's name. The state file holds no personal data.

**Q11. Who chooses the address, the port and the inventory line?**

Recommended: the runner, never the caller. Under a lock on the inventory it refuses a name that is already there, takes the lowest free port in a range fixed in the root-owned `ctl.env`, and appends `site site.<zone> port`, where the zone is also fixed in `ctl.env`. The caller cannot supply a host, a port or a path.

**Q12. Which binary and which pack?**

Recommended: the job never names a file. The binary is the version a root-owned pointer on the host names as "for new sites", set by the operator when a release is installed. The pack is a directory under a root-owned packs directory on the host, put there by the operator.

**Q13. What happens when a step fails?**

Recommended: nothing is deleted and nothing is retried on its own. The runner stops the unit if it was started, writes `failed` and the step, and leaves everything in place. The name stays taken until the operator clears it by hand, following a runbook entry. A new attempt is a new request.

**Q14. What limits live on the host?**

The control room already caps requests (landing design §5.2–§5.3). Recommended, in addition, on the host and in root-owned `ctl.env`, so that a compromised control room cannot fill the server: a maximum number of sites, a minimum of free disk before a job starts, a maximum number of jobs per hour, a cap on the spool's size, and one job at a time.

**Q15. How does the owner get in, and where does the phone number go?**

Recommended: the owner's phone number **does not go to the host**. The runner creates the owner's account with a new one-time setup link (a small engine addition with its own test) and writes the link's token to a result file that only the agent's user can read. The `job` verb returns the token once, over the signed channel, and the file is removed. The control room, which already holds the phone number, sends the link. The token is a credential: it is never logged and never written to the state file.

**Q16. Which verbs does this amendment cover?**

Recommended: only `provision` (a write) and `job` (a read). `suspend` and `resume` (landing design §5.5) are asked for separately when step 5 is planned; `upgrade`, `backup` and `restart` stay as §7 left them.

### 10.4 Already decided, not open here

- No shell, no deletion, no reading of site data, no change to the firewall or to users (§7, Q5).
- Requests are signed, bound to one host, and refused when replayed (§7, §9). A `POST`'s body is covered by the signature.
- Each production step needs the founder's go, with the exact commands shown first.
- In its first version every request waits for the founder's accept, and the founder's own demo is built before the public path is opened (landing design §5.4, §9.3; FD-44).

### 10.5 Prompt for an outside review

```
Context: two Linux servers in one country. Server 1 runs a web "control room". Server 2 hosts many small
customer websites, one systemd unit and one SQLite database each, managed by a root shell script
("ctl"). An unprivileged agent on server 2 answers Ed25519-signed, host-bound HTTP requests from server 1
over WireGuard. Today it only reads status, through one sudo rule that names an exact command line.

We want one write: "create a site" from {site name, pack name, business name, city}. The site name and
the business name are typed by a member of the public. Our preferred design: the agent writes a job file
(key=value lines, each value regex-checked) into a spool directory; a root systemd path unit starts a
root runner that validates the file and its ownership, allocates a port under a lock, appends to the
inventory, runs ctl, and writes a state file the agent can read. Free text goes in a second file that
root never parses; it is handed by path to the site's own unprivileged process. The agent gains no new
sudo right. Nothing is ever deleted; a failed job is left for a person.

Questions:
1. Is a root-watched spool directory a sound privilege boundary here, compared with a sudo rule that
   accepts arguments? What are the classic mistakes (symlink and hardlink races, time-of-check to
   time-of-use, world-writable parents, partial writes) and the checks that close them?
2. Is a systemd path unit reliable for this, or should the runner be a small long-running root service
   with a socket? What happens when files arrive while the runner is busy?
3. Is key=value with one regex per key safer than JSON parsed by jq in a root shell script?
4. What would you add to the host-side limits (site count, free disk, jobs per hour, one at a time)?
5. Returning a one-time setup token through the agent: acceptable, or should the site deliver it itself?

Constraints: one operator, no configuration-management system, Ubuntu LTS, bash for the root side by
choice (short, reviewable), Rust for the agent.
```

### 10.6 Outline, once approved (each step can be checked and undone on its own)

0. **Code (pull requests to `dev`, no production change):** the two verbs and their types; the job runner with a refusal test suite like `deploy/test-agent-ops.sh` (wrong owner, link, oversized file, unknown key, bad name, reserved name, taken name, full host); the path and service units; `pack apply --vars`; the one-time setup link; the control-room commands `site.request` and `site.provision`. **Check:** CI green; every refusal has a test; a job run twice makes one site.
1. **Site host (production, founder's go):** install the runner, the units, the packs directory, the pointer to the binary for new sites, and the limits in `ctl.env`. **Check:** a job file written by hand as the agent's user makes a site on a test name; a job file owned by another user is refused; the agent's sudo rights are unchanged (`sudo -l`). **Undo:** disable the two units.
2. **Agent (production):** the release with the two verbs. **Check:** a signed `provision` from the control room returns a job id and the site answers over HTTPS; an unsigned one gets 401; `capabilities` lists the verbs.
3. **Control room:** the founder's "make demo" first. **Check:** the provisioning time from accept to healthy HTTPS is recorded (the landing design's metric).

### 10.7 How to respond

Answer Q8–Q16 with "agreed" or what to change. If you want the outside review of §10.5 first, say so and paste the answer back; each claim in it is checked against the code and the hosts before it is used. Nothing is built until this section is marked approved.

### 10.8 The founder's answers (2026-12-14, FD-48)

Answered one question at a time. Where an answer differs from §10.3's recommendation, the change is stated.

| Q | Answer |
|---|---|
| Scope | **The agent path now** (not a stop-gap SSH command): the first version already goes through the agent, the spool and the control room, for the founder's own demos first (FD-42, FD-44). |
| Q8 | As recommended: **B, the job-file spool**. The agent gains no sudo right. |
| Q9 | As recommended: fixed `key=value` keys, each matched by its own pattern; free text (business name, city) in a second file root never reads, passed by path to `karb pack apply --vars`. |
| Q10 | As recommended: `provision` answers `202` with the job id; the read verb `job` reports the steps. |
| Q11 | **Changed.** By default the runner chooses the port and address under a lock, as recommended. **Added:** a visitor may ask for a free `<name>.<zone>` subdomain, throttled (Q14). **Added:** a finished site may later move to its own domain; for now that is a ticket handled by a person, later automated through the ArvanCloud DNS API (#196). |
| Q12 | **Changed: both.** By default the host's root-owned "for new sites" pointer picks the binary. **Added:** a request may name a release, but only one from a root-owned list of releases already installed on the host (for example `stable`, `beta`); never a path. The pack is a name that must exist in the root-owned packs directory. |
| Q13 | **Changed: prevent first.** Before touching anything the runner runs a preflight (name free, a port free, pack and binary present, free disk above the minimum, every Q14 limit) and refuses the job up front if any check fails. A failure after preflight (the edge case) is handled as recommended: stop, keep everything, no automatic retry; a person clears it. |
| Q14 | All of: maximum sites and minimum free disk; jobs per hour and one job at a time; a cap on the spool; and a throttle on free subdomains. **Placement:** the free-subdomain throttle counts per phone number, so it lives in the control room (the host never sees phone numbers, Q15); the host additionally caps provision jobs per day. |
| Q15 | As recommended: a one-time setup link; the phone number never reaches the host; the control room sends the link. |
| Q16 | **Changed: `provision`, `job`, `suspend` and `resume`.** Suspend stops the site's unit and serves a "paused" page through its route; resume starts it again. Nothing is deleted. Proposed limit, to be confirmed in review: suspend and resume act only on sites that `provision` created (demos and trials), never on a site provisioned by hand (today: sample-customer-4, sample-customer-3, sample-customer-5 and the others in `/etc/karb/instances`). `upgrade`, `backup` and `restart` stay as §7 left them. |

**Hosts, checked read-only on 2026-12-14 with the founder's go** (`host`, nothing changed): 32 GB of 47 GB free, about 10 GB of memory available, load near 0; nine sites running, all provisioned by hand, ports 18310–18620, each with a daily backup timer; **no `karb-agent` unit and no WireGuard interface**, so §7 steps 1–3 are not installed yet; `/etc/karb/ctl.env` holds one key (`TRAEFIK_DYNAMIC`), so the port range, zone and limits of Q11 and Q14 are new keys; leftovers from the H0 drills (`h0-a`, `h0-b`) and the old `ground` routes remain (#173).

### 10.9 Amendment: the request carries the client's details and a look (2026-12-22)

A demo built from the business name and the city alone still shows the pack's sample phone, address and hours. The request may now also carry what the business shows on its site, and one of the pack's looks. Nothing else in §10 changes: the same verb, the same spool, the same two files, no new channel.

**What is added, all optional**

| Field | Where it travels | Form |
|---|---|---|
| `phone` (public landline), `mobile` (public mobile) | vars file | digits, `+`, `-` and spaces, 4 to 20 characters |
| `address` | vars file | one line, at most 200 characters |
| `map_link` | vars file | an `https://` link with no space, at most 300 characters |
| `instagram` | vars file | the page's name, `@name` or its `instagram.com` address |
| `hours` | vars file | one line, at most 80 characters |
| `tagline` | vars file | one line, at most 100 characters |
| `look` | job file, a line `look=<id>` after `release` | `^[a-z][a-z0-9-]{1,30}$`, never `default` |

The limits are the ones `karb pack apply --vars` already enforces (`VAR_KEYS` in `crates/server/src/pack.rs`); a test keeps the two lists equal. Every value is still one line with no control character, and the vars file still fits in 2048 bytes: a request whose file would be larger is refused whole, never cut.

**The owner's mobile is not one of them.** In the control room the request keeps `phone` for the owner's own mobile, which receives the setup link and never reaches a host (Q15). The public numbers are separate fields there, `public_phone` and `public_mobile`, with their own labels on the form; only those two are written to the vars file, under the pack's keys `phone` and `mobile`.

**Q9 still holds.** The details are free text, so they go in the vars file root never reads. The look is an id from a fixed pattern, so it goes in the job file like the pack and the release.

**The look is checked before anything is built**, in two places:

1. The control room refuses a look the chosen pack does not offer when the request is made, with a message on the form. It knows the looks of the packs in this repository from a table a test keeps equal to `packs/`.
2. The runner's preflight asks the host's own copy of the pack, with the release that will apply it: `karb-ctl pack-looks <binary> <pack>` runs `karb pack directions` as a throwaway user with no site. A look the pack does not have, or a pack whose looks cannot be read, refuses the job at `preflight`, before a name or a port is taken.

`karb-ctl pack-apply <site> <pack> [vars-file|-] [look]` then passes the look to `karb pack apply --direction`.

**Versions that differ.** Every new field has a default, so each pair still understands the other:

| Control room | Agent and runner | What happens |
|---|---|---|
| new | new | details and look applied |
| old | new | the request has neither; the site is built as before |
| new | old agent | the agent ignores what it does not know; the site is built without the details and in the pack's default look |
| new | new agent, old runner | a job with a look is refused at `preflight` (the old runner does not know the line); a job without one runs, and details fail at `pack_applied` only if the site's release is older than the packs' seven detail keys |

The `provision` verb reports version 2 in the agent's capabilities, so the difference is visible.

**Installing it** means a new agent and a new runner and `karb-ctl` on the host, which is a production step and needs the founder's go (§10.6).


### 10.10 Amendment: sample data and the business's two colours (2026-12-22)

The provision request may also carry `sample_data`, `primary_color` and `accent_color`, all optional. The job file may end with `sample=1`, `primary=rrggbb` and `accent=rrggbb`, in that order, after `release` and `look`; colours are six lower-case hex digits, so the job file's narrow set of bytes does not change. `karb-ctl` passes them as `--demo`, `--primary` and `--accent`, and skips what the site's release does not have. An old runner refuses a job that carries any of these lines at `preflight`. Installing it is the same production step as §10.9.
