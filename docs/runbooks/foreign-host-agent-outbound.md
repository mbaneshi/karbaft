# Install the host agent in outbound mode on a foreign host

For a host abroad that the control room cannot reach through a tunnel. The host
checks in over HTTPS, sends its status and takes signed, expiring commands from
the reply. Nothing listens on the host and no inbound port is opened for it.

- **Design:** `docs/superpowers/specs/2026-12-22-host-agent-outbound-mode.md` (slices O1 to O4).
- **Code:** the agent's `outbound` and `outbound-keygen` subcommands (O2), the
  control-room endpoint (O3).
- **Unit and config:** `deploy/karb-agent-outbound.service`, `deploy/agent.toml.example`,
  and "Outbound mode" in `deploy/README.md`.

This repository is public, so addresses, key material and host details appear as
placeholders (`<CHECKIN_URL>`, `<HOST_ID>` ...). The real values live in the
founder's private ops notes. **Every step that changes the host is the
founder's go (ADR 0029, point 6).**

## Before you start

- The control room runs a build that has the check-in endpoint (O3) and its address
  resolves. A dedicated name is recommended so it can be rate-limited on its own.
- The host already runs `karb-ctl` and its sites, and has outbound HTTPS over IPv4.
- A release build of `karb-agent` for the host's architecture (below).
- Reachable from the host: `curl -sI <CHECKIN_URL>` answers (any status: a 401 or 405
  proves the path is open).

## 1. Build the binary (on the Mac or CI, not on the host)

The project's Docker build makes static binaries for the host's CPU:

```bash
docker buildx build --platform linux/amd64 -f deploy/Dockerfile \
  --output type=local,dest=./dist-agent .
sha256sum dist-agent/karb-agent
```

Copy `karb-agent` to the host as `/usr/local/bin/karb-agent` (root:root 0755) and keep
the checksum in the private notes.

## 2. The agent's user, directories and root wrapper (once)

Follow "Host agent (#191)" in `deploy/README.md` for the `karb-agent` user, the
`karb-agent-ops` wrapper (root 0755, status only), the single sudoers rule and
`/var/lib/karb-agent` (owner `karb-agent`, mode 0700). Outbound mode needs nothing else
from root.

## 3. Config

`/etc/karb-agent/agent.toml` (root:karb-agent 0640), based on `deploy/agent.toml.example`:

- `host_id = "<HOST_ID>"` (lowercase letters, digits and `-`, 2 to 31 characters; never `control-room`).
- `trusted_keys = ["<CONTROL_ROOM_PUBLIC_KEY>"]`: the control room's public key.
- **No `listen`.** An `[outbound]` section instead:
  `checkin_url = "<CHECKIN_URL>"` (https, path `/v1/fleet/checkin`),
  `host_key_path = "/var/lib/karb-agent/host.key"`.
- `allowed_verbs` stays the read verbs (`ping`, `status`, `capabilities`) until the
  founder says otherwise.

## 4. The host's key, then the unit (⚠ founder's go)

```bash
sudo -u karb-agent karb-agent --config /etc/karb-agent/agent.toml outbound-keygen
```

It prints the public key once. Give it to the founder, who registers it for `<HOST_ID>`
in the control room's fleet settings. Then:

```bash
sudo -u karb-agent karb-agent --config /etc/karb-agent/agent.toml self-test
sudo cp deploy/karb-agent-outbound.service /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now karb-agent-outbound
```

## 5. Check

- `journalctl -u karb-agent-outbound -n 30`: `outbound agent starting`, no `check-in failed`.
- The control room's dashboard lists `<HOST_ID>` with the sites and a recent
  "last heard from".
- On the host, nothing new listens: `ss -ltn` shows no port opened by the agent.
- The host's sites still answer, and keep answering when the unit is stopped.

## Stop and undo

- Stop sending: `sudo systemctl disable --now karb-agent-outbound`.
- Revoke the host: remove its public key in the control room. The next check-in is refused.
- Remove: delete the unit, `/var/lib/karb-agent/host.key` and `seen-command-ids`.
  Sites are untouched.

## If something is off

| Symptom | Likely cause |
|---|---|
| `check-in failed ... 401` | The public key is not registered for this host id, or the host id differs |
| `check-in failed ... 405` or `404` | The address is wrong or the control room build has no endpoint yet |
| `command refused` lines | A command expired (clock skew over a minute), was repeated, or names a verb not in `allowed_verbs` |
| `this host's clock differs ...` | Fix time sync on the host; the window is 60 seconds |
| `status is unavailable` | The ops wrapper or its sudo rule is broken; run `self-test` |
