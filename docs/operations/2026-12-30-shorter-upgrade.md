# A shorter upgrade: two changes, built and measured

**Corrected on 30 December:** the gain of A below is that of dev's `karb-ctl`. On the server's older file it is smaller, see "The file for the server".

Each stands on dev `52a085423` as one commit. The branches exist only on the machine that made them, so the commits are here as patches: `git am docs/operations/patches/<file>`.

| | Branch and commit | Patch |
|---|---|---|
| A. `karb-ctl`: a `sync` before the stop | `claude/upgrade-sync-first` caf166d82 | `2026-12-30-karb-ctl-sync-first.patch` |
| B. The triggers in one write (kernel, F reads it) | `claude/triggers-one-write` 7be71c2dc | `2026-12-30-triggers-one-write.patch` |

## Measured

v0.18.51 to v0.18.52 with the real `karb-ctl`, a made-up site, and a disk held to 30 MB/s and 200 writes a second. Three runs each, one at a time, all within 0.5 s of each other. Compare the rows, not the seconds.

| Site away, mean | Today | A | B | A and B |
|---|---|---|---|---|
| An upgrade with triggers to make (once per site) | 14.0 s | 6.9 s | 8.8 s | **1.6 s** |
| Every other upgrade | 8.8 s | **1.5 s** | 8.8 s | 1.5 s |

With A the site stays up about 7 s longer before the stop: that is the same writing, done earlier.

## A. karb-ctl

- `cmd_upgrade` and `cmd_upgrade_release` both get the line. In the second the program is installed beforehand, so it will usually have little to write. That path was tested, not timed.
- If the disk takes no writes, the upgrade is refused and the site keeps running.
- `deploy/test-ctl.sh` is green with six new checks; the check of the order turns red without the line. shellcheck is clean.

These numbers are for the `karb-ctl` of dev. The server runs an older one; see below.

## The file for the server

The server's `karb-ctl` is that of `f43a9cb84` (23 December). `patches/karb-ctl-server-f43a9cb84-sync` is that file with the one line in `cmd_upgrade` and nothing else. `upgrade-release` does not exist in it. That version's own `deploy/test-ctl.sh` is green with the three new checks, which turn red without the line.

**It brings less there than on dev.** The same rebuild, without triggers to make:

| Site away | Without the line | With it |
|---|---|---|
| the disk is quiet when the upgrade begins | 1.5 s | 1.5 s |
| the system is already writing the new programs out | **4.8 s** | **1.4 s** |

- In the second case the stop alone took 3.5 s, with the warning "a write held the database turn for more than a second", as in the server's log. This is the slow stop that could not be reproduced before. That it is what happened on the server is likely, not proved.
- The big gain above, 8.8 to 1.5 s, comes from dev's newer file: it waits for the whole disk during the backup (`add_sum`), while the site is away. **So the newer file must not go to the server without the line of A**: it would make an upgrade longer.
- Three runs each for the first row, four for the second, all within 0.1 s.

**The founder's commands**, from a checkout of `claude/steward-docs-1`. First the sum; if it is another one, stop:

```
sha256sum /usr/local/sbin/karb-ctl
# e5c226c98b427f2a8399b0ca9c430b9629791f5ff60faa0bc8c3d0a727a22ac6
```

```
sudo cp -p /usr/local/sbin/karb-ctl /root/karb-ctl.before
sudo install -o root -g root -m 0755 docs/operations/patches/karb-ctl-server-f43a9cb84-sync /usr/local/sbin/karb-ctl
```

Afterwards the sum is `801e657d44280cd3f965c2392bedd5eab7ecbd3591f7a0a502d3bf5c2520856f`. The way back:

```
sudo install -o root -g root -m 0755 /root/karb-ctl.before /usr/local/sbin/karb-ctl
```

No site is restarted by this. It works from the next upgrade on.

### What the other 1,150 lines change for a site that only uses `upgrade`

1. **The backup carries the `brand` folder.** The server's file leaves it out, so a site's brand files are in none of its backups. This is the one that matters now.
2. The backup, the switch of the version and the return after a failure are written to the disk before the next step, so a power cut leaves no half file. An upgrade also refuses to start on one that was cut short, and installs a unit that undoes it before a start.
3. The rest is new commands (`home`, `upgrade-release`, `care`, more for `set-host` and `status`) that `upgrade` does not use.

## B. The triggers

- There are 126, three for each of 42 record types in karbaft.ir's build. Each was a write of its own; now they are one transaction, made after all tables exist.
- **Killed in the middle:** the program was killed at 30 moments of its first start. The old way left anything from 0 to 126 triggers. The new way left 0 or 126, never a part. After the next start all 126 were there both ways, and the database was whole.
- When nothing is missing, it takes no write lock, so a command typed beside a running site does not wait for it.
- Kernel: `entity` no longer calls `shape_stamp`; the circle goes from 17,948 to 17,947 lines. No new name in `core::sdk`.
- Green: all of `karb-core` (1,321 tests), clippy on it, and the three stamp tests on a real site. The rest of the workspace was not run.

One thing for F: if a later release adds a record type, its triggers are made in a transaction that begins with a read. Another program writing at that very moment would make the start fail once, and systemd starts it again after two seconds. Taking the write lock from the beginning would avoid that, at the price of a lock at every start.

## C. "analytics flush at shutdown failed", on paper

1. The counts live in memory and are written every 60 s. If the write at the stop fails, up to about a minute of page views is lost. The visit figures (`bazdid`) are a second write with the same risk; sessions already stored are picked up again at the next start.
2. The write now comes last, after the port has closed, so every second it waits is a second the site is away.
3. Better: on the stop signal, write both once while the port is still open. That usually takes everything, and a slow disk costs no visitor anything.
4. Then close the port, let open requests end with a deadline, and write the small rest. If that fails, try again for a few seconds before giving up; a failed write already puts its counts back in memory.
5. With the line of A the disk is quiet at the stop, so this should become rare. It is worth building only if the warning still shows after the line is on the server.
