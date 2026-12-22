# 0810 — The device protocol: a desktop or a phone joins a cell as a principal with a key, offers named capabilities and dials out · one-way for the wire format

**Status.** Proposed 2026-12-22 with the cell design (`docs/superpowers/specs/2026-12-22-cell-design.md`, #807); waits for the founder's answer C6 there. Nothing is built. Issue #810.

**Context.** The control room already talks to a host that cannot be reached from outside: the host agent's outbound mode checks in with an Ed25519-signed message and runs the commands the control room signs (`crates/fleet-proto`, `crates/agent/src/outbound.rs`). The founder's phone is already production infrastructure as an SMS gateway, through a third-party app and a tunnel (#318, #356). The Android design is a draft, and #589 (autonomous digital workspace) asks for agents that use a person's own computers and phones as hands, eyes and channels. There is no desktop app. What is missing is one contract for a device, so that each new device kind is an implementation and not a new protocol.

**Decision.**

1. **A device is a principal.** It has its own key pair, belongs to one cell, and is added by a signed-in person with a one-time code. It is not a user and holds no user's session.
2. **Capabilities are named and versioned.** The first list: `files`, `shell`, `browser`, `screen`, `input`, `notify`, `sms.send`, `sms.read`, `camera`, `microphone`, `location`, `contacts`. A device declares what it has. The person grants a subset, and a grant may carry a scope (folders for `files`, numbers for `sms.send`).
3. **One command reaches a device: `device.call`.** It names the device, the capability, the operation and its input. Policy, autonomy, proposals, budgets and the event log apply as to any command. For an agent it is `Ask`, unless a standing grant on a workflow covers it.
4. **The device dials out.** Signed check-in, signed commands, signed results, as in the outbound mode. No inbound port and no VPN on the device. A call waits with an expiry while the device is away, and an expired call fails and is logged.
5. **A result is an envelope.** What a device reads from a file, a screen or a message enters through the envelope door as untrusted data. It can never choose a tool or a recipient.
6. **A heartbeat.** A device reports at an interval; the cell knows within a minute that it went quiet and tells the owner.
7. **Revocation.** Removing a device ends its key at once; queued calls fail.
8. **The wire format carries a version.** A cell serves the current version and the one before it.

**Why.** Reusing the signing and check-in that already run in production keeps one security model for "a machine we do not control dials in". Routing every call through a Command keeps the agent an operator under the same policy as a person (principle 8), whatever the device.

**Rejected.** A tunnel from the cell into the device: it needs an inbound path and a VPN slot, which is what failed on the founder's phone. A device acting as its user: a stolen device would hold a person's permissions. A separate protocol per device kind: each new kind would repeat pairing, grants and audit.

**What is checked.** Nothing yet. The plan must bring: a test that an ungranted capability is refused, that a revoked key is refused on its next message, that an expired call never runs, and that a device result cannot carry an instruction past the envelope door.

**Back-out.** A cell with no device is unchanged. Devices are rows; removing the feature removes the rows and the one command.

**What waits.** Which shell the desktop and Android apps share (answer C6). A cell running inside the desktop app. Capture of notifications. A browser extension as a device. Devices shared between cells.
