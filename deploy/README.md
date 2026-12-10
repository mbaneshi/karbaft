# Deploying ground

One binary, one site per process. Every site has its own config file, its own
data directory (SQLite lives there) and its own port. Several sites can share a
machine; a reverse proxy in front (Caddy, or Traefik on hosts that already
run it) routes each domain to its port and handles TLS.

## Config

Copy `site.toml.example` to `/etc/ground/<site>.toml` and set `data_dir`,
`bind` and `base_url`. Keep `trust_proxy = true` whenever Caddy (or
any reverse proxy) is in front, as on both targets: every request then arrives
from the proxy, and without it the public-form rate limit (5 per 10 minutes)
is shared by all visitors instead of applied per IP. The server warns at
startup when it binds a loopback address with `trust_proxy` off.

AI providers are optional `[[ai]]` entries (see the example; first entry wins,
the rest are failover). An `[[ai]]` `token` is a secret like the Bale token: keep
the file mode 0600 and out of git (`ground-ctl` writes it 0600, root-owned). A local model needs no token. The optional
`[zibal]` section (wallet top-ups) holds a merchant id, which is a secret too;
Zibal accepts requests only from Iranian addresses. Then, once per site:

```sh
ground migrate --config /etc/ground/<site>.toml
printf '%s\n' "$PASSWORD" | ground user add --config /etc/ground/<site>.toml --username admin --role admin
```

The password is read from stdin, never from the command line, so it doesn't
end up in shell history or `ps`. Read it into the variable without echo
first (`read -rs PASSWORD`), so it never appears on screen either.

To reset a lost or leaked password (it also signs that user out everywhere):

```sh
read -rs PASSWORD
printf '%s\n' "$PASSWORD" | ground user set-password --config /etc/ground/<site>.toml --username admin
unset PASSWORD
```

A signed-in user changes their own password on the dashboard's Account page
(at least 8 characters); that signs out their other devices and keeps this
one. The same page has "sign out of all other devices".

That is the on-prem form (the binary is installed). In cloud mode there is no
shell on the VM's image, so run the same subcommands through the image, with
the same mounts as the container (`-i` keeps stdin open for the password):

```sh
printf '%s\n' "$PASSWORD" | docker run --rm -i \
  -v /etc/ground/<site>.toml:/etc/ground/site.toml:ro -v /var/lib/ground/<site>:/data \
  <image> user add --config /etc/ground/site.toml --username admin
docker run --rm -v /etc/ground/<site>.toml:/etc/ground/site.toml:ro \
  -v /var/lib/ground/<site>:/data <image> migrate --config /etc/ground/site.toml
docker run --rm -v /etc/ground/<site>.toml:/etc/ground/site.toml:ro \
  -v /var/lib/ground/<site>:/data <image> audit verify --config /etc/ground/site.toml
```

`audit verify` prints `ok: <rows> events, head seq <n> hash <hex>`. Copy that
line somewhere the DB file's owner can't rewrite (a backup log, a message):
the chain detects edits, but only an anchored head detects truncation of the
tail (ADR 0005).

### Secrets at rest (FD-15)

Secrets live as plaintext in the site config, protected by mode 0600 and the
operating system (the service reads it as a systemd credential, below). The old
top-level `key_file` option was removed because it was parsed but never used: a
config that still sets it fails to load with a message saying so. (The
per-provider `key_file` inside an `[[sms]]` entry is unrelated and stays: it
names a file holding that provider's API key, see Provider keys below.)

### Config permissions on-prem

`/etc/ground/<site>.toml` is `0600 root:root`. The units use
`LoadCredential=config:/etc/ground/%i.toml` and start `ground` with
`--config ${CREDENTIALS_DIRECTORY}/config`: systemd copies the root-only file
into a private per-service directory that only that service's user can read, so
no other local user sees the secrets. `ground-ctl exec` and `smoke` do the same
and swap a `--config /etc/ground/<site>.toml` argument for the credential path
for you. This needs systemd 247 or newer (Ubuntu 24.04 ships 255).

Existing hosts (configs written 0644 by an older `ground-ctl`), once per site,
in this order: install the new units (`ground-ctl upgrade <site> ...`, or copy
them to `/etc/systemd/system/`), then `systemctl daemon-reload`, then
`chmod 0600 /etc/ground/<site>.toml`, then `systemctl restart ground@<site>`.
Tightening the mode before the new units are in place makes the old units fail
to read the file.

### Provider keys (#128)

A provider key (`[[sms]] key_file`, `[storage.s3] secret_key_file`) is a
file of its own, never a line in the config. Under the unit's `DynamicUser`
and `ProtectSystem=strict` the site cannot open a root-only file anywhere on
the host, so each site has a key directory `/etc/ground/<site>.d/` (`0700
root:root`, created empty by `ground-ctl provision` and `upgrade`; the unit
fails to start without it). The unit loads it with
`LoadCredential=keys:/etc/ground/%i.d`: systemd copies every file in it into
the service's private credentials directory as `keys_<file name>`.

In the config, name the key by its bare file name:

```toml
[[sms]]
provider = "kavenegar"
key_file = "kavenegar.key"   # /etc/ground/<site>.d/kavenegar.key
```

A bare name resolves to `$CREDENTIALS_DIRECTORY/keys_<name>` inside the
service (and `ground-ctl exec`), and to `<config dir>/<config name>.d/<name>`
when `ground` reads the config directly. An absolute path is used as is
(containers, development). Anything else (`../x`, `a/b`) is refused.

Add or replace a key without it ever appearing on screen, in the shell
history or in a process listing: run the command, paste the key, press
Enter, then Ctrl-D.

```sh
sudo install -m 600 /dev/stdin /etc/ground/<site>.d/kavenegar.key
sudo systemctl restart ground@<site>
sudo ground-ctl exec <site> -- status --config /etc/ground/<site>.toml
```

`ground status` has a `keys` line: `N readable`, or `degraded` naming each
key file that is missing, unreadable or empty, with the reason and never the
content. Credentials are copied at start, so a changed key needs the restart.

On-prem the unit runs with `DynamicUser`, so a shell user can't open the data
directory. Run one-off commands with `ground-ctl exec`, which runs the site's
own pinned binary inside the same sandbox **and as the same user**
(`User=ground-<site>`):

```sh
sudo ground-ctl exec <site> -- audit verify --config /etc/ground/<site>.toml
printf '%s\n' "$PASSWORD" | sudo ground-ctl exec <site> -- user add --config /etc/ground/<site>.toml --username admin --role admin
```

Don't call `systemd-run` by hand: without `-p User=ground-<site>` the command
gets its own random user, systemd re-owns the state directory to that user,
and the running site can no longer write (logins fail with a server error and
the journal says `attempt to write a readonly database`). If that already
happened, `sudo systemctl restart ground@<site>` hands the directory back.

## Two targets

| Target | Where | How it runs | Command |
|---|---|---|---|
| `cloud` | ArvanCloud VM | Docker container behind Caddy | `deploy/deploy.sh cloud <site>` |
| `onprem` | Mini PC in the business | static musl binary + systemd | `deploy/deploy.sh onprem <site>` |

Both read the machine's address from `deploy/<site>.env` (copy
`site.env.example`; the real file is gitignored).

### cloud

`deploy.sh cloud` builds the image for `linux/amd64`, pushes it to `IMAGE`,
then on the VM replaces the `ground-<site>` container. The container:

- mounts `/etc/ground/<site>.toml` as its config and `/var/lib/ground/<site>`
  as `/data` (set `data_dir = "/data"` and `bind = "0.0.0.0:<port>"` in that
  config);
- runs as uid 65532, so the data directory must be writable by it:
  `sudo install -d -o 65532 -g 65532 /var/lib/ground/<site>`;
- publishes the port on `127.0.0.1` only. Caddy is the only public entry;
  see `Caddyfile.example`.

`deploy.sh cloud` always builds `linux/amd64`. From an arm64 Mac that runs
under emulation and is slow (the dashboard stage is pinned to the build
platform, so only the Rust stage pays); building on an amd64 machine or in CI
is much faster.

The container runs with a read-only root filesystem, no capabilities,
`no-new-privileges` and a 256 MB memory cap; only `/data` is writable.

The image is `FROM scratch`: the binary alone, with no shell and no OS.

### onprem

`deploy.sh onprem` builds the static binary for `ARCH` (`x86_64` or
`aarch64`; install the matching `rustup target add <arch>-unknown-linux-musl`
and a musl linker), copies it, `ground-ctl` and the unit files to the machine,
installs `ground-ctl` as `/usr/local/sbin/ground-ctl` and stages the units in
`/usr/local/lib/ground/units/`, then runs `ground-ctl upgrade <site>` there
(below) then runs `ground-ctl deploy <site>` there: upgrade, smoke, and a
rollback to the previous version on failure. The version label is the release
tag (see "Release: deploy by tag"); a build without the default features gets
a `-f.<features>` suffix (`-f.min` for none). The site must have been
provisioned once with `ground-ctl provision`.

## ground-ctl: sites on one host (H0-13)

`deploy/ground-ctl` (installed as `/usr/local/sbin/ground-ctl`, run as root)
owns the lifecycle of every site on an on-prem or VPS host. It reads:

- `/etc/ground/instances`: one line per site, `site host port` (`#` starts a
  comment). It lives on the server only, never in the repo. Site names are
  `[a-z0-9-]`; ports are unique.
- `/etc/ground/ctl.env` (optional): `TRAEFIK_DYNAMIC=<dir>`, the directory
  Traefik's file provider watches, on hosts that already run Traefik (FD-5a).
  Without it no route is written.

Layout:

- `/etc/ground/<site>.d/` (0700): the site's provider keys, loaded as
  credentials (see Provider keys). `provision` and `upgrade` create it, empty,
  for every listed site; nothing ever deletes it.
- `/usr/local/lib/ground/versions/ground-<label>`: immutable binaries. A
  label that exists with different content is refused.
- `/usr/local/lib/ground/sites/<site>`: the site's own symlink to one version.
  `ground@.service` and `ground-backup@.service` run through it, so upgrading
  one site never moves another.
- `/usr/local/lib/ground/hub/versions/ground-hub-<version>` and the symlink
  `/usr/local/lib/ground/hub/current`: the Bale hub's binaries, the same way
  (see "Bale hub").
- `/usr/local/lib/ground/units/`: the unit files `provision` and `upgrade`
  install into `/etc/systemd/system/` when they changed. They refuse while
  another `ground@` instance on the host has no symlink yet (it would lose
  its binary at its next restart): adopt that site with `provision` first.

| Command | What it does |
|---|---|
| `status [site]` | unit state, pinned version, `/readyz` code, newest backup, per site |
| `provision <site> <binary> [label]` | installs the version, writes `/etc/ground/<site>.toml` (never overwritten), points the symlink, installs the units, enables the site and its daily backup timer, waits for `/readyz`, then writes the Traefik route. A site that already has a database (set up before ground-ctl) is backed up first and adopted |
| `upgrade <site> <binary> [label]` | stops the site, backs it up, switches its symlink, starts it and waits for `/readyz`. If it isn't ready, puts back the previous binary **and the pre-upgrade database** (the failed one is moved aside, never deleted), restarts and exits non-zero |
| `backup <site>` | runs `ground-backup@<site>` once (`ground backup --dir`, as the site's user) and prints the new file |
| `restore <site> <file>` | takes a safety backup, stops the site, moves the live database aside as `ground.db.before-<time>`, copies the file in owned by the site's user, starts and waits for `/readyz` |
| `remove <site>` | stops and disables the site and its timer, removes its route and symlink. Data, backups and config stay |
| `exec <site> -- <args>` | runs `ground <args>` once as the site's own user in its sandbox |
| `smoke <site> [version]` | post-deploy smoke: the binary reports `version`, `ground health --ready`, the home page answers, `audit verify` passes |
| `rollback <site>` | puts back the version and the pre-upgrade database from before the last successful upgrade (the newer database is moved aside); usable once per upgrade |
| `hub-status` | the hub unit's state, its version and `NRestarts`; says so when the hub is not installed |
| `hub-upgrade <binary> <version>` | upgrades the Bale hub (see "Bale hub: upgrades"). Does nothing and exits 0 when `ground-hub.service` is not installed |
| `deploy <site> <binary> <label> [version]` | what `deploy.sh onprem` runs: `upgrade`, then `smoke`; a failed smoke runs `rollback`. Exits 4 when the upgrade itself failed (already rolled back), 1 when the smoke failed and was rolled back, 6 when the rollback failed |

`/readyz` answers on loopback only, so `ground-ctl` probes
`http://127.0.0.1:<port>/readyz` with `curl` on the host; it waits up to 60 s
(`READY_TIMEOUT`).

Bring up a new site:

```sh
echo 'example example.ir 8083' | sudo tee -a /etc/ground/instances
sudo ground-ctl provision example ./ground v0.1.0
read -rs PASSWORD
printf '%s\n' "$PASSWORD" | sudo ground-ctl exec example -- user add --config /etc/ground/example.toml --username admin --role admin
unset PASSWORD
sudo ground-ctl status
```

A route file in `TRAEFIK_DYNAMIC` that ground-ctl did not write (its first
line isn't `# Generated by ground-ctl`) is never overwritten or removed;
`provision` refuses until it is moved away.

`deploy/test-ctl.sh` (run in CI) exercises every command in a temporary root
with stub `systemctl`, `systemd-run` and `curl`, including an upgrade to a
broken build that rolls back both binary and database, and hub upgrades
that fail `ground-hub check` or crash-loop and roll back.

## Release: deploy by tag (H0-14)

A production deploy ships a tagged release and nothing else:

- `deploy.sh` refuses (exit 4, before building) a tree with uncommitted
  changes or a `HEAD` without a `v*` tag. Tag with `scripts/promote vX.Y.Z`,
  check it out, then deploy. A lab or staging site opts out with
  `PRODUCTION=0` in its `deploy/<site>.env`; its version is then the commit
  (or the content hash on a dirty tree).
- The binary reports the tag: `ground --version` prints `ground X.Y.Z`. The
  version comes from `GROUND_VERSION` at build time (`deploy.sh` sets it; the
  Dockerfile takes it as a build argument), else `git describe` over `v*`
  tags (`0.1.0-5-gabc1234` past a tag), else the Cargo version.
- After the switch, a smoke test runs on the host: the version, `ground
  health --ready`, the home page and `ground audit verify`.
- Every release builds both binaries from the same tree, features and
  version: the Dockerfile exports `/ground` and `/ground-hub`. The release
  upgrades each site (`ground-ctl upgrade` or `deploy`), then the hub on
  hosts that run one: copy `ground-hub` to the host and run
  `sudo ground-ctl hub-upgrade <file> vX.Y.Z` (see "Bale hub: upgrades").
- The Dockerfile compiles on the build machine's own CPU and cross-compiles
  to the target (zig as the C compiler, rust-lld as the linker), and keeps
  cargo's registry and build folder in BuildKit cache mounts: a release after
  a small change rebuilds only what changed. The caches live in the local
  builder; `docker builder prune` makes the next build cold again.
- On-prem, a failed smoke redeploys the previous version with
  `ground-ctl rollback` (binary and pre-upgrade database; writes made in the
  seconds since the upgrade stay in the database moved aside). A failed
  readiness check during `upgrade` rolls back on its own.
- Cloud, a failed smoke exits 5 and prints the previous image; roll back by
  hand (`docker run` the previous image with the same flags). The database is
  not restored on this target.

## Measuring

The success metric is monthly infra cost and RAM per site. After a deploy:

```sh
ps -o rss= -p "$(pgrep -f 'ground serve' | head -1)"   # resident memory, KiB
```

Record idle RSS and RSS under light load in `docs/metrics.md`.

## Release gate: personal data

`deploy.sh` refuses (exit 3) to deploy a build that **contains the leads module**
until privacy-safe event payloads have landed (H0-3, marked by
`crates/core/tests/event_privacy.rs`). Without them, every lead's name, phone
and message would be copied into the immutable event log.

Build without leads by setting `FEATURES=` (empty) in `deploy/<site>.env`.
Such a build has no lead entity: forms targeting `lead` never store anything,
and `ground pack apply` refuses a pack whose forms target an entity the build
cannot accept. A server deployed by hand is bound by the same rule.

## Retention and erasure (H0-4)

The server sweeps once at start-up and then every 24 hours. It deletes
entity rows past their `RETENTION_DAYS` (leads: 730 days), agent chats
older than 90 days and decided changesets older than 365 days, and
empties the text of outbox messages already sent or failed. Each run
logs one `retention sweep` line with the counts. Deleted pages are
zeroed (`secure_delete`) and the WAL is truncated afterwards.

To erase one person on request, an admin runs `lead.erase` with the
lead's id (`POST /v1/commands/lead.erase`, body `{"id": "…"}`). The
event log records that a lead was erased, never who. Backups taken
before the erasure still hold the row until they rotate out.

## Chat link: `[bot]`

`[bot]` configures the chat link (see `site.toml.example`). `require_wallet`
defaults to `true`: a chat turn needs a wallet row, which is the spending cap.
`site_prefix` is optional, ASCII letters and digits; it defaults to the first
label of the `base_url` host, lowercased. `POST /v1/bot/links/redeem` and
`POST /v1/bot/chat` are server-to-server: the same-origin check passes
requests that carry no `Origin` header. A hub may reach the site on its public `base_url` or a loopback
address; the review links in chat replies are still built from the public
`base_url`.

## File storage (#90)

Files live in a blob store chosen by `[storage]` in the site config:

```toml
[storage]
backend = "local"                  # on-prem default: <data_dir>/storage
# default_quota_bytes = 1073741824 # per owner (subject), unless set for it
# max_file_bytes = 5368709120
# max_small_bytes = 10485760       # the server-side path (photos to clean)

# cloud: an S3-compatible bucket
# backend = "s3"
# [storage.s3]
# endpoint = "https://<provider endpoint>/"
# bucket = "<bucket>"
# region = "<region>"
# access_key = "<access key id>"
# secret_key_file = "s3.secret"   # /etc/ground/<site>.d/s3.secret (see Provider keys)
```

With a bucket, browsers upload parts straight to it through presigned URLs,
so the bucket needs a CORS rule allowing `PUT` from the site's origin and
exposing the `ETag` header. With `local`, the site signs its own part and
download URLs (`/blob/part`, `/blob/get`) with a key it creates in
`storage/signing.key`.

Each owner has a quota (unfinished uploads count against it until they
finish or the hourly sweep aborts them after 24 hours). Files with an expiry
and spent or expired share links are removed by the same sweep. Usage is
recorded in the wallet under `storage` (`gb_uploaded`, `gb_downloaded`);
price it with `[[wallet.prices.units]]`.

`ground backup` copies the database only: on-prem, back up
`<data_dir>/storage` alongside it; in the cloud, the bucket is the copy.

## Backup and restore (H0-6)

`ground backup --config <file> --dir <dir> [--keep-days 30]` writes
`<dir>/ground-<UTC time>.db`, a consistent copy taken while the site keeps
running, then deletes its own backups older than `--keep-days` (other files
in `<dir>` are never touched). It prints the new file's path.

On-prem, the daily timer does this as the site's user:

```sh
sudo systemctl enable --now ground-backup@<site>.timer   # 03:30 ± 30 min
sudo systemctl start ground-backup@<site>                # one now
sudo ls /var/lib/private/ground-backups/<site>/
```

Copy backups off the machine too: a disk failure takes the backup
directory with it. Backups hold personal data: keep them private, and know
that a lead erased today stays in older backups until they rotate out.

### Restore

```sh
sudo ground-ctl restore <site> /var/lib/private/ground-backups/<site>/ground-<time>.db
```

It takes a safety backup of the current database, stops the site, moves the
live `ground.db` (and any `-wal`/`-shm`) aside as `*.before-<time>` (never
deleted), copies the backup in owned by the site's user, starts the site and
waits for `/readyz`. Then check: `sudo ground-ctl exec <site> -- audit verify
--config /etc/ground/<site>.toml` prints `ok`, the site and the dashboard
load, and the head hash matches the one you recorded.

## Health, readiness and status (H0-12, #58)

- `GET /healthz` is public and cheap: `ok` when the process answers and the
  database reads, 503 otherwise. It writes nothing and returns no details.
  Use it for the proxy's or Traefik's health check.
- `GET /readyz` answers on loopback only. A request carrying
  `X-Forwarded-For`, `Forwarded` or `X-Real-IP` (anything through the
  proxy), or from another host, gets 404. Deploys and upgrades check it with
  `ground health --config <file> --ready` on the host (exit 1 if not ready).
  It returns 503 `not_ready` when any of these fail:
  - `write_probe`: a background task writes a heartbeat row every 30 s; no
    successful write in the last 90 s is `stale`;
  - `migrations`: a migration this binary carries is not applied;
  - `audit`: the audit chain is still `initializing`, `broken`, `failed`
    to verify, or its last verification is older than 26 hours (`stale`);
  - `tasks`: a critical background task (probe, audit, retention sweep,
    settings reloader) panicked 3 times in 10 minutes (`crash_loop`).

  Each check gives up after 2 s. The body lists check names and states only.
  Outbox and provider state are not readiness inputs: a Bale or AI outage
  must not take the site out of rotation.
- `ground status --config <file> [--backup-dir <dir>]` reads the site's
  database read-only and prints the full picture: migrations, heartbeat
  age, audit chain, outbox (pending, oldest due, failed in 24 h), configured
  providers and, with `--backup-dir`, the newest backup's age. It ends with
  an overall level and exits 0 `healthy`, 1 `degraded` or 2 `critical`. An
  outbox, provider or backup problem is `degraded`; a stale heartbeat, a
  missing migration or a broken audit chain is `critical`. Task restarts
  live in the running process; read them in the service log.

## Bale hub

`ground-hub` is one small process that long-polls the shared Bale bot and
routes each private text message to the site the user linked. It holds the
bot token and per-link site tokens; it never sees a password, a dashboard
session or an AI key. Files: `ground-hub.service`, `hub.toml.example`.

Install (as root):

1. Install `ground-ctl` (see onprem) and put the binary in place:
   `install -d -m 755 /usr/local/lib/ground/hub/versions`, copy the binary to
   `/usr/local/lib/ground/hub/versions/ground-hub-<version>` (mode 0755) and
   `ln -sfn versions/ground-hub-<version> /usr/local/lib/ground/hub/current`.
   The unit runs that symlink; later releases move it with
   `ground-ctl hub-upgrade`.
2. `install -d -m 700 /etc/bale-hub`, then `install -m 600` the config
   (from `hub.toml.example`) as `/etc/bale-hub/hub.toml` and a file holding
   only the bot token as `/etc/bale-hub/bale.token` (both `root:root`). These
   are the default paths; the unit's `LoadCredential=` lines name them. Never
   commit either.
3. Copy `ground-hub.service` to `/etc/systemd/system/`, run
   `systemd-analyze verify` on it, then `systemctl daemon-reload` and
   `systemctl enable --now ground-hub`.
4. Before every start the unit runs `ground-hub check` on the credential
   copies: it validates the files offline (modes, placeholder token, database
   directory) and refuses to start on a problem; `systemctl status ground-hub`
   and `journalctl -u ground-hub` show why. Run by hand against
   `/etc/bale-hub/hub.toml` it reports the token file missing, because
   `bale_token_file` names the path inside the unit's credentials directory.

### Bale hub: upgrades

`sudo ground-ctl hub-upgrade <binary> <version>` (#137), after the sites in
a release:

1. Installs the binary as `/usr/local/lib/ground/hub/versions/ground-hub-<version>`
   (immutable, like the sites' versions) and checks that it reports
   `ground-hub <version>` (run once with `DynamicUser=yes`, no privileges).
2. A unit from before this command runs `/usr/local/bin/ground-hub`: the
   binary there is adopted once as `ground-hub-adopted-<sha256 prefix>` (the
   file itself is left in place), the unit is rewritten to run
   `/usr/local/lib/ground/hub/current` and `systemctl daemon-reload` runs.
   Nothing else in the unit changes.
3. Moves `current` to the new version and restarts the hub (the unit's
   `ExecStartPre` runs `ground-hub check`). The hub must then be `active`
   after `HUB_SETTLE` seconds (default 8, longer than `RestartSec=5`) with
   no automatic restart in between (`NRestarts` unchanged).
4. If it is not, `current` goes back to the previous version, the hub is
   restarted, and the command exits non-zero saying it rolled back.

The same version twice is a no-op. A hub that was stopped is switched and
left stopped. To go back by hand, run `hub-upgrade` again with the older
binary and its version: versions are kept, so it only moves the symlink.
`sudo ground-ctl hub-status` shows the state, version and restarts.

Rules:

- Each `[[sites]]` `id` in `hub.toml` must equal that site's link code
  prefix (`^[a-z0-9]{1,32}$`, no `-`): codes read `<prefix>-<6 digits>` and
  the hub routes a code by its prefix. Set `[bot] site_prefix` explicitly in
  the site's config (lowercase letters and digits) to the hub `id`; the
  default (first label of `base_url`'s host) changes if the domain does, and
  an uppercase prefix never matches a hub id.
- The hub must be the ONLY poller of the official bot token.
- A site that serves the shared bot must NOT set `[bale]` with that token
  (two pollers would fight over updates). Sites keep `[bale]` only for their
  own, separate bots.
- Probes of a new build use a throwaway bot, never the official one:
  `docs/runbooks/bale-hub-live-probe.md`.

### Only-me allowlist

`allowed_users` in `hub.toml` limits the hub to the listed Bale user ids
(ASCII digits, at most 32). Anyone else gets one fixed reply ("this bot is
private for now") and nothing of theirs reaches a site: no code is redeemed,
no message is relayed, no link is touched. The per-user rate limit still
applies, so a flood gets at most one limit notice per minute. The list and
the strangers' text are never logged; the start line logs only
`allowlist=true|false`.

Your Bale user id is not shown in the Bale app. Link first, then read it:

1. Start the hub with no `allowed_users` (or an empty list) and check that
   nobody else has the bot's address yet.
2. In the site dashboard, signed in as the owner, get a link code
   (the account page, chat link section) and send it to the bot in a private chat. The
   bot answers that the link is made.
3. Read the id from the site's chat-link record, either way (both read-only):
   - In the same browser, signed in, open `https://<site-domain>/v1/bot/links`.
     The answer lists your active links; `external_ref` reads
     `"bale:<digits>"`. The digits are your Bale user id.
   - Or on the host:

     ```sh
     sudo sqlite3 -readonly /var/lib/ground/<site>/ground.db \
       "SELECT u.username, l.external_ref, l.created_at FROM chat_link l
        JOIN users u ON u.id = l.user_id
        WHERE l.revoked_at IS NULL AND l.external_ref LIKE 'bale:%';"
     ```
4. Put the digits (without `bale:`) in `hub.toml`:
   `allowed_users = ["<digits>"]` (keep the file `0600`), then
   `systemctl restart ground-hub` (the unit re-runs `ground-hub check`) and
   `journalctl -u ground-hub -n 20`: the start line must read
   `allowlist=true`.
5. From another Bale account, send the bot anything: it must answer only the
   fixed "private" sentence. Your own messages still reach the site.

Removing `allowed_users` (and restarting) opens the bot to everyone again.
