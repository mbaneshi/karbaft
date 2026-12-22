# Restore proof: what a backup brings back

A site is one binary and one SQLite file. `karb backup` copies that file;
`karb-ctl restore` puts a copy back. This page says what the automated test
proves about that pair, what a site keeps outside its database, and how an
operator brings each of those back. Reference for the commands:
`deploy/README.md`, "Backup and restore (H0-6)".

## What the test proves

`crates/server/tests/restore_proof.rs` builds a site (an industry pack, two
posts, a FAQ item, a lead, a changed setting, a dashboard user, an uploaded
file), backs it up with the code behind `karb backup`, puts the backup file
into an empty data directory the way `karb-ctl restore` does, and starts a
second site on it. It runs in CI on every build variant. It shows:

1. **The backup file is the database.** Every table, index and trigger of
   the site is in the file, with the same rows in the same order (about 120
   tables on the full build).
2. **Starting on the restored file changes one row.** The heartbeat (the
   time of the last write probe) is rewritten. No migration runs and no
   event is appended when the binary is the one that took the backup.
3. **The restored site is the same site.** The audit chain verifies and ends
   at the same sequence number and hash; records and settings read back
   equal through the API; the owner signs in with the same password; `/`,
   `/blog` and a post's page are the same HTML, byte for byte; an
   unpublished post is served by neither site.
4. **The site's definition is the same.** `karb home export` of the original
   before the backup and of the restored site gives the same files, byte for
   byte, `HEAD.json` included.
5. **Uploaded files are not in the backup.** On the restored site a file is
   listed, and its download answers `404` until the storage directory is
   copied; after the copy and a restart it serves the same bytes. Site
   images behave the same way.
6. **The engine's config and a theme override are not in the backup.** The
   restored site starts with the engine off and the built-in theme until
   `engine/` and `themes/` are copied.
7. **The restored site is the site at backup time.** A post written later is
   not there. A session that was open at backup time is open again, even if
   it was signed out afterwards.

Not covered by the test: a restore onto a different version of the binary,
the S3 storage backend, `karb-ctl` itself (its own test is
`deploy/test-ctl.sh`), and `karb-offsite`.

## What comes back, and what to copy separately

| What | Comes back with `karb-ctl restore`? | Where it lives | How to bring it back today |
|---|---|---|---|
| Pages, posts, records of every module, settings, enabled modules | Yes | `karb.db` | The restore |
| Dashboard users, password hashes, roles, open sessions | Yes | `karb.db` | The restore. To close sessions that were ended after the backup, change the password or sign out again |
| Audit chain (event log) | Yes, up to the backup | `karb.db` | The restore; check with `audit verify` |
| Wallet, ledger, payment records, outbox, job state | Yes, as of the backup | `karb.db` | The restore. Payments and messages after the backup are not in it: compare with the payment provider's records |
| File list (names, sizes, owners, share links) | Yes | `karb.db` | The restore |
| Uploaded files and site images (local storage) | **No** | `<data_dir>/storage` (or `[storage] local_dir`) | Copy the directory from your own copy, owned like the data directory, while the site is stopped |
| Uploaded files (S3 storage) | Not needed: they stay in the bucket | The bucket named in `[storage.s3]` | Nothing, if the config and the secret key are back (not verified by the test) |
| Storage signing key | **No**; a new one is made at start | `<data_dir>/storage/signing.key` | Comes with the storage directory. With a new key, download addresses signed before the restore stop working; new ones are fine |
| Engine config, workflows, prompts | **No** | `<data_dir>/engine/` | Copy the directory; restart |
| Theme override | **No** | `<data_dir>/themes/active/` | Copy the directory; restart |
| Site config (address, providers, storage, `[apps]`, tokens written in it) | **No** | `/etc/karb/<site>.toml` (0600 root) | Keep a private copy; put it back before starting the site |
| Provider keys (`[[sms]] key_file`, `[storage.s3] secret_key_file`, `[control_room] signing_key_file`) | **No** | `/etc/karb/<site>.d/` (0700 root) | Keep a private copy, or issue new keys at the provider |
| Browser apps mounted by `[apps]` | **No** | The directories named in `[apps]` (the example config puts them in `<data_dir>/apps/`) | Deploy them again, or copy the directory |
| The binary and the version the site is pinned to | **No** | `/usr/local/lib/karb/versions/`, `/usr/local/lib/karb/sites/<site>` | `karb-ctl provision <site> <binary> <label>` with the release the backup was taken on |
| Site list, route, units, timers | **No** | `/etc/karb/instances`, `/etc/karb/ctl.env`, the reverse proxy's route file, systemd units | `karb-ctl provision` writes the route and units from the `instances` line |
| Off-site settings | **No** | `/etc/karb/offsite.env`, `/etc/karb/offsite.pub.asc`; the private key is with the operator | Install again (`deploy/README.md`, "Off-site copy") |
| Time of the last backup shown on the dashboard | **No**: the mark is written after the copy | `karb.db`, `backup_mark` | The next backup sets it |
| Counters held in memory (sign-in and form limits, visits not yet written) | No, as after any restart | The running process | Nothing to do |

Three things follow from "the database as of the backup":

- **Erasures are undone.** A lead erased after the backup is in the restored
  database. Run the erasures made since the backup again.
- **Queued messages are as they were.** A message that was waiting in the
  outbox at backup time and went out afterwards is waiting again (read from
  the code, not exercised by the test).
- **The retention sweep runs at start**, so rows past their retention date
  are removed again on the restored site (read from the code, not exercised
  by the test).

## Recovery point

`karb-backup@<site>.timer` takes one backup a night (03:30, up to 30 minutes
later) and keeps 30 days. A restore from it loses the database writes made
since that backup: up to a day. `karb-ctl backup <site>` takes one at any
moment, and `karb-ctl upgrade` takes one before every upgrade.

`karb-offsite` (04:30) sends the newest nightly backup off the host,
compressed and encrypted to the operator's public key, and refuses a backup
older than 26 hours. It protects the database against the loss of the host.
It sends the database only: the storage directory, the config and the keys
need their own copy.

## Restore drill

Do it on a spare host or a spare site name, not on the live site.

1. **Record the original.** On the live site:
   `sudo karb-ctl exec <site> -- audit verify --config /etc/karb/<site>.toml`
   and keep the line it prints (`ok: <rows> events, head seq <n> hash <hex>`).
   Take a backup: `sudo karb-ctl backup <site>`.
2. **Prepare the target.** Add the site's line to `/etc/karb/instances`, put
   the config at `/etc/karb/<site>.toml` and the provider keys in
   `/etc/karb/<site>.d/`, then `sudo karb-ctl provision <site> ./karb <label>`
   with the same release.
3. **Restore the database.**
   `sudo karb-ctl restore <site> /path/to/karb-<time>.db`. It keeps the
   previous database as `karb.db.before-<time>`, starts the site and waits
   for `/readyz`.
4. **Copy what is beside the database.** Stop the site
   (`sudo systemctl stop karb@<site>`), copy `storage/`, and `engine/` and
   `themes/` where the site has them, into `/var/lib/private/karb/<site>/`,
   give them the owner of that directory, and start the site.
5. **Check.** `audit verify` prints the line recorded in step 1 (for a
   backup taken later, the same or a higher `seq`); the home page and the
   dashboard load; an uploaded file downloads; `sudo karb-ctl smoke <site>`
   passes.
6. **Write down** the date, the backup used, how long it took and anything
   that had to be copied by hand.
