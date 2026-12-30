# A shorter upgrade: two changes, built and measured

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

**On the server, by the founder's hand**, from a checkout that has the change. First see that the server has the file this change was made from; if the sum is another one, stop:

```
sha256sum /usr/local/sbin/karb-ctl    # must be 4e5b668067087c7497050b91fda6767976512b580a7154e4a971ef8f11b172b7
```

The two commands:

```
sudo cp -p /usr/local/sbin/karb-ctl /root/karb-ctl.before
sudo install -o root -g root -m 0755 deploy/karb-ctl /usr/local/sbin/karb-ctl
```

Afterwards the sum is `8eece0ace8f360692c2a54345b50e68536769d0eb5f02c684cacdfc25a9be962`. The way back:

```
sudo install -o root -g root -m 0755 /root/karb-ctl.before /usr/local/sbin/karb-ctl
```

No site is restarted by this. It works from the next upgrade on.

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
5. With A the disk is quiet at the stop, so this should become rare. It is worth building only if the warning still shows after A is on the server.
