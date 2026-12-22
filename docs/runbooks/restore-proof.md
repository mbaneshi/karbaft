# Restore proof: what comes back, and what to do afterwards

For an operator restoring a site, or rehearsing it. The command reference is
`deploy/README.md`, "Backup and restore (H0-6)".

## What a backup is

Two files with the same time in their names, in
`/var/lib/private/karb-backups/<site>/`:

- `karb-<time>.db`: the whole database.
- `karb-<time>.files.tar`: `storage/` (uploaded files, site images and the
  storage signing key), `engine/`, `themes/` and `apps/` from the site's data
  directory. Unfinished uploads are left out, and links are not carried.

Only those four directories and the database are carried. Anything else in the
data directory, such as set-aside copies (`themes.before-*`, `themes.frozen-*`)
or a `put-backups` folder, is not: copy it yourself if you want to keep it.
The site serves its theme override from `themes/active`.

The database is copied first and the files right after it. A file deleted
while the backup was being taken may be listed without its content; a file
uploaded meanwhile may be present without being listed.

## What a restore gives back

| What | With `karb-ctl restore`? |
|---|---|
| Pages, posts, records of every module, settings, enabled modules | Yes, as of the backup |
| Dashboard users, password hashes, roles, verified phones, sessions | Yes, as of the backup (see "After a restore") |
| Audit chain | Yes, up to the backup |
| Wallet, ledger, payment records, outbox, job state | Yes, as of the backup |
| File list, share links | Yes, as of the backup |
| Uploaded files and site images on local storage, engine config, theme override, apps under `<data_dir>/apps/` | Yes, from the files archive beside the database copy. A database copy without one restores the database only, and the command says so |
| Uploaded files on S3 storage | They stay in the bucket. A file deleted after the backup is listed again, without its content |
| A `[storage] local_dir` or an `[apps]` directory outside the data directory | No: the operator's own copy |
| Site config `/etc/karb/<site>.toml`, provider keys in `/etc/karb/<site>.d/` | No: the operator's private copy, or new keys from the provider |
| The binary, the site list `/etc/karb/instances`, `/etc/karb/ctl.env`, routes, units | No: install them (see the drill) |
| Off-site settings (`/etc/karb/offsite.env`, the public key) | No: install again (`deploy/README.md`, "Off-site copy") |
| The Bale hub (`/var/lib/karb-hub/`) and the host agent's `/var/lib/karb-agent/provisioned` | No: they belong to separate services, not to a site's backup |
| Time of the last backup shown on the dashboard | From the next backup on |

The off-site copy (`karb-offsite`) holds the database only. After the loss of
the host, the files come from the copy of the files archive (or of the
directories) that the operator keeps elsewhere.

`karb-ctl restore` does not delete what it replaces: the previous database
and directories stay in the data directory as `*.before-<time>`. They hold
personal data and take disk space; remove them once you are sure.

## Recovery point

The nightly timer takes one set a night (03:30, up to 30 minutes later), so a
restore from it goes back up to a day. Database copies are kept 30 days; files
archives are counted, 7 unless `FILES_KEEP` says otherwise, so an older
database copy restores the database only and the files stay as they are. `karb-ctl backup
<site>` takes a set at any moment, and `karb-ctl upgrade` takes one before
every upgrade. `karb-ctl rollback` puts back the database of before the
upgrade and leaves the files as they are.

## Restoring a live site

1. **Hold outgoing messages and provider calls.** Keep a copy of
   `/etc/karb/<site>.toml`, then take out its `[[sms]]`, `[bale]`, `[[ai]]`,
   `[zibal]`, `[zarinpal]` and `[control_room]` blocks. Messages for a channel
   with no provider wait in the outbox. Sign-in by phone code is off
   meanwhile; sign-in by password works.
2. **Restore.** With the files archive in the same folder as the database
   copy: `sudo karb-ctl restore <site> /path/to/karb-<time>.db`. If the
   command says the current database may be damaged, and you accept that no
   safety copy of it is taken, add `--damaged`: the damaged files are set
   aside, not deleted.
3. **Do the steps of "After a restore".**
4. **Put the config blocks back** and
   `sudo systemctl restart karb@<site>`. Every message still waiting is sent
   then. `sudo karb-ctl exec <site> -- status --config /etc/karb/<site>.toml`
   reports the outbox.

## After a restore

A restore returns sign-in state as of the backup.

1. **Reset every dashboard password.** This ends that user's sessions and
   chat links. List the users, then for each one:

   ```sh
   sudo sqlite3 -readonly /var/lib/private/karb/<site>/karb.db \
     'SELECT username, phone FROM users;'
   read -rs PASSWORD
   printf '%s\n' "$PASSWORD" | sudo karb-ctl exec <site> -- \
     user set-password --config /etc/karb/<site>.toml --username <name>
   unset PASSWORD
   ```

2. **Review the users and their phones** in that list. A verified phone can
   sign in by code; change one with `sudo karb-ctl exec <site> -- user
   set-phone <name> <phone> --config /etc/karb/<site>.toml`.
3. **Review share links** on the dashboard's files page and revoke those that
   should no longer work.
4. **Apply again the erasures made since the backup.** Find the last event the
   backup holds, then the erasures after it in the database that was set
   aside:

   ```sh
   sudo sqlite3 -readonly /path/to/karb-<time>.db 'SELECT max(seq) FROM event_log;'
   sudo sqlite3 -readonly /var/lib/private/karb/<site>/karb.db.before-<time> \
     "SELECT at, event, entity_id FROM event_log WHERE seq > <that number>
      AND (event LIKE '%.erased' OR event = 'crm_outreach_draft.deleted');"
   ```

   If `karb.db-wal.before-<time>` is there too, copy both into an empty folder
   as `karb.db` and `karb.db-wal` and query that copy. If the set-aside
   database cannot be read or is gone, work from your own record of the
   erasure requests you received.
5. **Compare payments** made since the backup with the payment provider's
   records.

## Restore drill

Do it on a spare host. A copy of a site started with the live config would act
as the live site, so the spare is cut off first. It holds customer data until
the last step.

1. **On the live site**, take a set and note where the audit chain stands in
   it:

   ```sh
   sudo karb-ctl backup <site>          # prints the .db path
   sudo sqlite3 -readonly <that .db> \
     'SELECT seq, hash FROM event_log ORDER BY seq DESC LIMIT 1;'
   ```

   Copy the `.db` and its `.files.tar` to a root-only folder on the spare
   (below: `/root/drill`), with the binary of the release the site runs.
2. **Prepare the spare**, from a checkout of this repository:

   ```sh
   sudo install -m 0755 deploy/karb-ctl /usr/local/sbin/karb-ctl
   sudo install -d -m 0755 /etc/karb /usr/local/lib/karb/units
   sudo install -m 0644 deploy/karb.service /usr/local/lib/karb/units/karb@.service
   sudo install -m 0644 deploy/karb-backup@.service deploy/karb-backup@.timer \
     /usr/local/lib/karb/units/
   echo 'drill drill.invalid 8099' | sudo tee -a /etc/karb/instances
   ```

   With no `TRAEFIK_DYNAMIC` in `/etc/karb/ctl.env`, no route is written.
3. **Cut it off.**

   ```sh
   sudo install -d /etc/systemd/system/karb@drill.service.d
   printf '[Service]\nIPAddressDeny=any\nIPAddressAllow=localhost\n' |
     sudo tee /etc/systemd/system/karb@drill.service.d/drill.conf
   ```

4. **Write the spare's config**, `drill.toml`, from your copy of the site's:
   set `data_dir = "/var/lib/karb/drill"`, `bind = "127.0.0.1:8099"` and
   `base_url = "http://127.0.0.1:8099/"`; take out the blocks named in
   "Restoring a live site" and the whole `[storage]` section, so the spare
   never touches the live bucket. Copy no provider key. Then:

   ```sh
   sudo install -m 0600 -o root -g root drill.toml /etc/karb/drill.toml
   sudo karb-ctl provision drill ./karb <label>
   sudo karb-ctl restore drill /root/drill/karb-<time>.db
   ```

5. **Check.**

   ```sh
   sudo sqlite3 -readonly /var/lib/private/karb/drill/karb.db \
     'SELECT hash FROM event_log WHERE seq = <seq from step 1>;'
   sudo karb-ctl exec drill -- audit verify --config /etc/karb/drill.toml
   sudo karb-ctl smoke drill
   ```

   The hash is the one noted in step 1; the chain may have gone further if the
   start removed rows past their retention date. Through
   `ssh -L 8099:127.0.0.1:8099 <spare>`, the home page and the dashboard load
   and an uploaded picture shows.
6. **Write down** the date, the set used, how long it took and anything that
   had to be copied by hand.
7. **Take it down.**

   ```sh
   sudo karb-ctl remove drill
   sudo rm -rf /var/lib/private/karb/drill /var/lib/private/karb-backups/drill \
     /var/lib/karb/drill /var/lib/karb-backups/drill /etc/karb/drill.toml \
     /etc/karb/drill.d /etc/systemd/system/karb@drill.service.d /root/drill
   sudo sed -i '/^drill /d' /etc/karb/instances
   sudo systemctl daemon-reload
   ```

## What the tests prove

`crates/server/tests/restore_proof.rs` covers the database half. It runs in
CI's `test`, `without-leads` and `release` jobs; what the site in it holds
depends on the modules of that build (a build without leads applies no
industry pack and has no lead). It backs a site up with the code behind
`karb backup`, puts the file into an empty data directory and starts a second
site on it:

1. Every table, index and trigger of the site is in the file, with the same
   rows.
2. Starting on the restored file runs no migration. On a site with nothing
   past its retention date, the start changes no record and appends no event.
3. The audit chain verifies and ends where it did at backup time; records and
   settings read back equal; the owner signs in with the same password; the
   public pages are the same HTML; a knowledge search finds the same source
   (builds with that module).
4. `karb home export` before and after gives the same files.
5. The database alone does not hold uploaded files, the engine config or a
   theme override: with the directories copied, the restored site serves them.
6. The restored site is the site as of the backup.

The files half and `karb-ctl` itself are tested by `deploy/test-ctl.sh`; that
the off-site copy sends the database only, by `deploy/test-offsite.sh`.
