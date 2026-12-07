# Deploying ground

One binary, one site per process. Every site has its own config file, its own
data directory (SQLite lives there) and its own port. Several sites can share a
machine; Caddy in front routes each domain to its port and handles TLS.

## Config

Copy `site.toml.example` to `/etc/ground/<site>.toml` and set `data_dir`,
`bind` and `base_url`. Keep `trust_proxy = true` whenever Caddy (or
any reverse proxy) is in front, as on both targets: every request then arrives
from the proxy, and without it the public-form rate limit (5 per 10 minutes)
is shared by all visitors instead of applied per IP. The server warns at
startup when it binds a loopback address with `trust_proxy` off.

AI providers are optional `[[ai]]` entries (see the example; first entry wins,
the rest are failover). An `[[ai]]` `token` is a secret like the Bale token: keep
the file mode 0600 and out of git. A local model needs no token. The optional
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

On-prem the unit runs with `DynamicUser`, so a shell user can't open the data
directory. Run one-off commands inside the same sandbox **and as the same
user** (`User=ground-<site>`):

```sh
sudo systemd-run --wait --pipe -p DynamicUser=yes -p User=ground-<site> \
  -p StateDirectory=ground/<site> \
  /usr/local/bin/ground audit verify --config /etc/ground/<site>.toml
```

(For `user add`, pipe the password into `systemd-run --pipe`.)

**Never leave out `-p User=ground-<site>`.** Without it the command gets its
own random user, systemd re-owns the state directory to that user, and the
running site can no longer write: logins fail with a server error and the
journal says `attempt to write a readonly database`. If that already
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
and a musl linker), copies it and `ground.service` to the machine, and
restarts `ground@<site>`. The unit runs under a throwaway system user with a
hardened sandbox; systemd creates `/var/lib/ground/<site>` for it.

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

1. `sudo systemctl stop ground@<site>`
2. Keep the current database aside, don't delete it:
   `sudo mv /var/lib/private/ground/<site>/ground.db{,.before-restore}` and
   remove its `ground.db-wal` and `ground.db-shm` (move them aside the same
   way).
3. `sudo cp /var/lib/private/ground-backups/<site>/ground-<time>.db /var/lib/private/ground/<site>/ground.db`
4. `sudo systemctl start ground@<site>` (systemd gives the file to the
   site's user).
5. Check: `audit verify` (one-off command above) prints `ok`, the site and
   the dashboard load, and the head hash matches the one you recorded.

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

