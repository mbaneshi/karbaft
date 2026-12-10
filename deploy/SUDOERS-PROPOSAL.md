# Proposal: narrow the password-free sudo on the production host (OPS-1)

Status: proposal. Nothing here has been applied; the founder applies it by
hand, following the steps below. Written 2026-12-10, after the move to `karb`.

## What is granted today (as reported 2026-12-10)

| File | Grant |
|---|---|
| `/etc/sudoers.d/91-bm-ops` | `bm`: NOPASSWD `/usr/local/sbin/ground-ctl, /usr/bin/journalctl` (plus `(ALL:ALL) ALL` with a password, from elsewhere) |
| `/etc/sudoers.d/80-backup-pull` | `backup-pull`: NOPASSWD `/usr/local/sbin/karbaft-backup-send` (an SSH forced command) |

Anyone who gets a shell as `bm` (a stolen SSH key, an agent session, a
compromised laptop) can use these without knowing bm's password. That is the
threat this proposal closes.

## Findings

### 1. NOPASSWD `journalctl` with no argument list: unsafe (confirmed)

A command in sudoers without an argument list allows **any** arguments.

- **Pager escape.** `sudo journalctl` on a terminal starts `less` as root, and
  `!sh` in less is a root shell (the classic GTFOBins entry). systemd 247 and
  later start less in *secure mode* (`LESSSECURE=1`, which disables `!`, `|`,
  `v` and log files) when the effective uid differs from the login session's
  owner, which is the case under sudo, and also when the owner cannot be
  determined. So on a current systemd this escape is closed by default; on an
  older one it is a root shell. The host's systemd version was not checked
  from here (`systemctl --version` tells). Either way, the pager is not the
  only problem:
- **Arbitrary root file write**: `--cursor-file=FILE` (systemd 242 and later)
  writes the cursor to any path as root, so `/etc/sudoers.d/zz` or
  `/etc/shadow` can be created or clobbered: a denial of service at least.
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
(`env_reset`, below). So `journalctl --no-pager *` does stop the pager. But
the `*` still lets every other option through (`--cursor-file`, `--vacuum-*`,
`--image`, ...), and sudoers wildcards cannot express "only these options".
**Conclusion: the grant must go, not be patched.** Reading logs moves to
`karbaft-ops logs`, which runs journalctl itself with a fixed option list.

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
  `pack apply`, `wallet prices set`.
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
- **Environment variables** (refuted under the defaults): the script reads
  `SYSTEMCTL`, `SYSTEMD_RUN`, `CURL`, `KARB_ETC`, `KARB_LIB`, `KARB_STATE`,
  `REQUIRE_ROOT` and more from its environment; with control of those it
  would run any program as root. Sudo's default `env_reset` (Debian and
  Ubuntu ship it) passes only a short fixed list (`TERM`, `PATH` replaced by
  `secure_path`, `HOME`, `LOGNAME`, `USER`, `SHELL`, `MAIL`, `SUDO_*`), and
  `sudo VAR=value cmd` is refused unless the matching rule is `ALL` or carries
  `SETENV`; the NOPASSWD rule is neither. This holds only while there is no
  `Defaults !env_reset`, no `env_keep +=` naming one of those variables and no
  `SETENV` tag: check with `sudo -l` (it prints the effective Defaults).
  `karbaft-ops` does not depend on it: it re-executes itself under `env -i`.

### 3. `80-backup-pull`: fine, with one tightening

The account can only run `karbaft-backup-send`, as a forced SSH command, so
the remote side cannot choose arguments, and `env_reset` drops
`SSH_ORIGINAL_COMMAND` before the script runs. But a sudoers command with no
argument list allows any arguments: if the forced command ever lets
arguments through, the script receives them. Add `""` so sudo itself refuses
any argument. The script itself is not in this repo and was not reviewed
here: it should take no arguments, read no environment variable and send only
the newest backup file.

## The new `/etc/sudoers.d/91-bm-ops`

```sudoers
# /etc/sudoers.d/91-bm-ops: what bm may run as root without a password.
# Only the fixed, read-mostly operations of karbaft-ops (deploy/karbaft-ops
# in the repo; deploy/SUDOERS-PROPOSAL.md). Everything else, ground-ctl,
# karb-ctl and journalctl included, needs bm's password.
Defaults!/usr/local/sbin/karbaft-ops env_reset
bm ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-ops
```

The diff (the old file's exact text may differ in spacing):

```diff
-bm ALL=(root) NOPASSWD: /usr/local/sbin/ground-ctl, /usr/bin/journalctl
+Defaults!/usr/local/sbin/karbaft-ops env_reset
+bm ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-ops
```

And `/etc/sudoers.d/80-backup-pull`:

```diff
-backup-pull ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-backup-send
+backup-pull ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-backup-send ""
```

No argument list is given for `karbaft-ops` on purpose: the wrapper validates
its own arguments strictly, and a sudoers pattern could only be looser.
Both files pass `visudo -cf`.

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

## Install (the founder, on the host)

Keep a second SSH session open with a root shell (`sudo -s`) until the last
step passes, so a mistake can be undone without sudo.

```sh
# 0. From a checkout of the merged PR, copy the wrapper over (scp), then on the host:
sudo install -o root -g root -m 0755 ./karbaft-ops /usr/local/sbin/karbaft-ops
ls -ld / /usr /usr/local /usr/local/sbin /usr/local/sbin/karbaft-ops /usr/local/sbin/karb-ctl /etc/karb /etc/karb/instances
#    every line: owner root, no 'w' in the group or other columns

# 1. Try it with the password, before changing sudoers
sudo /usr/local/sbin/karbaft-ops status
sudo /usr/local/sbin/karbaft-ops metrics
sudo /usr/local/sbin/karbaft-ops logs karb 10 warning
sudo journalctl -t karbaft-ops -n 6 --no-pager     # the invocations are logged

# 2. Keep the old files, outside sudoers.d (#includedir would read a copy inside it)
sudo cp -p /etc/sudoers.d/91-bm-ops /root/91-bm-ops.before-ops1
sudo cp -p /etc/sudoers.d/80-backup-pull /root/80-backup-pull.before-ops1

# 3. Write the new 91-bm-ops to a temporary file, check it, install it
sudo tee /root/91-bm-ops.new >/dev/null <<'EOF'
# /etc/sudoers.d/91-bm-ops: what bm may run as root without a password.
# Only the fixed, read-mostly operations of karbaft-ops (deploy/karbaft-ops
# in the repo; deploy/SUDOERS-PROPOSAL.md). Everything else, ground-ctl,
# karb-ctl and journalctl included, needs bm's password.
Defaults!/usr/local/sbin/karbaft-ops env_reset
bm ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-ops
EOF
sudo visudo -cf /root/91-bm-ops.new
sudo install -o root -g root -m 0440 /root/91-bm-ops.new /etc/sudoers.d/91-bm-ops

# 4. The same for 80-backup-pull
printf '%s\n' 'backup-pull ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-backup-send ""' | sudo tee /root/80-backup-pull.new >/dev/null
sudo visudo -cf /root/80-backup-pull.new
sudo install -o root -g root -m 0440 /root/80-backup-pull.new /etc/sudoers.d/80-backup-pull

# 5. Check the whole configuration, then test without the cached password
sudo visudo -c
sudo -k
sudo -n /usr/local/sbin/karbaft-ops metrics           # works, no password
sudo -n journalctl -n 1 --no-pager || echo refused     # refused: a password is required
sudo -n /usr/local/sbin/ground-ctl status || echo refused   # refused
sudo -n /usr/local/sbin/karbaft-ops exec karbaft || echo refused   # the wrapper refuses (exit 2)
sudo -l                                                 # lists only karbaft-ops as NOPASSWD
```

The next backup pull (from the off-host machine) must still succeed; check
it once after step 4.

## How to revert

With the root shell from the second session (or `sudo` with the password):

```sh
sudo install -o root -g root -m 0440 /root/91-bm-ops.before-ops1 /etc/sudoers.d/91-bm-ops
sudo install -o root -g root -m 0440 /root/80-backup-pull.before-ops1 /etc/sudoers.d/80-backup-pull
sudo visudo -c
# optional: the wrapper is harmless without its grant, but it can go too
sudo rm /usr/local/sbin/karbaft-ops
```

If sudo itself is broken (a bad file got in despite `visudo -cf`), use the
open root shell, or the provider's console as root, to put the saved files
back.
