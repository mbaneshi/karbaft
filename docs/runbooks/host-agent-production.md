# Host agent and private control channel: production setup

How to turn on the control room's private channel to the site host, step by
step: a WireGuard tunnel between the two servers, the host agent on the site
host, the control room's view of every site, then the first write verbs
(`provision`, `job`, `suspend`, `resume`) for the founder's own demos.

- **Design:** RFC `docs/superpowers/specs/2026-12-11-host-agent-wireguard-rfc.md`
  (§7 synthesis, §9 protocol amendments, §10 write verbs, approved with
  changes as FD-48). Decisions FD-38 and FD-48 in
  `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`.
- **Code (all on `dev`, first tag carrying all of it: v0.17.0):** #206
  (fleet-proto, `karb-agent`, `karb-agent-ops`, `karb-ctl status --json`,
  poller, `/v1/fleet/status`), #274 (agent verbs through a spool), #275 (root
  job runner), #277 («ساخت دمو», setup link by SMS), #273
  (`pack apply --vars`). Install reference: `deploy/README.md`, sections
  "Host agent (#191)", "Job runner" and "Control room".
- **Issues:** #191 (host agent, create site), #190 (site status).

**Names used here.** `karbaft` is the control-room server (`ssh karbaft`); the
control room is the `karbaft` site on it (`karb@karbaft`, config
`/etc/karb/karbaft.toml`). `arvan-box` is the site host (`ssh arvan-box`).
This repository is public: addresses, ports and keys appear only as
placeholders (`<CONTROL_IP>`, `$SITE_WG_IP`, ...). The real values live in
the founder's private notes and are pasted into each SSH session (step 0).

Every step that changes production is marked **⚠ founder runs this**. Root on
`karbaft` needs the founder's password (OPS-1); only `karbaft-ops` is
password-free there.

## Before you start

**Time.** About four hours of hands-on work, in five sittings that can be
days apart: step 0 (20 min), step 1 tunnel (45 min), step 2 agent (45 min),
step 3 control room (30 min), step 4 write verbs (90 min plus waiting for
polls). Steps 0 to 3 can be done now. Step 4 is blocked until gaps G1 and G3
below are closed.

**Prerequisites.**

- SSH to both servers from the Mac: `ssh karbaft`, `ssh arvan-box`.
- The founder's password for `sudo` on `karbaft`.
- A checkout of this repository on the Mac (`~/svelte-rust-stack`) with the
  release tag fetched, and the build output of that release from
  `ship-karb.sh` (it holds `karb-agent`, see G4).
- The private facts file (`~/.local/share/karbaft-ops/rfc-191-host-facts.md`)
  for the public addresses.
- For step 4 only: a release that contains the setup link (G1), the
  paused-page server (G3), an SMS provider on karbaft.ir and DNS for demo
  names (questions in step 4).

**How to stop at any point.** Each step ends in a stable state and can stay
that way indefinitely: after step 1 there is only an idle tunnel; after step 2
an agent nobody calls; after step 3 a read-only status page. Every step has
its own rollback, newest first. To stop everything at once, see
"Emergency stop" at the end.

## Gaps found

Checked against `dev` at `c6106e0` (2026-12-14). Nothing here is invented to
paper over them: the steps that depend on a gap say so.

| # | Gap | Checked | Blocks |
|---|---|---|---|
| G1 | **No `karb user create-owner --setup-link` and no `/admin/setup` page on `dev`.** The job runner calls exactly that command to create the owner; without it every provision stops at `owner_created` and the new site is suspended. It is PR #276, still open: it changes the kernel, needs the founder's `core-change` label, its `check` job was red on 2026-12-14, and together with #272 it pushes core over the F20 line budget (founder's call). | `crates/server/src/main.rs` (`UserCommand` has only `SetPassword`, `Add`), `deploy/karb-job-runner` (`do_provision`) | Step 4 |
| G2 | **The shipped agent unit cannot write the spool.** `deploy/karb-agent.service` has `ProtectSystem=strict` and no `ReadWritePaths=`, so `/var/lib/karb-agent/jobs` and `results` are read-only to the agent; `deploy/README.md` ("Job runner") says the unit needs them. With the write verbs on, every `provision`, `suspend`, `resume` (and the token removal in `job`) fails. Step 4.2 adds a drop-in until the shipped unit is fixed. | `deploy/karb-agent.service`, `crates/agent/src/spool.rs` | Step 4 (worked around) |
| G3 | **No unit for the paused-page server.** The runner refuses to start (exit 4) without `PAUSED_URL` in `ctl.env`, and a failed or suspended site points at it. `deploy/README.md` only suggests "for example a unit running `python3 -m http.server` ... with `DynamicUser=yes`"; no unit file is in `deploy/`. | `deploy/`, `deploy/traefik/` (only `paused.html` and the route template) | Step 4 |
| G4 | **No release path for `karb-agent`, and none for new-site binaries to arvan-box.** The Dockerfile exports `/karb-agent`, but `ship-karb.sh` (private ops) neither checks nor stages it, and stages `karb` only to `karbaft`. This runbook copies both files by hand from the build output. | `deploy/Dockerfile`, `~/.local/share/karbaft-ops/ship-karb.sh` | Nothing (manual copy) |
| G5 | **No silence alert.** RFC §7 step 4 (a host silent for 15 min, or a site not ready for two polls, messages the operators' Bale group) is not built. The poller only stores the error; the dashboard shows «بی‌خبر» after `stale_after_secs` (default 900 s = 15 min). | `crates/server/src/fleet/poller.rs`, `crates/server/src/fleet/`, `crates/modules/fleet/` | Step 3.4 (dashboard only) |
| G6 | **No operator tool that signs a request.** `karb-agent` has only `serve` and `self-test`; the control room is the only signer. The RFC's "signed `ping` → 200" check is done through the control room's first poll, and the runner is tested with job files written by hand. | `crates/agent/src/main.rs` | Nothing (checks adapted) |
| G7 | **No install script** for the agent or the runner: `deploy/README.md` gives commands only. This runbook uses those commands. | `deploy/` | Nothing |
| G8 | **`packs/professional` has no `{{business_name}}` or `{{city}}`.** `--vars` therefore changes nothing visible: a demo shows the pack's generic text. | `packs/` | Nothing (demos are generic) |
| G9 | **README order for clearing a failed job is reversed.** It says "inventory line, then `karb-ctl remove`", but `remove` looks the site up in the inventory and dies once the line is gone. Correct order: `remove` first, then the line (appendix B). | `deploy/karb-ctl` (`cmd_remove`, `lookup`), `deploy/README.md` | Nothing |
| G10 | **Nothing creates DNS for `<site>.karbaft.ir`.** The route asks Let's Encrypt for a certificate, which needs the name to resolve to arvan-box. Automatic DNS is #196 (later). | `deploy/karb-ctl` (`write_route`), `deploy/traefik/karb-instance.yml.example` | Step 4 (HTTPS checks) |

## Step 0: preflight and collect facts (read-only)

**What and why.** Records the versions, firewall, WireGuard support, clock and
disk on both hosts, and fixes the values every later step uses. Nothing
changes.

### 0.1 Choose and write down the values (private notes only)

Pick these with the facts below and keep them in the private notes, never in
the repo:

| Name | What | How to choose |
|---|---|---|
| `CONTROL_IP` | public IPv4 of `karbaft` | private facts file |
| `SITE_HOST_IP` | public IPv4 of `arvan-box` | private facts file |
| `WG_PORT` | UDP port of `wg0`, same on both | not in `ss -lun` on either host |
| `CONTROL_WG_IP`, `SITE_WG_IP` | tunnel addresses in one private /24 | a /24 that no route on either host uses (`ip -4 route`; Docker and Tailscale take ranges on arvan-box) |
| `AGENT_PORT` | the agent's TCP port on `SITE_WG_IP` | not in `ss -ltn` on arvan-box |
| `VERSION` | the release to install, `vX.Y.Z` | v0.17.0 or later for steps 1 to 3; for step 4, a release that also has #276 (G1) |

At the start of **every** SSH session in this runbook, paste this block with
the real values (they are not secrets, but they stay out of the repo):

```sh
CONTROL_IP=<CONTROL_IP>
SITE_HOST_IP=<SITE_HOST_IP>
WG_PORT=<WG_PORT>
CONTROL_WG_IP=<CONTROL_WG_IP>
SITE_WG_IP=<SITE_WG_IP>
WG_PREFIX=24
AGENT_PORT=<AGENT_PORT>
VERSION=<VERSION>
```

### 0.2 Control room (`karbaft`)

From the Mac:

```sh
ssh karbaft 'sudo -n /usr/local/sbin/karbaft-ops status'
ssh karbaft 'uname -r; modinfo wireguard | head -2; dpkg -s wireguard-tools 2>&1 | grep -m1 -E "^Status|not installed"; ip -br link show wg0 2>&1; ss -lun; df -h /var/lib; timedatectl show -p NTPSynchronized; sudo --version | head -1; command -v openssl'
ssh -t karbaft 'sudo ufw status verbose'          # asks for the founder's password
ssh -t karbaft 'sudo ls -l /etc/karb/ /etc/karb/karbaft.d/'
```

**Expected.**

- `karbaft-ops status`: the `karbaft` site `active`, ready `200`, version
  **v0.17.0 or later** (the fleet page and «ساخت دمو» need #206 and #277). If
  older, release first (`ship-karb.sh`), then come back.
- `modinfo` prints a `filename:` line (the module exists);
  `wireguard-tools` is not installed; `wg0` does not exist; no UDP listener on
  the chosen `WG_PORT`.
- `NTPSynchronized=yes`. Signed requests are refused outside ±60 s, so clocks
  must be in sync on both hosts.
- `ufw`: `Status: active`, `Default: deny (incoming)`.
- `/etc/karb/karbaft.toml` and `/etc/karb/karbaft.d/` exist; no `fleet.key`
  yet.

### 0.3 Site host (`arvan-box`)

```sh
ssh arvan-box 'sudo karb-ctl status; command -v jq; sudo karb-ctl status --json | jq -c ".[] | {site, unit, version, ready}"'
ssh arvan-box 'uname -r; modinfo wireguard | head -2; dpkg -s wireguard-tools 2>&1 | grep -m1 -E "^Status|not installed"; ip -br link show wg0 2>&1; ss -lun; ss -ltn; ip -4 route; df -h /var/lib; free -h; timedatectl show -p NTPSynchronized; sudo --version | head -1; systemctl --version | head -1'
ssh arvan-box 'sudo ufw status verbose; systemctl status karb-agent karb-job-runner.path 2>&1 | grep -E "Loaded|could not be found"; sudo cat /etc/karb/ctl.env; ls -l /usr/local/lib/karb/versions/'
```

**Expected.**

- `karb-ctl status`: the nine hand-provisioned sites, all `active` and `200`.
- `status --json` prints one line per site. If it prints the usage text, the
  installed `karb-ctl` predates #206; if `jq` is missing, it says so. Step 2.3
  fixes both.
- WireGuard module present, tools not installed, no `wg0`.
- `NTPSynchronized=yes`; free disk on `/var/lib` noted (32 GB of 47 GB on
  2026-12-14).
- `ufw` active, default deny incoming, only SSH, HTTP and HTTPS allowed.
- `karb-agent` and `karb-job-runner.path` "could not be found".
- `ctl.env` holds only `TRAEFIK_DYNAMIC` (2026-12-14).

**Record** the results in the private notes (date, versions, free disk).
**Rollback:** nothing to undo.

## Step 1: WireGuard tunnel between the two servers ⚠ founder runs this

**What and why.** A direct, in-kernel encrypted link between `karbaft` and
`arvan-box`, inside Iran, with no third party (RFC Q1). Each host makes its own
key; private keys never leave their host; only public keys are exchanged. The
UDP port is opened only to the peer's public address.

### 1.1 Install the tools (both hosts) ⚠ founder runs this

On `karbaft` and on `arvan-box`:

```sh
sudo apt-get update && sudo apt-get install -y wireguard-tools
```

**Verify:** `wg --version` prints `wireguard-tools v1.x`.
**Rollback:** `sudo apt-get remove -y wireguard-tools`.

### 1.2 Make each host's key (both hosts) ⚠ founder runs this

On each host (same commands):

```sh
sudo install -d -m 0700 -o root -g root /etc/wireguard
sudo sh -c 'umask 077; [ -e /etc/wireguard/wg0.key ] || wg genkey > /etc/wireguard/wg0.key'
sudo sh -c 'wg pubkey < /etc/wireguard/wg0.key'
```

The last line prints this host's **public** key. Put it in the private notes as
`CONTROL_WG_PUB` (from `karbaft`) or `SITE_WG_PUB` (from `arvan-box`), and add
both to the paste block of step 0.1. The private key stays in
`/etc/wireguard/wg0.key`; do not print or copy it.

**Verify:** `sudo stat -c '%a %U' /etc/wireguard/wg0.key` prints `600 root`.
**Rollback:** `sudo rm /etc/wireguard/wg0.key`.

### 1.3 Write `wg0.conf` ⚠ founder runs this

The private key is loaded from its file by `PostUp`, so it is not repeated in
the config.

On `karbaft` (with the paste block, including `SITE_WG_PUB`):

```sh
sudo sh -c 'umask 077; cat > /etc/wireguard/wg0.conf' <<EOF
[Interface]
Address = $CONTROL_WG_IP/$WG_PREFIX
ListenPort = $WG_PORT
PostUp = wg set %i private-key /etc/wireguard/%i.key

[Peer]
# arvan-box
PublicKey = $SITE_WG_PUB
Endpoint = $SITE_HOST_IP:$WG_PORT
AllowedIPs = $SITE_WG_IP/32
PersistentKeepalive = 25
EOF
```

On `arvan-box` (with `CONTROL_WG_PUB`):

```sh
sudo sh -c 'umask 077; cat > /etc/wireguard/wg0.conf' <<EOF
[Interface]
Address = $SITE_WG_IP/$WG_PREFIX
ListenPort = $WG_PORT
PostUp = wg set %i private-key /etc/wireguard/%i.key

[Peer]
# karbaft (control room)
PublicKey = $CONTROL_WG_PUB
Endpoint = $CONTROL_IP:$WG_PORT
AllowedIPs = $CONTROL_WG_IP/32
PersistentKeepalive = 25
EOF
```

**Verify (each host):** `sudo wg-quick strip wg0` prints the config without
an error, and its `PublicKey` is the *other* host's key.
**Rollback:** `sudo rm /etc/wireguard/wg0.conf`.

### 1.4 Firewall: the UDP port from the peer only ⚠ founder runs this

On `karbaft`:

```sh
sudo ufw allow proto udp from "$SITE_HOST_IP" to any port "$WG_PORT" comment 'wg0 from arvan-box'
```

On `arvan-box`:

```sh
sudo ufw allow proto udp from "$CONTROL_IP" to any port "$WG_PORT" comment 'wg0 from karbaft'
```

**Verify (each host):** `sudo ufw status numbered | grep "$WG_PORT/udp"` shows
exactly one rule, whose source is the peer's address (never `Anywhere`).
A scan from a third machine proves nothing for UDP (WireGuard never answers an
unauthenticated packet), so the source in this rule is the check.
**Rollback:** the same command with `delete` after `ufw`, for example
`sudo ufw delete allow proto udp from "$SITE_HOST_IP" to any port "$WG_PORT"`.

### 1.5 Bring the tunnel up, and at boot ⚠ founder runs this

On both hosts:

```sh
sudo systemctl enable --now wg-quick@wg0
```

**Verify.**

```sh
# each host
sudo wg show wg0 latest-handshakes     # the peer key and a Unix time from the last two minutes
systemctl is-enabled wg-quick@wg0      # enabled
# on karbaft
ping -c 3 "$SITE_WG_IP"                 # 0% packet loss, about 15 ms
# on arvan-box
ping -c 3 "$CONTROL_WG_IP"              # 0% packet loss
```

**If there is no handshake:** the provider's own firewall in front of
arvan-box (the ArvanCloud panel, outside ufw) may drop inbound UDP. Check it
for `WG_PORT` from `CONTROL_IP`; if it is closed and cannot be opened, try one
other port (RFC §7, Fallback). If UDP is blocked outright, stop here: the SSH
forward fallback in the RFC is a design, not an installed path.

**Rollback (both hosts):** `sudo systemctl disable --now wg-quick@wg0`, then
1.4's rollback. Nothing else depends on the tunnel yet.

## Step 2: the host agent on arvan-box, read-only ⚠ founder runs this

**What and why.** `karb-agent` answers signed requests from the control room,
on the tunnel address only, as an unprivileged user. In this step it serves
only `ping`, `status` and `capabilities`; its one root path is
`sudo -n /usr/local/sbin/karb-agent-ops status` (RFC Q4, Q5).

### 2.1 The control room's signing key (on `karbaft`) ⚠ founder runs this

The control room signs every request with an Ed25519 key; the agent holds only
the public half. The private key is made in place, in the site's root-only key
directory, and never leaves `karbaft` (RFC §7, Key handling).

```sh
sudo sh -c 'umask 077; [ -e /etc/karb/karbaft.d/fleet.key ] || openssl genpkey -algorithm ed25519 -outform DER -out /etc/karb/karbaft.d/fleet.key'
sudo sh -c 'openssl pkey -inform DER -in /etc/karb/karbaft.d/fleet.key -pubout -outform DER | tail -c 32 | base64'
```

The last line prints the public key (44 characters ending in `=`). Put it in
the private notes and the paste block as `CONTROL_PUB`.

**Verify:** `sudo stat -c '%a %U %s' /etc/karb/karbaft.d/fleet.key` prints
`600 root 48`. (`crates/fleet-proto/tests/openssl_keys.rs` checks these exact
commands against the code.)
**Rollback:** `sudo rm /etc/karb/karbaft.d/fleet.key` (nothing reads it yet).

### 2.2 Stage the files on arvan-box (from the Mac)

Not a production change: files go to a private temporary directory.
`karb-agent` comes from the build output `ship-karb.sh` left for `VERSION`
(G4). If that directory is gone, stop: do not build an agent outside the
release flow.

```sh
V=<VERSION>
OUT="${TMPDIR:-/tmp}/karbaft-ship/karbaft-build-$V"
ls -l "$OUT/karb-agent" "$OUT/karb" && shasum -a 256 "$OUT/karb-agent" "$OUT/karb"
ssh arvan-box 'rm -rf /tmp/karb-agent-install && mkdir -m 700 /tmp/karb-agent-install'
scp "$OUT/karb-agent" "$OUT/karb" arvan-box:/tmp/karb-agent-install/
git -C ~/svelte-rust-stack fetch --tags origin
git -C ~/svelte-rust-stack archive "$V" deploy packs | ssh arvan-box 'tar -x -C /tmp/karb-agent-install'
ssh arvan-box 'cd /tmp/karb-agent-install && chmod 755 karb-agent karb && sha256sum karb-agent karb && ./karb-agent --version && ./karb --version'
```

**Verify:** the two sha256 sums match the Mac's; `karb-agent --version` and
`karb --version` print `VERSION` without the `v`.
**Rollback:** `ssh arvan-box 'rm -rf /tmp/karb-agent-install'`.

### 2.3 `karb-ctl` and `jq`, if step 0 found them missing or old ⚠ founder runs this

Skip if `sudo karb-ctl status --json` already worked in step 0.3. Replacing
`karb-ctl` changes the tool every site is managed with (not the running sites),
so keep the old copy.

On `arvan-box`:

```sh
command -v jq || sudo apt-get install -y jq
sudo cp -p /usr/local/sbin/karb-ctl "/usr/local/sbin/karb-ctl.bak-$(date -u +%Y%m%dT%H%M%SZ)"
sudo install -m 0755 -o root -g root /tmp/karb-agent-install/deploy/karb-ctl /usr/local/sbin/karb-ctl
```

**Verify:** `sudo karb-ctl status --json | jq length` prints `9` (the site
count of step 0), and `sudo karb-ctl status` shows the same table as before.
**Rollback:** `sudo install -m 0755 /usr/local/sbin/karb-ctl.bak-<time> /usr/local/sbin/karb-ctl`.

### 2.4 User, binary, wrapper, config ⚠ founder runs this

On `arvan-box` (paste block with `CONTROL_PUB`):

```sh
cd /tmp/karb-agent-install
sudo useradd --system --no-create-home --shell /usr/sbin/nologin karb-agent
sudo install -o root -g root -m 0755 karb-agent /usr/local/bin/karb-agent
sudo install -o root -g root -m 0755 deploy/karb-agent-ops /usr/local/sbin/karb-agent-ops
sudo install -d -m 0750 -o root -g karb-agent /etc/karb-agent
sudo install -m 0640 -o root -g karb-agent /dev/stdin /etc/karb-agent/agent.toml <<EOF
# deploy/agent.toml.example documents every field.
host_id = "arvan-box"
listen = "$SITE_WG_IP:$AGENT_PORT"
trusted_keys = [
  "$CONTROL_PUB",
]
allowed_verbs = ["ping", "status", "capabilities"]
EOF
```

**Verify:** `id karb-agent` shows a system user;
`sudo stat -c '%a %U:%G' /etc/karb-agent/agent.toml` prints `640 root:karb-agent`;
`sudo grep -c . /etc/karb-agent/agent.toml` is not zero.
**Rollback:** `sudo rm -rf /etc/karb-agent /usr/local/bin/karb-agent /usr/local/sbin/karb-agent-ops && sudo userdel karb-agent`.

### 2.5 The one sudo rule ⚠ founder runs this

The file name must have **no dot** (sudo skips such names in `sudoers.d`).

```sh
sudo install -m 0440 -o root -g root /tmp/karb-agent-install/deploy/karb-agent.sudoers /etc/sudoers.d/92-karb-agent \
  && sudo visudo -cf /etc/sudoers.d/92-karb-agent && sudo visudo -c
```

**Verify:** both `visudo` runs end in `parsed OK`;
`sudo -l -U karb-agent` lists exactly
`(root) NOPASSWD: /usr/local/sbin/karb-agent-ops status` and nothing else.
Then the self-test, as the agent's user:

```sh
sudo -u karb-agent /usr/local/bin/karb-agent --config /etc/karb-agent/agent.toml self-test
```

Expected, five lines:

```
ok    config parses
ok    trusted keys decode
ok    ops command exists
ok    listen is a tunnel address
ok    ops command runs status
```

**Rollback:** `sudo rm /etc/sudoers.d/92-karb-agent && sudo visudo -c`.

### 2.6 Firewall for the agent port, unit, start ⚠ founder runs this

Only the control room's tunnel address may reach the agent, and only on `wg0`.

```sh
sudo ufw allow in on wg0 proto tcp from "$CONTROL_WG_IP" to "$SITE_WG_IP" port "$AGENT_PORT" comment 'karb-agent from the control room'
sudo install -m 0644 -o root -g root /tmp/karb-agent-install/deploy/karb-agent.service /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now karb-agent
```

**Verify.**

```sh
# arvan-box
systemctl is-active karb-agent                     # active
sudo ss -ltnp | grep karb-agent                    # only $SITE_WG_IP:$AGENT_PORT, never 0.0.0.0 or *
sudo journalctl -u karb-agent -n 20 --no-pager     # self-test lines, then "agent starting" with verbs ping, status, capabilities
# karbaft: an unsigned request is refused
curl -s -o /dev/null -w '%{http_code}\n' "http://$SITE_WG_IP:$AGENT_PORT/v1/ping"   # 401
# the Mac (a third machine): the public address does not offer the port
nc -vz -w3 "$SITE_HOST_IP" "$AGENT_PORT"            # times out or is refused
```

A signed request can only come from the control room (G6), so the "signed
ping → 200" check is step 3's first poll.

After the next planned reboot of arvan-box, check `systemctl is-active
karb-agent` again: the agent binds the tunnel address, so it retries
(`Restart=on-failure`) until `wg0` is up.

**Rollback:** `sudo systemctl disable --now karb-agent`, then
`sudo ufw delete allow in on wg0 proto tcp from "$CONTROL_WG_IP" to "$SITE_WG_IP" port "$AGENT_PORT"`,
then 2.5 and 2.4 rollbacks if removing entirely.

## Step 3: the control room sees arvan-box ⚠ founder runs this

**What and why.** The karbaft.ir instance becomes the control room: it polls
the agent every `poll_secs` with signed `GET /v1/status` and shows every site
on «سایت‌های مشتری». Status carries no personal data (RFC Q5, Q7).

### 3.1 Add `[control_room]` to the site config ⚠ founder runs this

On `karbaft`:

```sh
sudo cp -p /etc/karb/karbaft.toml "/etc/karb/karbaft.toml.bak-$(date -u +%Y%m%dT%H%M%SZ)"
sudo tee -a /etc/karb/karbaft.toml >/dev/null <<EOF

[control_room]
signing_key_file = "fleet.key"   # /etc/karb/karbaft.d/fleet.key, through LoadCredential
poll_secs = 300
stale_after_secs = 900

[[control_room.hosts]]
id = "arvan-box"                 # = host_id in arvan-box's agent.toml
base_url = "http://$SITE_WG_IP:$AGENT_PORT/"
transport = "http"
EOF
sudo tail -n 12 /etc/karb/karbaft.toml
```

**Verify:** the tail shows the block with real values (no `$` left) and no
second `[control_room]` above it (`sudo grep -c '^\[control_room\]' /etc/karb/karbaft.toml` prints `1`).
**Rollback:** `sudo cp -p /etc/karb/karbaft.toml.bak-<time> /etc/karb/karbaft.toml`
(`-p` keeps the original owner and mode).

### 3.2 Restart the control room ⚠ founder runs this

karbaft.ir is briefly unavailable while it restarts. A missing or bad key, or
a bad `[control_room]`, stops it from starting: then roll back at once.

```sh
sudo systemctl restart karb@karbaft
sudo -n /usr/local/sbin/karbaft-ops smoke
sudo -n /usr/local/sbin/karbaft-ops status
```

**Verify:** `smoke` ends with `smoke: karbaft ok`; `status` shows `active` and
`200`.
**Rollback:** 3.1's rollback, then `sudo systemctl restart karb@karbaft` and
`karbaft-ops smoke` again.

### 3.3 The status page

Sign in to `https://karbaft.ir/admin/` as an admin and open
«سایت‌های مشتری» (`https://karbaft.ir/admin/fleet`).

**Verify.**

- `arvan-box` is listed with the nine sites, each with its version, ready
  state and newest backup, and the host's free disk. Right after the restart
  it may show «بی‌خبر» («هنوز گزارشی نرسیده است.»); the first poll runs at
  start, so this clears within a minute.
- On arvan-box, `sudo journalctl -u karb-agent --since -10min --no-pager`
  shows signed `GET /v1/status` requests answered, and no `unauthorized`.
  That is the signed check of G6.
- On karbaft, `sudo -n /usr/local/sbin/karbaft-ops logs karb 10 warning` has
  no `fleet poll failed`.
- An `auth` badge means a wrong key, a wrong `id` or skewed clocks: compare
  `CONTROL_PUB` with `trusted_keys`, `id` with `host_id`, and
  `timedatectl` on both hosts.

**Rollback:** as 3.2.

### 3.4 Silence alert (not built, G5)

RFC §7 step 4 wants a Bale message to the operators' group when a host is
silent for 15 minutes or a site is not ready for two polls. That code does not
exist. Until it does, the only signal is the page: a host with no good report
for `stale_after_secs` (900 s) turns «بی‌خبر».

Optional, harmless check of that signal: on arvan-box
`sudo systemctl stop karb-agent`, wait 16 minutes, see «بی‌خبر» on the page,
then `sudo systemctl start karb-agent` and see it recover at the next poll
(up to 5 minutes).

Steps 1 to 3 together are RFC §7 steps 1 to 3. **Stopping here is a complete,
safe state:** read-only status, no write path.

## Step 4: the first write verbs ⚠ founder runs this

**What and why.** Turns on `provision`, `job`, `suspend` and `resume` (FD-48)
for the founder's own demos. The agent gains **no** sudo right: it writes a
job file into a spool, and a root job runner started by a systemd path unit
checks it, runs a preflight, and drives `karb-ctl` (RFC §10, Q8 to Q16).
Read-only checks and refusals come first, then one throwaway site by hand,
then the «ساخت دمو» flow from the dashboard.

### 4.0 Go conditions for this step

Do not start step 4 until all of these hold:

- [ ] G1 closed: #276 merged and a release `VERSION` cut with it; that
      release's `karb` and `karb-agent` staged on arvan-box (redo 2.2 with the
      new `VERSION`), and karbaft.ir upgraded to it (the `/admin/setup` page is
      served by each new site, the SMS text is built by the control room).
- [ ] G3 closed: a reviewed unit for the paused-page server on
      `127.0.0.1:<PAUSED_PORT>` on arvan-box, serving
      `/usr/local/share/karb/paused/paused.html`.
- [ ] G2 either fixed in the shipped unit, or the drop-in of 4.2 accepted.
- [ ] An SMS provider is configured on karbaft.ir (the job follower posts
      nothing while it is missing: `fleet jobs: provision waits for
      control_room.provision_zone and an sms provider` in the log).
- [ ] DNS: the demo names resolve to arvan-box (a wildcard `*.karbaft.ir`, or
      one record per demo by hand; G10).
- [ ] The values for `ctl.env` chosen (4.1).

### 4.1 Site host: runner, directories, limits, packs, binary ⚠ founder runs this

Choose the limits with the founder's numbers. Suggested for demos only: a port
range above every port in `/etc/karb/instances`, `PROVISION_MAX_SITES` = today's
site count + 5, `PROVISION_MIN_FREE_MB=5120`, 3 jobs per hour, 10 per day,
`SPOOL_MAX_FILES=20`. Add them to the paste block as `PAUSED_PORT`,
`PORT_MIN`, `PORT_MAX`, `MAX_SITES`, `MIN_FREE_MB`, `JOBS_HOUR`, `JOBS_DAY`,
`SPOOL_MAX`, and `LABEL` (the new-site binary's label, for example
`$VERSION-f.leads`, matching the feature set the founder picks).

If `TRAEFIK_DYNAMIC` in `/etc/karb/ctl.env` is under `/home`, the runner cannot
see it (`ProtectHome=yes`) and refuses every job in its preflight. Install the
drop-in from `deploy/README.md` (job runner, "`TRAEFIK_DYNAMIC` under `/home`")
before enabling the path unit, or keep the directory outside `/home`.

On `arvan-box`:

```sh
cd /tmp/karb-agent-install
# the runner and its directories
sudo install -m 0755 -o root -g root deploy/karb-job-runner /usr/local/sbin/karb-job-runner
sudo install -d -m 0755 -o root -g root /var/lib/karb-agent
sudo install -d -m 0770 -o root -g karb-agent /var/lib/karb-agent/jobs /var/lib/karb-agent/results
sudo install -d -m 0755 -o root -g root /usr/local/share/karb/paused
sudo install -m 0644 -o root -g root deploy/traefik/paused.html /usr/local/share/karb/paused/
# packs: only what demos may use
sudo install -d -m 0755 -o root -g root /usr/local/share/karb/packs
sudo cp -r packs/professional /usr/local/share/karb/packs/
sudo chown -R root:root /usr/local/share/karb/packs && sudo chmod -R u=rwX,go=rX /usr/local/share/karb/packs
# the binary for new sites, and its pointer; never overwrite an installed label
test ! -e "/usr/local/lib/karb/versions/karb-$LABEL" || echo "STOP: karb-$LABEL already installed; compare sha256 before going on"
```

If the `test` printed STOP, compare `sha256sum` of the installed file and
`/tmp/karb-agent-install/karb`: equal means skip the next `install` line;
different means stop and ask.

```sh
sudo install -m 0755 -o root -g root karb "/usr/local/lib/karb/versions/karb-$LABEL"
sudo install -d -m 0755 -o root -g root /usr/local/lib/karb/releases
sudo ln -sfn "/usr/local/lib/karb/versions/karb-$LABEL" /usr/local/lib/karb/releases/new-sites
# ctl.env: keep a copy, then add the runner's keys
sudo cp -p /etc/karb/ctl.env "/etc/karb/ctl.env.bak-$(date -u +%Y%m%dT%H%M%SZ)"
sudo tee -a /etc/karb/ctl.env >/dev/null <<EOF
PAUSED_URL=http://127.0.0.1:$PAUSED_PORT
PROVISION_ZONE=karbaft.ir
PROVISION_PORT_MIN=$PORT_MIN
PROVISION_PORT_MAX=$PORT_MAX
PROVISION_MAX_SITES=$MAX_SITES
PROVISION_MIN_FREE_MB=$MIN_FREE_MB
PROVISION_MAX_JOBS_PER_HOUR=$JOBS_HOUR
PROVISION_MAX_JOBS_PER_DAY=$JOBS_DAY
SPOOL_MAX_FILES=$SPOOL_MAX
PACKS_DIR=/usr/local/share/karb/packs
RELEASES_DIR=/usr/local/lib/karb/releases
EOF
# the units
sudo install -m 0644 -o root -g root deploy/karb-job-runner.path deploy/karb-job-runner.service /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now karb-job-runner.path
```

**Verify.**

```sh
systemctl is-active karb-job-runner.path                       # active
sudo systemctl start karb-job-runner.service; systemctl status karb-job-runner.service --no-pager | grep -E 'Active|status='
                                                               # inactive (dead), status=0/SUCCESS: ctl.env and layout accepted
readlink -e /usr/local/lib/karb/releases/new-sites             # /usr/local/lib/karb/versions/karb-$LABEL
sudo -l -U karb-agent                                          # unchanged: only karb-agent-ops status
curl -s -o /dev/null -w '%{http_code}\n' "http://127.0.0.1:$PAUSED_PORT/paused.html"   # 200 (G3's server)
sudo karb-ctl status                                           # the nine sites unchanged
```

An exit status of 4 means a bad layout or `ctl.env`: the journal
(`sudo journalctl -u karb-job-runner -n 20 --no-pager`) names the key or path.

**Rollback:** `sudo systemctl disable --now karb-job-runner.path`, restore
`ctl.env` from its copy, `sudo rm /usr/local/lib/karb/releases/new-sites`.
The directories and the installed binary may stay; they do nothing alone.

### 4.2 Agent: allow the write verbs ⚠ founder runs this

The drop-in gives the agent write access to its spool and results only (G2;
the README's own requirement). Remove it once the shipped unit carries the
same lines.

```sh
sudo install -d -m 0755 /etc/systemd/system/karb-agent.service.d
sudo tee /etc/systemd/system/karb-agent.service.d/spool.conf >/dev/null <<'EOF'
# Until deploy/karb-agent.service carries this (runbook gap G2).
[Service]
ReadWritePaths=/var/lib/karb-agent/jobs /var/lib/karb-agent/results
EOF
sudo sed -i 's/^allowed_verbs = .*/allowed_verbs = ["ping", "status", "capabilities", "provision", "job", "suspend", "resume"]/' /etc/karb-agent/agent.toml
sudo grep '^allowed_verbs' /etc/karb-agent/agent.toml
sudo systemctl daemon-reload && sudo systemctl restart karb-agent
```

If the agent's binary is older than `VERSION` (step 2 used an earlier
release), first install the new one:
`sudo install -o root -g root -m 0755 /tmp/karb-agent-install/karb-agent /usr/local/bin/karb-agent`.

**Verify:** `systemctl is-active karb-agent` is `active`; the journal's
`agent starting` line lists the seven verbs;
`systemctl show karb-agent -p ReadWritePaths` names the two directories; the
«سایت‌های مشتری» page still shows arvan-box after the next poll.
**Rollback:** set `allowed_verbs` back to the three read verbs, remove the
drop-in, `daemon-reload`, restart.

### 4.3 Refusals first (arvan-box)

Hand-written job files exercise the runner without the control room (G6).
Each refused job changes nothing but its state file. Use a fresh id each time.

```sh
SPOOL=/var/lib/karb-agent/jobs
# put_job <id> <text>: written as the agent's user, renamed into place like the agent does
put_job() { printf '%s' "$2" | sudo -u karb-agent tee "$SPOOL/.$1.tmp" >/dev/null && sudo -u karb-agent mv "$SPOOL/.$1.tmp" "$SPOOL/$1.job"; }
put_vars() { printf 'business_name=%s\ncity=%s\n' "$2" "$3" | sudo -u karb-agent tee "$SPOOL/$1.vars" >/dev/null; }

# 1. a reserved name
ID=$(openssl rand -hex 16); put_vars "$ID" 'آزمایش' 'شیراز'
put_job "$ID" "id=$ID
verb=provision
site=www
pack=professional
"
sleep 5; sudo cat "/var/lib/karb-agent/state/$ID"

# 2. a job file owned by someone else (root)
ID=$(openssl rand -hex 16)
printf 'id=%s\nverb=suspend\nsite=rayangeo\n' "$ID" | sudo tee "$SPOOL/$ID.job" >/dev/null
sleep 5; sudo cat "/var/lib/karb-agent/state/$ID"

# 3. suspend of a hand-provisioned site, written by the agent's user
ID=$(openssl rand -hex 16)
put_job "$ID" "id=$ID
verb=suspend
site=rayangeo
"
sleep 5; sudo cat "/var/lib/karb-agent/state/$ID"
sudo journalctl -u karb-job-runner --since -5min --no-pager | grep refused
```

**Expected:** each state file reads `steps=queued` and `failed=preflight`; the
journal shows `refused: reserved name`, `refused: wrong owner` and
`refused: not a site this runner provisioned`. `sudo karb-ctl status` still
shows every site `active` and `200`; `rayangeo` was never touched.
**Rollback:** nothing to undo (state files are records; leave them).

### 4.4 One throwaway site by hand: provision, suspend, resume, remove

Pick a name never used before and never to be reused (data stays after
removal, so preflight refuses the name forever), for example
`T1=runbook-t1`. Make sure it resolves (4.0, DNS) if the HTTPS checks are
wanted.

**Provision:**

```sh
T1=runbook-t1
ID=$(openssl rand -hex 16); echo "provision job $ID"
put_vars "$ID" 'دمو آزمایشی' 'شیراز'
put_job "$ID" "id=$ID
verb=provision
site=$T1
pack=professional
"
sudo journalctl -u karb-job-runner -f      # Ctrl-C after "job <id>: runbook-t1 ready"
```

**Verify.**

```sh
sudo cat "/var/lib/karb-agent/state/$ID"   # steps=queued,allocated,provisioned,pack_applied,owner_created,ready
grep "^$T1 " /etc/karb/instances           # runbook-t1 runbook-t1.karbaft.ir <a port in the range>
sudo karb-ctl status "$T1"                 # active, the new label, 200
grep -x "$T1" /var/lib/karb-agent/provisioned
curl -sI "https://$T1.karbaft.ir/" | head -1   # HTTP/2 200 (once DNS and the certificate are in place)
sudo ls -l /var/lib/karb-agent/results/    # $ID.token, owned by karb-agent, 600
```

The token is a credential. Either use it once to test the setup page
(`https://runbook-t1.karbaft.ir/admin/setup?token=<token>`, read with
`sudo cat /var/lib/karb-agent/results/$ID.token`, typed into the browser, never
pasted into notes or chat), or delete it:
`sudo rm "/var/lib/karb-agent/results/$ID.token"`.

If the job ends with `failed=<step>`, the site is behind its paused page and
everything is kept: follow appendix B, then start again with a new name.

**Suspend, then resume:**

```sh
ID=$(openssl rand -hex 16); put_job "$ID" "id=$ID
verb=suspend
site=$T1
"
sleep 10; sudo cat "/var/lib/karb-agent/state/$ID"    # steps=queued,suspended
systemctl is-active "karb@$T1"                         # inactive
curl -s "https://$T1.karbaft.ir/" | head -5            # the paused page

ID=$(openssl rand -hex 16); put_job "$ID" "id=$ID
verb=resume
site=$T1
"
sleep 70; sudo cat "/var/lib/karb-agent/state/$ID"    # steps=queued,resumed (waits up to 60 s for ready)
sudo karb-ctl status "$T1"                             # active, 200
```

**Remove (by hand; there is no remove verb, by design):** order matters (G9).

```sh
sudo karb-ctl remove "$T1"
sudo cp -p /etc/karb/instances "/etc/karb/instances.bak-$(date -u +%Y%m%dT%H%M%SZ)"
sudo sed -i "/^$T1 /d" /etc/karb/instances
sudo sed -i "/^$T1\$/d" /var/lib/karb-agent/provisioned
sudo karb-ctl status                        # the nine sites, no runbook-t1
```

Its data, backups, config and key directory stay (`karb-ctl remove` never
deletes); the name stays taken. Deleting them is a separate, deliberate
decision, not part of this runbook.

**Rollback for 4.4:** the remove above is the rollback.

### 4.5 «ساخت دمو» from the dashboard ⚠ founder runs this

The real path: the control room records the request, waits for the founder's
«تأیید», posts `provision` to the agent (signed, with a job id it chose),
follows `job` at every poll, and sends the owner's one-time setup link by SMS
without storing it.

1. On `https://karbaft.ir/admin/settings`, group «اتاق کنترل», set
   «دامنهٔ سایت‌های تازه» (`provision_zone`) to `karbaft.ir`. It must equal
   `PROVISION_ZONE` on arvan-box; nothing checks this for you.
2. Open «ساخت دمو» (`https://karbaft.ir/admin/fleet/requests`). New request:
   a fresh name (for example `runbook-t2`), pack `professional`, any business
   name and city, **the founder's own mobile number**, server `arvan-box`,
   consent ticked. «ثبت درخواست» → state «در انتظار تأیید».
3. «تأیید» → «تأیید شد». Write down the time.
4. Wait. The follower runs after each poll (`poll_secs`, 300 s): one poll to
   post the job, one or two more to see `ready`. State goes «در حال ساخت» →
   «آماده»; the SMS with the link arrives on the founder's phone.

**Verify.**

- The request reads «آماده»; on arvan-box
  `sudo journalctl -u karb-job-runner --since -30min --no-pager` shows
  `runbook-t2 ready`, and `sudo karb-ctl status runbook-t2` shows `200`.
- The SMS link opens `https://runbook-t2.karbaft.ir/admin/setup?token=…`;
  setting a password works once; a second open of the same link is refused.
- Record the time from «تأیید» to a working HTTPS site (the landing design's
  provisioning metric).
- «توقف» → «در حال توقف» → «متوقف», the site shows the paused page;
  «ادامه» → «در حال ادامه» → «آماده».
- No token or phone number in either journal:
  `sudo journalctl -u karb-agent -u karb-job-runner --since -1h --no-pager | grep -c '<the token>'`
  on arvan-box and `karbaft-ops logs karb 60` on karbaft show none.

If it sticks in «تأیید شد», the follower is waiting for `provision_zone` or
an SMS provider (`karbaft-ops logs karb 30 warning`). «پیوند نرسید» means
the site was built but the SMS failed: send a new link by hand.
«ناموفق» with a step: appendix B.

**Rollback:** remove the site as in 4.4 (`runbook-t2`). The request record
stays in the control room (personal data, 365-day retention); erase it from
the dashboard if it should go now.

## Step 5: what stays off, and go or no-go

### Not turned on by this runbook

- **Customer self-serve** (#195 later steps): no public sign-up, no visitor
  request form, no free subdomain on request. Every request still waits for
  the founder's «تأیید» (FD-44, §10.4).
- **Moving a site to its own domain** (#196, #579): not an agent verb (hand-made
  sites are refused there on purpose). A person runs
  `sudo karb-ctl set-host <site> <host>` on the host; it changes the inventory,
  `base_url` and the Traefik routes, redirects the old host permanently
  (`--drop-old` to skip that) and rolls back by itself if the restart,
  readiness or smoke fails. The DNS part stays manual: create `A` records for
  `<host>` and `www.<host>` pointing to the host's public IPv4 (the command
  prints them); Let's Encrypt HTTP-01 works once the names resolve there. To
  undo a finished move run `set-host <site> <old-host>`.
- **DNS automation** (G10) and the **silence alert** (G5).
- **Other verbs:** `upgrade`, `backup`, `restart` stay off (RFC §7); there is
  never a remove, delete, shell or data-read verb.
- **Hand-provisioned sites** (the nine of 2026-12-14) cannot be suspended or
  resumed through the agent; the runner refuses them.
- **Other transports** (`dial-out`, `ssh-forward`, `https-mtls`): designed,
  not built.

### Go or no-go for "founder demos on"

All must be yes:

- [ ] `wg show` on both hosts: a handshake within the last two minutes; the
      UDP rule's source is the peer's address only.
- [ ] Agent listens on the tunnel address only; unsigned request → 401; the
      public address does not offer the port (checked from the Mac).
- [ ] `sudo -l -U karb-agent` shows only `karb-agent-ops status`.
- [ ] «سایت‌های مشتری» shows all arvan-box sites with correct versions; no
      `auth` badge.
- [ ] 4.3: all three refusals refused, nothing changed.
- [ ] 4.4: throwaway site went `ready`, suspended, resumed and was removed
      cleanly.
- [ ] 4.5: a demo from «ساخت دمو» reached «آماده», the SMS link set a
      password once, suspend and resume worked; time recorded.
- [ ] No token, phone number or business name in any journal.
- [ ] The private notes hold: every value of step 0.1, both WireGuard public
      keys, `CONTROL_PUB`, the `ctl.env` values, and the date of each step.
- [ ] The founder decided what to do about G5 (alert) before demos are sent
      to prospects.

No-go on any item: leave the write verbs off (4.2 rollback) and keep steps 1
to 3, which are read-only.

## Emergency stop

Stops all remote control without touching any customer site:

```sh
# arvan-box: no more jobs, no more agent
sudo systemctl disable --now karb-job-runner.path karb-agent
# both hosts, if the channel itself must go
sudo systemctl disable --now wg-quick@wg0
```

To make the control room forget the host, restore its config backup (3.1
rollback) and restart `karb@karbaft`. If the control room may be compromised:
remove its key from `trusted_keys` on every agent and its peer from `wg0`
(RFC §7, Key handling).

## Appendix A: rotating keys

- **Control-room signing key:** make a new key beside the old one (2.1 with a
  new file name), add its public half to `trusted_keys` on every agent and
  restart them, point `signing_key_file` at the new file and restart the
  control room, then remove the old public key from the agents.
- **WireGuard:** add the new peer key alongside the old one, switch, remove the
  old one; one host at a time.

## Appendix B: clearing a failed provision

The runner never retries and never deletes. A job that fails after preflight
leaves the site suspended behind its paused page and its copy in
`/var/lib/karb-agent/runner/<id>/`; the journal says
`failed at <step>; everything is kept for a person`.

1. Read why: `sudo journalctl -t karb-job-runner --since -1h --no-pager` and
   `sudo cat /var/lib/karb-agent/state/<id>`. By tag (`-t`), so the line a
   release printed while laying out the pack (for example a vars line it
   refused) is there too.
2. If the step was `ready` (smoke failed), the site may be usable after a
   fix; otherwise remove it.
3. Remove, in this order (G9): `sudo karb-ctl remove <site>`, then the site's
   line out of `/etc/karb/instances` (copy first), then the line out of
   `/var/lib/karb-agent/provisioned` if present.
4. A new attempt is a new request. It may carry the same name: the runner
   clears the half-built site first and keeps what it held under
   `/var/lib/karb-agent/runner/<id>/cleared`; step 3 is then not needed.
