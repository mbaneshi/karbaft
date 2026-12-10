# Proposal: narrow the password-free sudo on the production host (OPS-1)

Status: proposal. Nothing here has been applied; the founder applies it by
hand, following the steps below. Written 2026-12-10, after the move to `karb`.

The host runs **sudo-rs 0.2.13-0ubuntu1.3** (not classic sudo) on Ubuntu
26.04 with systemd 259. Everything below was checked against that exact
sudo-rs package in a disposable `ubuntu:26.04` container
(`deploy/test-ops-sudo-rs.sh`; the container was arm64, the host's
architecture does not change sudoers parsing). Where classic sudo behaves
differently it does not matter here.

## What is granted today (as reported 2026-12-10)

| File | Grant |
|---|---|
| `/etc/sudoers.d/91-bm-ops` | `bm`: NOPASSWD `/usr/local/sbin/ground-ctl, /usr/bin/journalctl` (and, through the `sudo` group, `(ALL:ALL) ALL` with a password) |
| `/etc/sudoers.d/80-backup-pull` | `backup-pull`: NOPASSWD `/usr/local/sbin/karbaft-backup-send` (an SSH forced command) |

Anyone who gets a shell as `bm` (a stolen SSH key, an agent session, a
compromised laptop) can use these without knowing bm's password. That is the
threat this proposal closes.

## Findings

### 1. NOPASSWD `journalctl` with no argument list: unsafe (confirmed)

A command in sudoers without an argument list allows **any** arguments
(confirmed under sudo-rs: `sudo -n journalctl -n 1 --no-pager` and any
other options run as root).

- **Pager escape.** `sudo journalctl` on a terminal starts `less` as root, and
  `!sh` in less is a root shell (the classic GTFOBins entry). systemd 247 and
  later (the host has 259) start less in *secure mode* (`LESSSECURE=1`, which
  disables `!`, `|`, `v` and log files) when the effective uid differs from
  the login session's owner, which is the case under sudo, and also when the
  owner cannot be determined. So on this host the `!sh` escape is closed by
  default. The pager is not the only problem:
- **Arbitrary root file write**: `--cursor-file=FILE` writes the cursor to
  any path as root, so a file under `/etc/sudoers.d/` or `/etc/shadow` can be
  created or clobbered: a denial of service at least. (Not reproduced in the
  container, which has no journal to write a cursor for.)
- **Destroying the evidence**: `--vacuum-time=1s` / `--vacuum-size=1` deletes
  the archived journal, including sudo's own log lines; `--rotate`,
  `--flush`, `--relinquish-var` change journald's state.
- **Reading anything journald holds**, for every unit and user, and
  `--file=`/`--directory=`/`--root=`/`--image=` point it at other files or
  disk images (`--image` mounts the image as root).
- `--setup-keys` and `--update-catalog` write under `/var`.

**Would a sudoers argument pattern with `--no-pager` fix it?** Partly.
journalctl checks `--no-pager` before it looks at `SYSTEMD_PAGER` or `PAGER`,
and no later option turns paging back on: `-e`/`--pager-end` only changes
where the pager would start, so with `--no-pager` present it starts none.
`SYSTEMD_PAGER` set by the caller does not even get through sudo
(`env_reset`, below). So `journalctl --no-pager *` does stop the pager (and
sudo-rs's visudo accepts that line). But the `*` still lets every other
option through (`--cursor-file`, `--vacuum-*`, `--image`, ...), and sudoers
wildcards cannot express "only these options". **Conclusion: the grant must
go, not be patched.** Reading logs moves to `karbaft-ops logs`, which runs
journalctl itself with a fixed option list and masks personal data.

### 2. NOPASSWD `ground-ctl` (and `karb-ctl`, should it ever get the same grant): unsafe (confirmed)

`ground-ctl` is `karb-ctl` before the rename (identical apart from names),
so this holds for both. What it lets a password-less `bm` do:

- **Read any file as root** (confirmed): `provision`, `upgrade`, `deploy` and
  `hub-upgrade` take a binary path and copy it, as root, into
  `/usr/local/lib/karb/versions/` (or `hub/versions/`) with mode **0755**,
  where it stays forever ("versions are immutable"). Pointing it at
  `/etc/shadow`, `/etc/bale-hub/bale.token`, `/etc/karb/<site>.toml` or an SSH
  host key leaves a world-readable copy. `restore <site> <file>` likewise
  reads any file as root (it must start with `SQLite format 3` to be used).
- **Run any code as the site** (confirmed): the copied binary then runs
  under the site's unit, with its database (personal data), its config and
  its provider keys (SMS, payments, AI) as credentials, and network access.
  `hub-upgrade` does the same for the Bale hub and its bot token.
- **Change the business** (confirmed): `exec <site> -- <anything>` passes
  arbitrary arguments to the site binary: `wallet topup` (credit), `user
  set-password` (take over the admin account), `data put` (edit any row),
  `pack apply`, `wallet prices set`. (Under sudo-rs today:
  `sudo -n ground-ctl exec karbaft -- wallet topup 1` runs without a
  password.)
- **Replace or take down data**: `restore` swaps the live database for any
  SQLite file, `rollback` and `upgrade` switch versions and databases,
  `remove` stops a site. (Nothing deletes a database; old ones are moved
  aside.)
- **Not root code execution** (refuted): every binary the tool starts runs
  under systemd with `DynamicUser=yes` (`karb@.service`,
  `karb-backup@.service`, `karb-hub.service`, and the `systemd-run`
  calls in `run_as_site` and `hub_reports`, all with `NoNewPrivileges`,
  `ProtectSystem=strict`, `ProtectHome`). Root itself only copies, links,
  moves and checksums files.
- **Environment variables** (refuted): the script reads `SYSTEMCTL`,
  `SYSTEMD_RUN`, `CURL`, `KARB_ETC`, `KARB_LIB`, `KARB_STATE`,
  `REQUIRE_ROOT` and more from its environment; with control of those it
  would run any program as root. Ubuntu's `/etc/sudoers` sets
  `Defaults env_reset` and `secure_path`, sudo-rs resets the environment in
  any case, and it refuses `sudo VAR=value cmd` for a rule that is not `ALL`
  (confirmed: `sudo -n FOO=1 ground-ctl status` → "you are not allowed to set
  the following environment variables: FOO"; a `FOO`, `PATH` or
  `LD_PRELOAD` exported before `sudo` does not reach the command, which sees
  `secure_path`). `karbaft-ops` does not depend on this: it re-executes
  itself under `env -i`.

### 3. `80-backup-pull`: fine, with one tightening

The account can only run `karbaft-backup-send`, as a forced SSH command, so
the remote side cannot choose arguments, and the environment reset drops
`SSH_ORIGINAL_COMMAND` before the script runs. But a sudoers command with no
argument list allows any arguments (confirmed under sudo-rs:
`sudo -n karbaft-backup-send --any arg` runs). With `""` appended, sudo-rs
itself refuses every argument (confirmed: no arguments runs; `--any arg` and
even a single empty argument are refused with "I'm sorry backup-pull").
The script itself is not in this repo and was not reviewed here: it should
take no arguments, read no environment variable and send only the newest
backup file.

### 4. sudo-rs specifics

- **Syntax used here is supported.** sudo-rs 0.2.13's visudo accepts
  `Defaults!/usr/local/sbin/karbaft-ops env_reset`, a command with `""`, and
  `Cmnd_Alias`; it rejects unknown settings ("unknown setting"), so a typo
  fails the check instead of being ignored. `env_reset` is sudo-rs's
  behaviour anyway; the `Defaults!` line only documents it and costs
  nothing. `sudo -n` (no prompt) works.
- **Credential cache is per terminal session.** After the founder types the
  password, the cached credential is reused only by later `sudo` calls in
  the same terminal session (same tty and session leader). Confirmed:
  reused in the same pty; **not** reused by a child detached from the
  terminal (`setsid`), by a process without a terminal (an SSH command
  without `-t`, an automation), or by a new session that gets the same
  `/dev/pts/0` number. Without a terminal, sudo-rs does not cache at all
  (`printf pw | sudo -S -v` then `sudo -n` in the same shell still asks).
  The one way to reuse it is to run in that same terminal session, so: after
  a password-gated step (rollback, release), run `sudo -k` before leaving
  the terminal, and do not hand that terminal to an agent.
- `sudo -l -n` lists `(root) NOPASSWD: /usr/local/sbin/karbaft-ops` next to
  `(ALL : ALL) ALL`; `sudo -n -s` and `sudo -n -i` are refused.

## The new `/etc/sudoers.d/91-bm-ops`

```sudoers
# /etc/sudoers.d/91-bm-ops: what bm may run as root without a password.
# Only the fixed operations of karbaft-ops (deploy/karbaft-ops in the repo;
# deploy/SUDOERS-PROPOSAL.md). Everything else, ground-ctl, karb-ctl and
# journalctl included, needs bm's password.
Defaults!/usr/local/sbin/karbaft-ops env_reset
bm ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-ops
```

And `/etc/sudoers.d/80-backup-pull`:

```sudoers
# /etc/sudoers.d/80-backup-pull: the off-host backup pull. "" = no arguments.
backup-pull ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-backup-send ""
```

The diff (the old files' exact text may differ in spacing):

```diff
-bm ALL=(root) NOPASSWD: /usr/local/sbin/ground-ctl, /usr/bin/journalctl
+Defaults!/usr/local/sbin/karbaft-ops env_reset
+bm ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-ops
-backup-pull ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-backup-send
+backup-pull ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-backup-send ""
```

No argument list is given for `karbaft-ops` on purpose: the wrapper validates
its own arguments strictly, and a sudoers pattern could only be looser. Both
files pass sudo-rs's `visudo -c -f`.

What the container run showed with these files in place (sudo-rs 0.2.13,
the real `karbaft-ops`, a stub `karb-ctl`):

| As | Command | Result |
|---|---|---|
| bm | `sudo -n /usr/local/sbin/karbaft-ops status` (and `hub-status`, `metrics`, `logs`, `smoke v0.12.0`, `site-status`, `wallet-show`, `audit-verify`) | runs, no password |
| bm | `sudo -n karbaft-ops status` | runs (found through `secure_path`) |
| bm | two `backup`s at once, then a third | first runs; second "another backup is running" (exit 4, real `flock`); third "the newest backup is under 10 minutes old" (exit 4) |
| bm | `karbaft-ops exec karbaft -- wallet topup 1`, `logs karb 99999`, `smoke "v1;id"` | refused by the wrapper (exit 2) |
| bm | `LD_PRELOAD=… BASH_ENV=… PATH=/tmp:… sudo -n karbaft-ops status` | runs normally, none of it applied |
| bm | `sudo -n SYSTEMCTL=/tmp/x karbaft-ops status` | refused by sudo-rs |
| bm | `sudo -n journalctl …`, `sudo -n ground-ctl …`, `sudo -n karb-ctl …`, `sudo -n -s` | "interactive authentication is required" |
| bm | `/usr/local` made group-writable; a version binary owned by bm; the site link pointed at `/tmp` | refused by the wrapper (exit 3), with the path named |
| backup-pull | `sudo -n karbaft-backup-send` / `… --any arg` | runs / refused |
| root | revert (below), then `sudo -n ground-ctl status` as bm | runs again: the revert works |

Every `karbaft-ops` run, refused or not, appeared in syslog as
`karbaft-ops: caller=bm op=… result=…` (refusals of the base install
check, which happen before the logger itself is trusted, go to stderr only).

### What this costs

- **Rollback during the 7-day window** still works: `sudo ground-ctl ...`
  and `sudo karb-ctl ...` keep working with bm's password (`(ALL:ALL) ALL`).
  Nothing is lost; it is one password prompt.
- **Releases** (`karb-ctl upgrade` / `hub-upgrade` from a release script
  using `sudo -n`) need the password too. That is deliberate: a password-free
  release path is the planned signed-manifest mechanism, not a sudo grant
  (see deploy/README.md, "karbaft-ops").
- Scripts that read logs with `sudo -n journalctl ...` switch to
  `sudo -n /usr/local/sbin/karbaft-ops logs <karb|hub|backup> <minutes> warning`.

## Install and verify (the founder, on the host)

**Before you start, make sure you cannot lock yourself out:**

1. Open **two** SSH sessions. In the second, run `sudo -s` (password) and
   leave that root shell open until step 6 has passed. A root shell does not
   depend on sudoers, so any mistake can be undone from it.
2. Know the last resorts, in order: the hosting provider's web console (VNC
   or serial console in the provider's panel; log in as root or as bm and use
   the root shell), `pkexec` (only if polkit is installed and an admin agent
   can answer; on a headless server it usually cannot, so do not count on
   it), and the provider's rescue mode (boot a rescue system, mount the disk,
   restore the files saved in step 3 from `/root/`).

```sh
# 0. Copy deploy/karbaft-ops from the merged PR to the host (scp to ~), then:
sudo install -o root -g root -m 0755 ~/karbaft-ops /usr/local/sbin/karbaft-ops
ls -ld / /usr /usr/local /usr/local/sbin /usr/local/sbin/karbaft-ops /usr/local/sbin/karb-ctl \
       /usr/local/lib/karb /usr/local/lib/karb/sites /usr/local/lib/karb/versions /etc/karb /etc/karb/instances
#    every line: owner root, no 'w' in the group or other columns

# 1. Try it with the password, before changing sudoers. Any "refused: <path>"
#    names the path to fix (or report it: do not loosen the check).
sudo /usr/local/sbin/karbaft-ops status
sudo /usr/local/sbin/karbaft-ops metrics
sudo /usr/local/sbin/karbaft-ops logs karb 10 warning
sudo journalctl -t karbaft-ops -n 6 --no-pager     # the invocations are logged

# 2. (in the root shell from the second session from here on)
# 3. Keep the old files, outside sudoers.d (#includedir would read a copy inside it)
cp -p /etc/sudoers.d/91-bm-ops /root/91-bm-ops.before-ops1
cp -p /etc/sudoers.d/80-backup-pull /root/80-backup-pull.before-ops1

# 4. Write the new files to /root, check each, then install them
cat >/root/91-bm-ops.new <<'EOF'
# /etc/sudoers.d/91-bm-ops: what bm may run as root without a password.
# Only the fixed operations of karbaft-ops (deploy/karbaft-ops in the repo;
# deploy/SUDOERS-PROPOSAL.md). Everything else, ground-ctl, karb-ctl and
# journalctl included, needs bm's password.
Defaults!/usr/local/sbin/karbaft-ops env_reset
bm ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-ops
EOF
cat >/root/80-backup-pull.new <<'EOF'
# /etc/sudoers.d/80-backup-pull: the off-host backup pull. "" = no arguments.
backup-pull ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-backup-send ""
EOF
visudo -c -f /root/91-bm-ops.new && visudo -c -f /root/80-backup-pull.new   # both: "parsed OK"
install -o root -g root -m 0440 /root/91-bm-ops.new /etc/sudoers.d/91-bm-ops
install -o root -g root -m 0440 /root/80-backup-pull.new /etc/sudoers.d/80-backup-pull
visudo -c                                                                     # "/etc/sudoers: parsed OK"
```

```sh
# 5. As bm, in the FIRST session, with no cached password:
sudo -k
sudo -l -n                                   # (root) NOPASSWD: /usr/local/sbin/karbaft-ops
sudo -n /usr/local/sbin/karbaft-ops metrics  # works, no password
sudo -n /usr/local/sbin/karbaft-ops exec karbaft || echo "refused ($?)"   # 2: the wrapper refuses
sudo -n journalctl -n 1 --no-pager || echo refused                      # interactive authentication is required
sudo -n /usr/local/sbin/ground-ctl status || echo refused               # the same
sudo true                                    # the password still works for everything else

# 6. The next off-host backup pull must still succeed (check it once).
#    Then close the root shell.
```

## How to revert

From the root shell (or `sudo` with the password, or the provider console):

```sh
install -o root -g root -m 0440 /root/91-bm-ops.before-ops1 /etc/sudoers.d/91-bm-ops
install -o root -g root -m 0440 /root/80-backup-pull.before-ops1 /etc/sudoers.d/80-backup-pull
visudo -c
# optional: the wrapper is harmless without its grant, but it can go too
rm /usr/local/sbin/karbaft-ops /run/karbaft-ops-backup.lock
```

The revert was run in the container: afterwards `sudo -n ground-ctl status`
works for bm again. If sudo itself refuses to start (a broken file got in
despite `visudo -c`), use the open root shell or the provider's console to
put the saved files back; in rescue mode the files are under
`<mounted root>/root/`.
