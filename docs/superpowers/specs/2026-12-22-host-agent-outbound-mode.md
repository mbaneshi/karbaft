# Spec: the host agent's outbound mode (a foreign host calls the control room, and takes its jobs from the answer)

**Status:** accepted by the founder on 2026-12-22 (answers in section 7). Slices O1 to O3 are open as pull requests; nothing is installed on a host yet. **Decision owner:** the founder. **Related:** `2026-12-20-foreign-host-as-second-arvanbox.md` (slices G0 to G5, decision "the host calls out, subject to measurement"), `2026-12-17-foreign-lane-on-ger-rfc.md` (Q3, the control channel), `2026-12-11-host-agent-wireguard-rfc.md` (the agent and its signed verbs), `2026-12-20-edge-contract-and-security-baseline.md` (inbound requests), ADR 0029 (foreign lane), ADR 0020 (host agent and `karb-ctl`).

> **Changed since (2026-12-27):** slices O1 to O3 are merged into `dev` (`crates/fleet-proto`, `crates/agent`, and the check-in route in #761). This note says nothing about any host.

## 1. Intent

The founder (2026-12-22): wire the foreign host to the control room the way an Iranian host is wired, so the dashboard can see it, check it and, later, provision sites on it.

Today's `karb-agent` is a server. It binds a private tunnel address and the control room polls it. That works between two Iranian servers over WireGuard. For a host abroad it asks for two things nobody has proven: a UDP path from Iran to the host (never measured), and a public UDP port on a host that otherwise exposes only what its sites need.

The second arvan-box spec chose "the host calls out". The first readings (spec's G0, 2026-12-22) support it: HTTPS from the foreign host to the control room is steady (about 86 ms, no loss, TLS fine). The agent has no such mode. This spec adds one, reusing everything the agent already guarantees.

## 2. Goals, non-goals, anti-goals

**Goals**
- A foreign host reports its status to the control room, and receives jobs in the reply, over HTTPS it opens itself. No inbound port, no tunnel.
- Exactly the trust model of the existing agent: Ed25519 signatures, an allow-list of verbs, the same spool and sudo wrapper, the same answers.
- The host keeps serving its sites when the control room cannot be reached. A missing control room only means "no new jobs".
- The control room's dashboard treats the host like any other: same screens, a "last heard from" time instead of "last polled".

**Non-goals**
- Replacing the WireGuard transport. It stays, for hosts where it works (arvan-box).
- New verbs. Outbound mode carries the verbs that exist; lifecycle verbs stay off until the founder's go (slice G2).
- Any customer data in the control room beyond status (ADR 0029, point 5).

**Anti-goals**
- The agent accepting a command that the control room did not sign, or one that is old or repeated.
- A network call from the control room into the foreign host.
- The host's private key leaving the host.

## 3. Scope and starting point

- The agent verifies signed inbound requests (headers `x-karb-key-id`, `-timestamp`, `-nonce`, `-signature`; ±60 s window; nonce replay cache; 64 KiB body cap; bare 401 on any failure) and serves `ping`, `status`, `capabilities`, `job`, plus `provision`, `suspend`, `resume` that only write a job file to a spool.
- The control room has a `Transport` trait with one implementation (plain HTTP over the private tunnel), a poller that stores each host's status or the error kind, and a job follower.
- There is no outbound mode in the agent and no check-in endpoint on the control room.

## 4. Approaches

| | What | Trade-off |
|---|---|---|
| **A. Check-in with signed commands in the reply** (recommended) | Every 30 to 60 s the agent sends its status, signed with the host's own key. The reply lists pending commands, each signed by the control room with an expiry. | Both directions signed, nothing relies on TLS alone. New code in the agent, `fleet-proto` and the control room. |
| B. Reverse tunnel (the host opens a WireGuard or SSH tunnel outward, the control room polls through it) | The existing server-style agent, unchanged. | Needs an outbound UDP or SSH path that works from abroad into Iran; a long-lived tunnel to supervise; one more thing to harden. |
| C. Long-lived WebSocket or HTTP/2 stream | Lowest latency for jobs. | A stateful connection through filtering and idle timeouts; harder to test and to bound. |

Recommendation: **A**, with an optional "hold the reply up to 25 s while waiting for a command" so jobs start quickly without a persistent stream.

## 5. Design

```
foreign host                                   control room
karb-agent (outbound mode)  ── HTTPS POST ──▶  /v1/fleet/checkin
  signs the report with the                    verifies host signature, stores status,
  HOST key                                     replies with pending commands
                           ◀── commands ─────  each signed by the CONTROL ROOM key,
                                               with id, host id, verb, body, expires_at
  verifies, runs through the existing verbs,
  returns results in the next check-in
```

**Check-in (host to control room).** `POST /v1/fleet/checkin`, body at most 64 KiB: the same `StatusReport` the `status` verb returns, the host's clock reading, the results of finished commands (id, state, the same job answers the `job` verb gives), and the agent version. Signed with the existing header scheme and the host's key; the string to sign names the control room as audience instead of a host id, so a signed check-in cannot be replayed against an agent. The control room applies the usual order: body cap, header parse, timestamp window, signature against the registered key for that key id, nonce cache, then the work. Any failure is a bare 401 with no body.

**Commands (control room to host), in the reply.** A command carries: a unique id, the host id, the verb, its body, `issued_at` and `expires_at` (at most 10 minutes later), and a signature by the control room's key over all of them. The agent verifies the signature, the host id, the expiry, and that the id has not been seen; it keeps the seen ids on disk so a restart does not reopen a replay. A command that fails any check is dropped and reported as refused, never run. The reply is also bounded (at most 16 commands, 64 KiB).

**Execution.** A verified command is handed to the same handler the inbound request would reach: the allow-list in `agent.toml` decides, `provision`, `suspend` and `resume` write to the spool, reads answer in place. Outbound mode adds no verb and no privilege. Unknown or disallowed verbs are refused exactly as today.

**Keys.** The host generates its own key pair on first start of the outbound mode and prints the public key once; the private key stays on the host with the same file rules as the agent's other secrets. The founder registers the public key in the control room (a settings entry, like the existing host entries). The agent is configured with the control room's public key, as today, and the check-in address. Revoking a host is removing its public key from the control room, and the agent's next check-in is refused.

**Rhythm and failure.** Check-in every 30 to 60 s with jitter. On any failure: exponential backoff up to 5 minutes, then steady. The agent reports clock skew it sees against the reply's date; the control room flags a host whose clock differs by more than the window. IPv4 only (the foreign host has no IPv6 egress). The agent never blocks the host's sites: it runs as its own unit, and a crash or a long outage changes nothing a visitor can see.

**Control room side.** A second `Transport` kind, `outbound`, whose "poll" is reading what the last check-in stored; `last_seen` replaces `last_polled`. The silent-host alert (a host not heard from for 15 minutes) gets its first real input from this. The existing job follower reads results from check-ins instead of asking. The new endpoint follows the edge contract: a body cap, a per-key rate limit, no stack traces, one constant answer for every failure.

**What crosses the wire.** Status only: site names, versions, health, backup age, free disk. No customer data, no secrets, no logs. Free text fields keep the existing 100-character cap.

## 6. Slices (each one issue, one draft PR; anything that touches the host waits for the founder's go)

| Slice | What | Acceptance | Touches a host? |
|---|---|---|---|
| O0 | This spec accepted; decisions in section 7 answered | Founder's answers recorded | no |
| O1 | `fleet-proto`: check-in and command envelopes, audience-aware signing, test vectors | Vectors pass in both directions; a check-in does not verify as a command and the reverse | no |
| O2 | Agent outbound mode: check-in loop, command verification, persistent seen-ids, hand-off to the existing handlers | Tests with a fake control room: expired, repeated, wrong-host, tampered and unsigned commands are all refused; a valid read verb is answered | no |
| O3 | Control room: `/v1/fleet/checkin`, the `outbound` transport, last-seen, the dashboard row | A fake agent shows up on the dashboard; a bad signature gets the constant 401; revoking the key stops it | no |
| O4 | Install on the foreign host: key generation, systemd unit, no inbound port | The dashboard shows the host with its status; the host's sites are unaffected when the control room is cut off | yes (the founder's go) |
| O5 | The silent-host alert | A host silent for 15 minutes raises the alert through a channel that works abroad | no |
| later | Lifecycle verbs (`provision-site`, `upgrade-site`, `set-domain`) over the same channel | G2 and G3 of the second arvan-box spec | yes (the founder's go) |

O1 to O3 touch `crates/` but not `crates/core`, so no core-change label is needed unless review finds a core hook is required.

## 7. Decisions for the founder

Answered on 2026-12-22. The founder said to finish the foreign host and gave the check-in address; the four choices below went ahead as recommended.

1. **Approach.** Check-in with signed commands in the reply (A).
2. **Reply latency.** Plain check-ins of 30 to 60 s for now. Holding the reply for up to 25 s stays an option once O2 is proven.
3. **Control-room address.** A dedicated name, `fleet.` plus the control room's domain (the founder gave `fleet.karbaft.ir`). The check-in URL is that name plus `/v1/fleet/checkin`.
4. **First verbs.** Read-only (`ping`, `status`, `capabilities`) until O4 is proven; lifecycle verbs one at a time, each with the founder's go.

Status of the slices: O1 (#757), O2 (#759) and O3 (#761) are ready for review; O4 (installing on the foreign host) waits for the endpoint to be deployed and the founder's go.

## 8. Risks

- A new public endpoint on the control room. Mitigation: it only accepts signatures from registered host keys, answers every failure identically, is size- and rate-limited, and follows the edge contract.
- Clock skew rejecting check-ins. Mitigation: the agent reports skew, the window is the existing 60 s, and the host's time sync is checked in O4.
- Commands piling up while a host is off. Mitigation: every command expires in at most 10 minutes; nothing old runs.
- Two transports to maintain. Mitigation: both feed the same status store and job follower; only the "how it arrives" part differs.

## 9. Left to the builder

The exact string-to-sign layout for the audience; the seen-ids store format and size cap; the check-in address's TLS and rate-limit values; how the agent prints its public key once and where the private key file lives; the dashboard wording for "last heard from".
