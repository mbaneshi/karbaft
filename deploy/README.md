# Deploying karb

One binary, one site per process. Every site has its own config file, its own
data directory (SQLite lives there) and its own port. Several sites can share a
machine; a reverse proxy in front (Caddy, or Traefik on hosts that already
run it) routes each domain to its port and handles TLS.

## Config

Copy `site.toml.example` to `/etc/karb/<site>.toml` and set `data_dir`,
`bind` and `base_url`. Keep `trust_proxy = true` whenever Caddy (or
any reverse proxy) is in front, as on both targets: every request then arrives
from the proxy, and without it the public-form rate limit (5 per 10 minutes)
is shared by all visitors instead of applied per IP. The server warns at
startup when it binds a loopback address with `trust_proxy` off.

AI providers are optional `[[ai]]` entries (see the example; first entry wins,
the rest are failover). An `[[ai]]` `token` is a secret like the Bale token: keep
the file mode 0600 and out of git (`karb-ctl` writes it 0600, root-owned). A local model needs no token; mark it `local = true` so that a site whose
AI setting is "local model only" may reach it (you vouch that the model runs on
your own machines). The optional
`[zibal]` section (wallet top-ups) holds a merchant id, which is a secret too;
Zibal accepts requests only from Iranian addresses. Then, once per site:

```sh
karb migrate --config /etc/karb/<site>.toml
printf '%s\n' "$PASSWORD" | karb user add --config /etc/karb/<site>.toml --username admin --role admin
```

The password is read from stdin, never from the command line, so it doesn't
end up in shell history or `ps`. Read it into the variable without echo
first (`read -rs PASSWORD`), so it never appears on screen either.

To reset a lost or leaked password (it also signs that user out everywhere):

```sh
read -rs PASSWORD
printf '%s\n' "$PASSWORD" | karb user set-password --config /etc/karb/<site>.toml --username admin
unset PASSWORD
```

A signed-in user changes their own password on the dashboard's Account page
(at least 8 characters); that signs out their other devices and keeps this
one. The same page has "sign out of all other devices".

**Sign-in by phone code (#192).** A dashboard user with a verified phone
signs in with a 6-digit code sent by SMS (and by Bale too, when they linked
the bot): the «کد پیامکی» tab, the default; «رمز عبور» stays as the second
tab. A code lives 5 minutes and allows 5 wrong tries. Limits: per phone one
code a minute, 3 per 15 minutes and 10 a day; per client address 10 code
requests an hour; per site `[auth] sign_in_codes_per_day` (default 100). An
operator (anyone granted `fleet:accept`, or `*:*` on the control room) gives
the code **and** the password. A user adds a phone on the Account page (a
code is sent to it). A new site's owner can be created with a phone, so a
lost setup SMS is no longer a dead end:

```sh
karb user create-owner --config /etc/karb/<site>.toml owner --phone 09121234567
```

(`--setup-link` still prints a one-time setup token as before; give both to
get both.)

**Break-glass** (root on the host only, never day to day): when a user lost
their number, or SMS and Bale are both down and they have no password, set
the phone or the password from the host. Each is an audit event; `set-phone`
refuses a number another user has.

```sh
karb user set-phone --config /etc/karb/<site>.toml <username> 09121234567
read -rs PASSWORD
printf '%s\n' "$PASSWORD" | karb user set-password --config /etc/karb/<site>.toml --username <username>
unset PASSWORD
```

That is the on-prem form (the binary is installed). In cloud mode there is no
shell on the VM's image, so run the same subcommands through the image, with
the same mounts as the container (`-i` keeps stdin open for the password):

```sh
printf '%s\n' "$PASSWORD" | docker run --rm -i \
  -v /etc/karb/<site>.toml:/etc/karb/site.toml:ro -v /var/lib/karb/<site>:/data \
  <image> user add --config /etc/karb/site.toml --username admin
docker run --rm -v /etc/karb/<site>.toml:/etc/karb/site.toml:ro \
  -v /var/lib/karb/<site>:/data <image> migrate --config /etc/karb/site.toml
docker run --rm -v /etc/karb/<site>.toml:/etc/karb/site.toml:ro \
  -v /var/lib/karb/<site>:/data <image> audit verify --config /etc/karb/site.toml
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

`/etc/karb/<site>.toml` is `0600 root:root`. The units use
`LoadCredential=config:/etc/karb/%i.toml` and start `karb` with
`--config ${CREDENTIALS_DIRECTORY}/config`: systemd copies the root-only file
into a private per-service directory that only that service's user can read, so
no other local user sees the secrets. `karb-ctl exec` and `smoke` do the same
and swap a `--config /etc/karb/<site>.toml` argument for the credential path
for you. This needs systemd 247 or newer (Ubuntu 24.04 ships 255).

Existing hosts (configs written 0644 by an older `karb-ctl`), once per site,
in this order: install the new units (`karb-ctl upgrade <site> ...`, or copy
them to `/etc/systemd/system/`), then `systemctl daemon-reload`, then
`chmod 0600 /etc/karb/<site>.toml`, then `systemctl restart karb@<site>`.
Tightening the mode before the new units are in place makes the old units fail
to read the file.

### Provider keys (#128)

A provider key (`[[sms]] key_file`, `[storage.s3] secret_key_file`) is a
file of its own, never a line in the config. Under the unit's `DynamicUser`
and `ProtectSystem=strict` the site cannot open a root-only file anywhere on
the host, so each site has a key directory `/etc/karb/<site>.d/` (`0700
root:root`, created empty by `karb-ctl provision` and `upgrade`; the unit
fails to start without it). The unit loads it with
`LoadCredential=keys:/etc/karb/%i.d`: systemd copies every file in it into
the service's private credentials directory as `keys_<file name>`.

In the config, name the key by its bare file name:

```toml
[[sms]]
provider = "kavenegar"
key_file = "kavenegar.key"   # /etc/karb/<site>.d/kavenegar.key
```

A bare name resolves to `$CREDENTIALS_DIRECTORY/keys_<name>` inside the
service (and `karb-ctl exec`), and to `<config dir>/<config name>.d/<name>`
when `karb` reads the config directly. An absolute path is used as is
(containers, development). Anything else (`../x`, `a/b`) is refused.

Add or replace a key without it ever appearing on screen, in the shell
history or in a process listing: run the command, paste the key, press
Enter, then Ctrl-D.

```sh
sudo install -m 600 /dev/stdin /etc/karb/<site>.d/kavenegar.key
sudo systemctl restart karb@<site>
sudo karb-ctl exec <site> -- status --config /etc/karb/<site>.toml
```

`karb status` has a `keys` line: `N readable`, or `degraded` naming each
key file that is missing, unreadable or empty, with the reason and never the
content. Credentials are copied at start, so a changed key needs the restart.

On-prem the unit runs with `DynamicUser`, so a shell user can't open the data
directory. Run one-off commands with `karb-ctl exec`, which runs the site's
own pinned binary inside the same sandbox **and as the same user**
(`User=karb-<site>`):

```sh
sudo karb-ctl exec <site> -- audit verify --config /etc/karb/<site>.toml
printf '%s\n' "$PASSWORD" | sudo karb-ctl exec <site> -- user add --config /etc/karb/<site>.toml --username admin --role admin
```

Don't call `systemd-run` by hand: without `-p User=karb-<site>` the command
gets its own random user, systemd re-owns the state directory to that user,
and the running site can no longer write (logins fail with a server error and
the journal says `attempt to write a readonly database`). If that already
happened, `sudo systemctl restart karb@<site>` hands the directory back.

### SMS through Melli Payamak (mellipayamak, #502)

`mellipayamak` sends free text through a Melli Payamak (ملی پیامک) panel over
its REST web service. It is **opt-in**: nothing uses it until a site's config
has an `[[sms]]` entry for it, and it is not enabled on karbaft.ir or any
customer site by this change. Entries are tried in file order, so list it
first to make it the default and keep another provider after it.

```toml
[[sms]]
provider = "mellipayamak"
user = "<panel-username>"
sender = "<private-line-number>"   # a private line; shared lines are refused over the API
key_file = "mellipayamak.key"      # /etc/karb/<site>.d/mellipayamak.key: the panel password or ApiKey
# api_base = "https://rest.payamak-panel.com/"
# timeout_secs = 10
```

Store the key like any provider key (`install -m 600 /dev/stdin
/etc/karb/<site>.d/mellipayamak.key`, then restart). The key goes only in that
file: never in the config, the repo, an issue or a PR.

**Allow-list the egress IP.** The panel refuses calls from IPs not on its
allowed-IP list (codes 108/109/111). Add the public IP the site calls from
(arvan-box for previews and customer sites, the dedicated server for
karbaft.ir) in the panel settings before the first send.

**Known limits.** Free text only (no OTP or pattern sends); text with a link is
refused (code 14); the panel needs the documents completed and credit.
Unconfirmed: whether a panel that answers code 110 wants the ApiKey in the
`password` field (that is what the adapter does, in `auth_fields`).

**One real test message (founder runs it, key in the environment only).**

```sh
MELLIPAYAMAK_USER=<user> MELLIPAYAMAK_KEY=<key> MELLIPAYAMAK_SENDER=<line> \
MELLIPAYAMAK_TEST_RECEPTOR=09XXXXXXXXX \
  cargo test -p karb-provider-mellipayamak -- --ignored real_api_smoke
```

It must deliver from a private line before the provider becomes any site's
default.

### SMS through a phone (smsgate, #318)

`smsgate` sends through an Android phone with its own SIM running the "SMS
Gateway for Android" app (SMSGate) in **Local server** mode (port 8080 by
default, HTTP Basic auth). karb reaches the phone over a private overlay
network (WireGuard) at a private address. The `[[sms]]` entries are tried in
file order, so put Kavenegar second: the phone must never be the only path
(FD-21).

```toml
[[sms]]
provider = "smsgate"
api_base = "http://<phone-private-ip>:8080"
user = "<gateway-user>"
key_file = "smsgate.key"     # /etc/karb/<site>.d/smsgate.key: the gateway password
# daily_cap = 20             # messages per Tehran day; past it, the next provider
# cooldown_secs = 600        # skipped this long from the second failure in a row (a minute after the first)
# timeout_secs = 15          # per call; a sleeping phone needs a few seconds to wake

[[sms]]
provider = "kavenegar"
key_file = "kavenegar.key"
# template = "houshkar"      # approved template for one-time codes (verify/lookup); needs no sender line
```

Store the password the same way as any provider key (`install -m 600
/dev/stdin /etc/karb/<site>.d/smsgate.key`, then restart). Never write the
phone's address, user or password into this repo.

The daily cap, the cooldown and the "failing since" time are kept in memory:
a restart resets the day's count and ends a cooldown early.

**Keep the phone awake.** On the phone, exempt both the SMSGate app and the
WireGuard app from battery optimisation (Android settings, Apps, the app,
Battery, "Unrestricted" or "Don't optimise"; the wording differs by maker),
and keep it on a charger. On 2026-12-14 Android had put the gateway to sleep
and an owner's setup link was lost (#355). The provider now waits 15 s per
call and tries once more when it cannot connect at all, but an exempted app
is what keeps sign-in codes fast.

**Silent-gateway alarm.** A phone can stop sending without a sound (battery
optimisation, lost network). When smsgate sends start failing, the server
writes an `sms_gateway.failing` event and tells the owner once through
`notify` (the linked Bale chat, and an SMS that goes out through the next
provider); when a send succeeds again it writes `sms_gateway.recovered` and
tells the owner once more. `karb status` has an `sms` line listing the
providers in failover order; it is `degraded` with `smsgate failing since
<time>` while the last record says failing. After a restart the record stays
until a send through the phone succeeds.

Use it for alerts and sign-in codes at low volume, never for marketing: it is
a personal SIM, and operators limit what it may send.

## Two targets

| Target | Where | How it runs | Command |
|---|---|---|---|
| `cloud` | ArvanCloud VM | Docker container behind Caddy | `deploy/deploy.sh cloud <site>` |
| `onprem` | Mini PC in the business | static musl binary + systemd | `deploy/deploy.sh onprem <site>` |

Both read the machine's address from `deploy/<site>.env` (copy
`site.env.example`; the real file is gitignored).

### cloud

`deploy.sh cloud` builds the image for `linux/amd64`, pushes it to `IMAGE`,
then on the VM replaces the `karb-<site>` container. The container:

- mounts `/etc/karb/<site>.toml` as its config and `/var/lib/karb/<site>`
  as `/data` (set `data_dir = "/data"` and `bind = "0.0.0.0:<port>"` in that
  config);
- runs as uid 65532, so the data directory must be writable by it:
  `sudo install -d -o 65532 -g 65532 /var/lib/karb/<site>`;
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
and a musl linker), copies it, `karb-ctl` and the unit files to the machine,
installs `karb-ctl` as `/usr/local/sbin/karb-ctl` and stages the units in
`/usr/local/lib/karb/units/`, then runs `karb-ctl upgrade <site>` there
(below) then runs `karb-ctl deploy <site>` there: upgrade, smoke, and a
rollback to the previous version on failure. The version label is the release
tag (see "Release: deploy by tag"); a build without the default features gets
a `-f.<features>` suffix (`-f.min` for none). The site must have been
provisioned once with `karb-ctl provision`.

## karb-ctl: sites on one host (H0-13)

`deploy/karb-ctl` (installed as `/usr/local/sbin/karb-ctl`, run as root)
owns the lifecycle of every site on an on-prem or VPS host. It reads:

- `/etc/karb/instances`: one line per site, `site host port` (`#` starts a
  comment). It lives on the server only, never in the repo. Site names are
  `[a-z0-9-]`; ports are unique.
- `/etc/karb/ctl.env` (optional): `TRAEFIK_DYNAMIC=<dir>`, the directory
  Traefik's file provider watches, on hosts that already run Traefik (FD-5a).
  Without it no route is written. `FILES_KEEP=<n>`: files archives kept per
  site (see "Backup and restore"). `PAUSED_URL=http://127.0.0.1:<port>`: a
  static server on loopback holding `deploy/traefik/paused.html`, which a
  suspended site's route serves (`suspend` refuses without it when
  `TRAEFIK_DYNAMIC` is set). The job runner's keys live in the same file
  (see "Job runner").

Layout:

- `/etc/karb/<site>.d/` (0700): the site's provider keys, loaded as
  credentials (see Provider keys). `provision` and `upgrade` create it, empty,
  for every listed site; nothing ever deletes it.
- `/usr/local/lib/karb/versions/karb-<label>`: immutable binaries. A
  label that exists with different content is refused.
- `/usr/local/lib/karb/sites/<site>`: the site's own symlink to one version.
  `karb@.service` and `karb-backup@.service` run through it, so upgrading
  one site never moves another.
- `/usr/local/lib/karb/hub/versions/karb-hub-<version>` and the symlink
  `/usr/local/lib/karb/hub/current`: the Bale hub's binaries, the same way
  (see "Bale hub").
- `/usr/local/lib/karb/units/`: the unit files `provision` and `upgrade`
  install into `/etc/systemd/system/` when they changed. They refuse while
  another `karb@` instance on the host has no symlink yet (it would lose
  its binary at its next restart): adopt that site with `provision` first.

| Command | What it does |
|---|---|
| `status [site]` | unit state, pinned version, `/readyz` code, newest backup, per site |
| `provision <site> <binary> [label]` | installs the version, writes `/etc/karb/<site>.toml` (never overwritten), points the symlink, installs the units, enables the site and its daily backup timer, waits for `/readyz`, then writes the Traefik route. A site that already has a database (set up before karb-ctl) is backed up first and adopted |
| `upgrade <site> <binary> [label]` | stops the site, backs it up, closes it ("Maintenance mode"), switches its symlink, starts the new version closed, waits for `/readyz` and checks that visitors are turned away, then opens. A failure before opening puts back the previous binary **and the pre-upgrade database** (the failed one is moved aside, never deleted), restarts and exits non-zero. A binary without maintenance mode goes up open, and goes back over the backup only when nothing was written since |
| `upgrade-release <site> <vX.Y.Z>` | the unattended upgrade, to a release already in `versions/` with the site's feature set: waits for a running backup, stops the site, takes a fresh backup (database **and** files, or no upgrade), closes the site ("Maintenance mode"), starts the new version closed, smokes it, opens; on failure puts version and database back. No visitor writes between the backup and the opening. Refuses a release without maintenance mode, staged unit files that differ from the installed ones, installed units without the recovery before a start, a suspended or stopped site. Exits 0 upgraded, 20 as before, 21 rollback failed, 22 refused. A migration longer than `READY_TIMEOUT` (60 s) goes back cleanly; such a site is upgraded by a person with a higher value (`sudo READY_TIMEOUT=600 karb-ctl upgrade-release ...`) |
| `upgrade-recover <site>` | finishes a `restore` or `rollback` that was cut short ("A cut in the middle"), and takes back an upgrade run that was killed before it opened the site (one that had passed keeps the new version); `upgrade-release` does the second first. Until then other changes to the site are refused (`suspend` and `backup` are not). `--pre-start` is the form `karb-recover@` runs before each start of `karb@` |
| `backup <site>` | runs `karb-backup@<site>` once (database copy, then files archive, as the site's user) and prints the new database file |
| `restore <site> <file> [--damaged]` | takes a safety backup, stops the site, puts the database copy and its files archive in place, keeping what it replaces (`karb.db.before-<time>` with its `-wal` and `-shm`, `storage.before-<time>`, ...), starts and waits for `/readyz`. `--damaged` skips the safety backup of an unreadable database |
| `remove <site>` | stops and disables the site and its timer, removes its route and symlink. Data, backups and config stay |
| `exec <site> -- <args>` | runs `karb <args>` once as the site's own user in its sandbox |
| `smoke <site> [version]` | post-deploy smoke: the binary reports `version`, `karb health --ready`, the home page answers, `audit verify` passes |
| `rollback <site> [--with-backup]` | goes back to the program from before the last successful upgrade ("Going back"). The database stays, and it refuses, changing nothing, without a there-and-back proof, after a new migration, or with a config line the old program does not read; `--with-backup` puts the pre-upgrade one back too, after naming what that loses; usable once per upgrade |
| `suspend <site>` | writes the paused route (same `Host()` rules, every path answered with `paused.html` from `PAUSED_URL`, template `deploy/traefik/karb-paused.yml.example`), then stops and disables `karb@<site>`. Data, backups, config, keys and the backup timer stay |
| `backup-off <site>` | stops the site's daily backup timer and nothing else; the job runner asks for it when a build fails. `resume` starts it again |
| `resume <site>` | enables and starts `karb@<site>`, waits for `/readyz`, then puts the normal route back and the daily backup timer on; a site that does not become ready keeps its paused route |
| `set-host <site> <host> [--drop-old \| --redirect-old]` | moves a site to its own domain (#579): validates the name, rewrites the site's line in `instances` and `base_url` in `<site>.toml` (every other key and the mode stay), writes the Traefik route for the new host (exact `Host()` rules, `www.` redirected permanently to the apex, priority 1002), restarts, waits for `/readyz` and runs `smoke`. The old host keeps being served beside the new one (`karb-<site>-oldhost.yml`); `--redirect-old`, run with the same new host once its certificate is there, turns it into a temporary redirect, and `--drop-old` removes it. Any failure puts the inventory line, config and route files back and restarts on the old values (exit 1; 3 when the site then does not come ready; 75 when another karb-ctl is running). A move in progress is kept under `/usr/local/lib/karb/set-host/<site>/` as a record of that one site (the address it had and its own files), written before and removed after. After a killed run, the next command that changes that site (`set-host`, `suspend`, `resume`, `remove`, `upgrade`, `restore`, `rollback`, `deploy`, `provision`) puts it back first; other sites are not touched. A finished move asked again does nothing. Prints the DNS records to create; never touches DNS |
| `pack-looks <binary> <pack>` | the ids of the looks a pack offers, one a line, `default` first: `<binary> pack directions` run as a throwaway user. Reads only the pack, needs no site; the job runner asks it before it builds a site in a look |
| `pack-apply <site> <pack> [vars-file\|-] [look]` | `karb pack apply --pack <pack>` as the site's own user, in the given look when there is one (`--direction`; `-` stands for no vars file); the vars file (business name, city and the client's other details) is handed to the site's process as a systemd credential, never read by karb-ctl. A running site is restarted afterwards, since the pack switches its modules (#366) |
| `hub-status` | the hub unit's state, its version and `NRestarts`; says so when the hub is not installed |
| `hub-upgrade <binary> <version>` | upgrades the Bale hub (see "Bale hub: upgrades"). Does nothing and exits 0 when `karb-hub.service` is not installed |
| `deploy <site> <binary> <label> [version]` | what `deploy.sh onprem` runs: `upgrade` with `smoke` before the site opens (after it, then `rollback`, for a binary without maintenance mode). Exits 4 when the upgrade itself failed (already rolled back), 1 when the smoke failed and was rolled back, 6 when the rollback failed |

### First install of the recovery unit

A power cut during an upgrade is undone by `karb-recover@<site>.service`
before the site starts. A person installs it, once on each host, after the
founder's yes for that host.

What it changes: one new unit, `karb-recover@.service` (a root oneshot with no
sandbox, so that it sees the backups; it runs `karb-ctl upgrade-recover <site>
--pre-start`), and two lines in `karb@.service`, `Wants=` and `After=` that
unit. Its failure does not stop the site's start. Both need the `karb-ctl` of
the same checkout. Running sites are not restarted, and nothing is enabled.

```sh
# from a checkout of the release, on the host
sudo cp /etc/systemd/system/karb@.service /root/karb@.service.before
sudo cp /usr/local/sbin/karb-ctl /root/karb-ctl.before
sudo install -o root -g root -m 0755 deploy/karb-ctl /usr/local/sbin/karb-ctl
sudo install -m 0644 deploy/karb-recover@.service /usr/local/lib/karb/units/karb-recover@.service
sudo install -m 0644 deploy/karb-recover@.service /etc/systemd/system/karb-recover@.service
sudo install -m 0644 deploy/karb.service /usr/local/lib/karb/units/karb@.service
sudo install -m 0644 deploy/karb.service /etc/systemd/system/karb@.service
sudo systemctl daemon-reload
```

How to check it (`<site>` from `/etc/karb/instances`):

```sh
systemctl cat karb@<site> | grep karb-recover      # Wants= and After=
sudo systemctl start karb-recover@<site>; echo $?  # 0, nothing to do
sudo karb-ctl status <site>                        # active, ready 200, no MAINTENANCE line
```

After the site's next start, `journalctl -u karb-recover@<site>` shows that it
ran first.

The way back (first see that `status` shows no `MAINTENANCE` line):

```sh
sudo install -m 0644 /root/karb@.service.before /etc/systemd/system/karb@.service
sudo install -m 0644 /root/karb@.service.before /usr/local/lib/karb/units/karb@.service
sudo install -m 0755 /root/karb-ctl.before /usr/local/sbin/karb-ctl
sudo rm /etc/systemd/system/karb-recover@.service /usr/local/lib/karb/units/karb-recover@.service
sudo systemctl daemon-reload
```

### Maintenance mode

The file `/var/lib/karb/<site>/maintenance` closes a site while an upgrade is
checked. Only root and the site's user can write it. The server looks at it on
every request, so no restart is needed. While it is there:

- every request answers 503 with `Retry-After: 120`, the header
  `x-karb-maintenance: on` and one Persian sentence (a plain page for a
  browser), except `/healthz` (200, `maintenance`) and `/readyz` (as usual);
- jobs, payment check, reminders, outbox, Bale link polling, engine and the
  other background writers wait, and run afterwards; the Bale hub asks again
  for up to 15 minutes;
- a request with the file's first line in the `x-karb-maintenance` header is
  served as usual (the smoke test). The line must be at least 32 characters,
  e.g. `openssl rand -hex 32`; an empty file lets nothing through.

The file must be readable by the site's user (give it the data directory's
owner, mode 0600).

`upgrade`, `deploy` and `upgrade-release` use it in this order, holding karb-ctl's host lock and
`flock` on `/usr/local/lib/karb/sites/<site>.upgrade.lock` to the end. Each
step is written to `/usr/local/lib/karb/sites/<site>.job` (writable by root
only: phase, previous version, new version, pre-upgrade database copy):

1. `backup`: stop the site, back it up (database and files);
2. write the maintenance file (64 random hex characters, mode 0600, the data
   directory's owner; never printed, logged or put on a command line);
3. `switched`: switch the symlink, start, wait for `/readyz`, check that a
   request without the value is turned away, smoke test with the value
   (`upgrade` alone has no smoke test);
4. passed: `opened`, remove the maintenance file, remove the job. Failed:
   restore the previous database and version, remove the file, start.

A target release is refused when its binary does not contain
`x-karb-maintenance`, the sign that it has this mode.

`karb-recover@<site>` runs `karb-ctl upgrade-recover <site> --pre-start` before
each start of `karb@<site>` (a unit of its own: the site unit's commands, even
with `+`, do not see the backups). It never waits for a lock and never calls
`systemctl`, so the script that starts the site is not blocked: with the upgrade
lock held it does nothing.
With the lock free (the script is gone: a power cut) it puts back the previous
version and database of an upgrade that had not opened the site, and removes
the file; one that had passed stays on the new version. A file with no job is
removed, so a file written by hand lasts only until the next start. A job in
`switched` whose file was removed by hand counts as opened.
`karb-ctl status` prints a `MAINTENANCE` line (`"maintenance": true` with
`--json`) for a closed site.

`/readyz` answers on loopback only, so `karb-ctl` probes
`http://127.0.0.1:<port>/readyz` with `curl` on the host; it waits up to 60 s
(`READY_TIMEOUT`).

Bring up a new site:

```sh
echo 'example example.ir 8083' | sudo tee -a /etc/karb/instances
sudo karb-ctl provision example ./karb v0.1.0
read -rs PASSWORD
printf '%s\n' "$PASSWORD" | sudo karb-ctl exec example -- user add --config /etc/karb/example.toml --username admin --role admin
unset PASSWORD
sudo karb-ctl status
```

Move a site to its own domain (the DNS part is yours, karb-ctl never does it):

```sh
sudo karb-ctl set-host example example.ir                  # both addresses are served
sudo karb-ctl set-host example example.ir --redirect-old   # once https://example.ir/ answers
```

A site the job runner made can be given its domain from the control room (verb
`set-host`; add it to the agent's `allowed_verbs` and set `public_ipv4` in
`agent.toml`: without the verb listed, the panel says the server's programs are
old). The control room checks the new name's certificate by asking this host's
public address, so where the control room runs on the same box, the box must be
able to reach its own public address. Which
CDN a name stands behind is read from the list shipped as `cdn-ranges.txt`; to
renew it without a build, put a new copy in the control room's data folder. On the host, this prints what such a job would do and changes
nothing:

```bash
sudo karb-job-runner --dry-run-set-host <site> <domain>
```

Create these records at the registrar or DNS provider (the command prints
them too; set `KARB_PUBLIC_IPV4` to have it print the address):

```
example.ir      A  <this host's public IPv4>
www.example.ir  A  <this host's public IPv4>
```

Let's Encrypt (HTTP-01) issues the certificate on its own once both names
resolve to this host; no wildcard is needed. Refused: an unknown site, a name
already used by another site, a name that is not plain lowercase DNS (scheme,
port, path, IP, uppercase, `www.`), a name another route file holds, a
suspended site, and a route file karb-ctl did not write. Rollback is automatic when the restart, readiness or smoke
fails (files restored, site restarted on the old host); to undo a successful
move run `set-host <site> <old-host>` again. A second move replaces the old-host
file, so the very first host is no longer routed.

A route file in `TRAEFIK_DYNAMIC` that karb-ctl did not write (its first
line isn't `# Generated by karb-ctl`) is never overwritten or removed;
`provision` refuses until it is moved away.

`deploy/test-ctl.sh` (run in CI) exercises every command in a temporary root
with stub `systemctl`, `systemd-run` and `curl`, including an upgrade to a
broken build that rolls back both binary and database, and hub upgrades
that fail `karb-hub check` or crash-loop and roll back.

### Site care: the numbers a person watches

`karb-care` writes counts, sizes and times about each site to
`/var/lib/private/karb-care/<site>/`; `karb-ctl status --json` adds them to each
site as `care` (memory and disk use of a site are reported apart, as `usage`).
It never keeps a line of a log or a row of a database.

| job | when | what |
|---|---|---|
| `errors` | hourly | lines at level ERROR in 24 hours |
| `cert` | daily | when the certificate ends, from a handshake on this host |
| `check` | Friday 05:30 | `integrity_check` on the newest backup copy, lowest priority, never while a backup runs |

A restore by `karb-ctl restore` writes its date; until then the site has never
been proven restorable. `care-install` puts this on a host and
`care-install --undo` takes it away and puts the earlier `karb-ctl` back. The
sites are not restarted.

## karbaft-ops: password-free operations (OPS-1)

`deploy/karbaft-ops` (installed root-owned as `/usr/local/sbin/karbaft-ops`)
is the only command an operator may run as root without a password. It
offers a fixed list of operations and nothing else; everything that changes
a version, a database or a unit (`karb-ctl upgrade`, `restore`, `exec`,
`hub-upgrade`, `rollback`, ...) still needs `sudo` with the password, except
`upgrade` (FD-50, below), which installs only the release staged by
`ship-karb.sh`. Why,
the exact sudoers change and how it was tested under sudo-rs:
`deploy/SUDOERS-PROPOSAL.md`.

| Operation | What it runs |
|---|---|
| `status` | `karb-ctl status <site>` |
| `hub-status` | `karb-ctl hub-status` |
| `smoke [vX.Y.Z]` | `karb-ctl smoke <site> [vX.Y.Z]` |
| `backup` | `karb-ctl backup <site>`, guarded (below) |
| `site-status` | `karb-ctl exec <site> -- status --config /etc/karb/<site>.toml` |
| `audit-verify` | `karb-ctl exec <site> -- audit verify --config ...` |
| `wallet-show` | `karb-ctl exec <site> -- wallet show --config ...` (read-only) |
| `logs <karb\|hub\|backup> <minutes> [warning\|info]` | `journalctl` for `karb@<site>`, `karb-hub` or `karb-backup@<site>`, over the last 1..1440 minutes, priority `info` unless `warning` is given, masked (below) |
| `metrics` | state, PID, RSS (kB), CPU seconds, seconds up and `NRestarts` of `karb@<site>.service`, `karb-hub.service`, `karb-backup@<site>.timer` and `.service` |
| `upgrade <vX.Y.Z>` | karbaft only: the staged release, checked, then `karb-ctl upgrade`, `hub-upgrade`, `smoke` (below) |
| `help` | the usage |

```sh
sudo -n /usr/local/sbin/karbaft-ops metrics
sudo -n /usr/local/sbin/karbaft-ops logs hub 30 warning
sudo -n /usr/local/sbin/karbaft-ops --site other status   # a site listed in /etc/karb/instances
```

Exit codes: 0 done, 2 a refused argument, 3 a refused environment or
install, 4 a backup or upgrade refused for now, 5 a refused staged release,
7 a backup whose database copy is saved and files are not, otherwise the code of the command that failed (`site-status` exits 1
degraded, 2 critical).

How it stays narrow:

- **Arguments**: at most six, each `[A-Za-z0-9._-]{1,32}`, then checked per
  operation (the version is `vX.Y.Z`, minutes `1..1440` without sign or
  leading zero, units and priorities from fixed lists, the site listed once
  in `/etc/karb/instances`). Nothing the caller types is passed on except a
  validated site name and version; there is no `exec` pass-through.
- **Environment**: it re-executes itself under `env -i` with
  `PATH=/usr/sbin:/usr/bin` and `LANG=C.UTF-8`, through `/usr/bin/bash -p`
  (which ignores `BASH_ENV`, `SHELLOPTS` and exported functions). It calls
  every program by absolute path and uses no `eval` and no `sh -c`.
- **Logs**: journalctl always runs with `--no-pager`, `--lines=2000`, a
  bounded `--since`, `PAGER=cat`, `SYSTEMD_PAGER=cat` and
  `SYSTEMD_PAGERSECURE=1`, and its output goes through `head -c 262144`
  (256 KiB; a longer window is cut there).
- **Audit**: every invocation, refused or not, is logged with
  `logger -t karbaft-ops` (caller from `SUDO_USER`, the operation, cleaned
  arguments, the result); if logging fails nothing runs. Read it with
  `sudo journalctl -t karbaft-ops`.

### What it trusts, and checks before every run

Each path below and every directory above it must be owned by root, not a
symlink (except where the table says how a link is checked) and not group-
or other-writable; anything else is refused with exit 3 before any
operation runs.

| Relied on by | Paths |
|---|---|
| itself | `/usr/local/sbin/karbaft-ops` (run as root, by that path) |
| the system tools it calls | `/usr/bin/bash`, `du`, `env`, `head`, `find`, `sed`, `readlink`, `wc`, `systemctl`, `systemd-run`, `journalctl`, `logger`, `flock`, `df`; `/usr/sbin`, `/usr/bin` (karb-ctl's `PATH`: curl, awk, sha256sum, ... live there). A tool may be a chain of symlinks (Ubuntu 26.04: `env`, `head`, `readlink`, `wc` point into uutils under `/usr/lib/cargo/bin/coreutils/`, `df` to `gnudf`): every link must be root's, in a trusted directory, at most 8 deep, and end at a trusted file |
| karb-ctl | `/usr/local/sbin/karb-ctl`, `/etc/karb/instances`, `/etc/karb/ctl.env` (sourced, if present) |
| the units karb-ctl starts | `/etc/systemd/system/karb@.service`, `karb-backup@.service`, `karb-backup@.timer`, `karb-recover@.service` and `karb-hub.service` (if present), and every drop-in directory and file for them or for this site's instances (`karb@<site>.service.d/` ...) |
| the site | `/etc/karb/<site>.toml`, `/etc/karb/<site>.d/` and its files |
| the binaries the units run | `/usr/local/lib/karb/sites/<site>`: root's symlink to an absolute `/usr/local/lib/karb/versions/karb-*` that is a regular, trusted file (no `..`, no relative target, no symlink chain); the same for `hub/current` into `hub/versions/karb-hub-*` |
| `backup` | `/run` and `/run/karbaft-ops-backup.lock` |

Not checked individually: unit files systemd may also read from `/run/systemd/system`
and `/usr/lib/systemd/system` (both root-only by the distribution), and the
contents of the binaries, which the release process vouches for (see
"Later" below). On Debian systems where `/usr/local` is group-writable by
`staff` the check refuses; that is a real hole, fix it with `chmod g-w`.

### Backup is a write: guarded

`backup` takes an exclusive `flock` on `/run/karbaft-ops-backup.lock` (only
one at a time; `/run` is root's, so the lock file cannot be planted), then
refuses (exit 4) when the newest `karb-*.db` in
`/var/lib/private/karb-backups/<site>/` is under 10 minutes old, or when
the free space there is under what `storage/`, `engine/`, `themes/` and
`apps/` take plus the larger of 2 GiB and 3 times the database (`karb.db` plus
its WAL). Only then does it run `karb-ctl backup <site>`.
Retention is the backup unit's own: every run of `karb-backup@<site>`
(timer or manual) is `karb backup --keep-days 30`, which deletes its own
backups older than 30 days. So manual backups add at most 6 an hour, each
counted against the free-space floor, and age out with the daily ones.

### What it prints: no secrets, no personal data

| Operation | Prints |
|---|---|
| `status` | site, host name, unit state, version label, `/readyz` code, newest backup file name |
| `hub-status` | unit state, version label, `NRestarts` |
| `smoke` | the version check, then `ok: N events, head seq S hash H` from `audit verify` (the home page and health probes print nothing) |
| `site-status` | migration counts, heartbeat age, audit chain state and event count, outbox counts, provider *names* (`messenger: bale; ai: <ids>`), key files as "N readable" or path + reason, backup age |
| `wallet-show` | mode, balance, held and available rial, holds (id, capability, amount, expiry), spending per capability: the business's own figures, no customer data |
| `metrics` | numbers per fixed unit |
| `logs` | journal lines of the site, hub or backup unit, which can hold personal data: client IP addresses (sign-in throttling), and whatever an error message quotes (a provider's reply, a phone number, a token). So every line is masked before the byte cap: `password=`/`token:`/`key=`/`secret`/`authorization`/`cookie`/`session`/`otp` values, `Bearer` tokens, strings of 32+ token characters, e-mail addresses, IPv4 addresses, Iranian mobile numbers (Latin or Persian digits) and every run of 8+ digits become `<redacted>`, `<email>`, `<ip>`, `<phone>` or `<number>`. Unit names (`karb@karbaft.service`), timestamps and short numbers stay. It is best effort: a name or an address written in prose is not recognised, so treat `logs` output as internal and do not paste it into tickets or chats |

`deploy/test-ops.sh` (run in CI) builds a copy with its install constants
pointed at a temporary root (stub `karb-ctl`, `systemctl`, `systemd-run`,
`journalctl`, `logger`, `flock` and `df`), runs every operation, and checks
that bad operations, extra arguments, injection (`;`, `$( )`, backticks,
newlines, options, `../`, paths), unknown units, out-of-range numbers, a
hostile environment (`PATH`, `SYSTEMCTL`, `KARB_ETC`, `LD_PRELOAD`,
`BASH_ENV`, pagers, exported functions), a symlinked or writable install,
every trusted path above made writable, missing or redirected (site and hub
links outside their directory, relative, chained or dangling; writable or
symlinked drop-ins), the backup guards, and the log masking all behave. The
shipped file has no test switch: the test checks it carries the production
constants.

`deploy/test-ops-sudo-rs.sh` (Docker, not in CI) runs the real wrapper and
the proposed sudoers files under sudo-rs in an `ubuntu:26.04` container; its
results are in `deploy/SUDOERS-PROPOSAL.md`.

### upgrade: the staged release, one command (FD-50)

```sh
# on the laptop: build, tag and stage (writes /tmp/karb-release/SHA256SUMS)
~/.local/share/karbaft-ops/ship-karb.sh vX.Y.Z "note"
# on the karbaft host, no password:
sudo -n /usr/local/sbin/karbaft-ops upgrade vX.Y.Z
```

`ship-karb.sh` stages `karb-vX.Y.Z`, `karb-hub-vX.Y.Z`, `karb-agent-vX.Y.Z`
and `SHA256SUMS` (their sha256 from the build output, bare names) in
`/tmp/karb-release/` and checks them there with `sha256sum -c`. The wrapper,
in this order:

1. takes only a `vX.Y.Z` argument (no `--site`: karbaft only);
2. reads the running label and keeps its feature suffix (`v0.18.4-f.leads`
   → `vX.Y.Z-f.leads`); refuses a version lower than the running one and a
   label that is not `vA.B.C[-f.<features>]`;
3. takes the upgrade lock (`/run/karbaft-ops-upgrade.lock`; exit 4 if held);
4. checks `/tmp` is root's and sticky, and that `/tmp/karb-release`,
   `SHA256SUMS`, `karb-<v>` and `karb-hub-<v>` are the operator's (`bm`),
   no symlinks, one hard link each, not group- or other-writable, under
   256 MiB (exit 5 otherwise);
5. copies them into `/var/lib/karbaft-ops-upgrade` (root, 0700), checks the
   copies against `SHA256SUMS` (≤ 4 KiB, ≤ 32 lines, each `<sha256>  <name>`,
   both names exactly once), then runs each copy with `--version` under a
   throwaway sandboxed user (`systemd-run`, `DynamicUser`, `PrivateNetwork`):
   it must print `karb X.Y.Z` / `karb-hub X.Y.Z`;
6. checks room for the pre-upgrade backup (the `backup` rule; exit 4);
7. runs `karb-ctl upgrade karbaft <copy> <label>` (backup first, rolls back by
   itself when the new version is not ready), `karb-ctl hub-upgrade <copy>
   <v>` (rolls back when the hub does not stay up), `karb-ctl smoke karbaft
   <v>`; a failed smoke runs `karb-ctl rollback karbaft --auto` if this run
   changed the version (back over the backup only if nothing was written;
   otherwise the site is closed for a person). Any failure stops with the step and karb-ctl's exit code;
8. deletes its copy; logs every step (`journalctl -t karbaft-ops`).

Root never writes into `/tmp/karb-release`. The checksum proves the file
installed is the one staged and checked, not who built it; a signed release
manifest is still the later hardening (`deploy/SUDOERS-PROPOSAL.md`, FD-50).
Going back to an older version, changing features and every other site stay
`sudo karb-ctl` with the password. Tests: `deploy/test-ops.sh` (stage,
manifest, version, guards and failure cases).

## karb-host-ops: routine root steps on arvan-box (FD-50)

`deploy/karb-host-ops` (installed root-owned as
`/usr/local/sbin/karb-host-ops`, 0755) is the only command the `ubuntu`
account is granted for root work on the site host, through one sudoers line
(`/etc/sudoers.d/92-ubuntu-host-ops`, text in `deploy/SUDOERS-PROPOSAL.md`).
It is built like karbaft-ops (`bash -p`, re-exec under `env -i`, every tool
and path it relies on must be root's, one run at a time, every run logged
with `logger -t karb-host-ops`) and has exactly three verbs:

| Verb | What it does | Refuses |
|---|---|---|
| `install-new-sites <vX.Y.Z> <features>` | installs `/tmp/karb-agent-stage/karb-<v>-f.<features>` as the immutable `/usr/local/lib/karb/versions/karb-<v>-f.<features>` (root, 0755) and points `/usr/local/lib/karb/releases/new-sites` at it by `rename(2)`: the job runner's default release for new demo sites | a stage that is not `ubuntu`'s, a symlink, a second hard link, group- or other-writable, over 256 MiB; a name not in `/tmp/karb-agent-stage/SHA256SUMS` or not matching it; a binary whose sandboxed `--version` is not `karb X.Y.Z`; other bytes under an already installed name |
| `install-packs <dir under /home/ubuntu>` | copies `<dir>/packs/<name>` (without following links) into root's copy, checks it, makes it root's with `go=rX`, moves it to `/usr/local/share/karb/packs/.versions/<name>.<stamp>` and swaps `packs/<name>` (a symlink) to it by `rename(2)`; keeps the previous version, removes older ones; a pack installed earlier as a plain directory is moved into the store once | a path outside `/home/ubuntu`, with `..` or a hidden component, deeper than 4 levels; any directory on the way not `ubuntu`'s or writable by others or a symlink; a symlink, fifo or device anywhere in the tree; an entry that is not a directory with a job-runner pack name (`[a-z][a-z0-9-]{1,30}`) and a `pack.json`; no pack, more than 64 packs, 4096 files or a file over 16 MiB. One bad entry refuses the whole run |
| `upgrade-site <site> <vX.Y.Z> <features>` | `karb-ctl upgrade-release <site> <v>`; its exit code (0, 20, 21, 22) is passed on | a site not listed once in `/etc/karb/instances` **and** once in `/var/lib/karb-agent/provisioned` (so every hand-made customer site); a version not installed yet; a feature change; a version lower than the running one; too little disk for the pre-upgrade backup |

```sh
# the agent, from the laptop: stage a demo binary and its checksum, then install it
ssh arvan-box 'rm -rf /tmp/karb-agent-stage && mkdir -m 755 /tmp/karb-agent-stage'
scp karb-v0.19.0-f.leads.appointments.shop SHA256SUMS arvan-box:/tmp/karb-agent-stage/
ssh arvan-box 'sudo -n /usr/local/sbin/karb-host-ops install-new-sites v0.19.0 leads.appointments.shop'
# packs: rsync the repo's packs/ into a directory of ubuntu's, then
ssh arvan-box 'sudo -n /usr/local/sbin/karb-host-ops install-packs /home/ubuntu/packs-stage'
# a demo site the runner made
ssh arvan-box 'sudo -n /usr/local/sbin/karb-host-ops upgrade-site demo-1 v0.19.0 leads.appointments.shop'
```

`SHA256SUMS` in the stage is `sha256sum`'s format with bare names
(`<sha256>  karb-v0.19.0-f.leads.appointments.shop`). Exit codes: 2 a
refused argument, 3 a refused environment or install, 4 refused for now
(lock, disk), 5 a refused stage, pack or site, otherwise karb-ctl's code.
`/etc/karb/ctl.env` should name the same places: `RELEASES_DIR=/usr/local/lib/karb/releases`,
`PACKS_DIR=/usr/local/share/karb/packs`. Tests: `deploy/test-host-ops.sh`
(in CI).

Install (the founder, once, on arvan-box; the repo checked out or the two
files copied to `~`):

```sh
sudo install -o root -g root -m 0755 deploy/karb-host-ops /usr/local/sbin/karb-host-ops
printf '%s\n' '# /etc/sudoers.d/92-ubuntu-host-ops: FD-50 (deploy/SUDOERS-PROPOSAL.md)' \
  'Defaults!/usr/local/sbin/karb-host-ops env_reset' \
  'ubuntu ALL=(root) NOPASSWD: /usr/local/sbin/karb-host-ops' >/tmp/92-ubuntu-host-ops
sudo visudo -c -f /tmp/92-ubuntu-host-ops \
  && sudo install -o root -g root -m 0440 /tmp/92-ubuntu-host-ops /etc/sudoers.d/92-ubuntu-host-ops \
  && sudo visudo -c && rm /tmp/92-ubuntu-host-ops
sudo -n /usr/local/sbin/karb-host-ops help     # the three verbs; any "refused: <path>" names what to fix
# undo: sudo rm /etc/sudoers.d/92-ubuntu-host-ops /usr/local/sbin/karb-host-ops
```

While `ubuntu` keeps cloud-init's `NOPASSWD: ALL`, the line adds no power;
the wrapper is the boundary the agent keeps to, and becomes the enforced one
when that grant is removed (a separate decision).

## Moving a host from `ground` to `karb` (FD-33, #130)

The engine was called `ground` until FD-33. A host set up by `ground-ctl`
keeps that layout (`/etc/ground`, `/usr/local/lib/ground`,
`/var/lib/private/ground[-backups]`, `ground@<site>` units, and
`ground-hub.service` with `/var/lib/private/ground-hub` when it runs the Bale
hub) until it is moved once, together with the first release built as
`karb`. A `ground-ctl` host cannot take a `karb` binary through
`karb-ctl deploy` before that move.

```sh
# on the host, with the release binaries and deploy/ (karb-ctl, the units,
# karb-hub.service, this script) in one directory
sudo ./migrate-ground-to-karb ./karb <label> ./karb-hub <version>           # dry run: prints the plan
sudo ./migrate-ground-to-karb --apply ./karb <label> ./karb-hub <version>   # does it
```

`--apply` stops the hub and every `ground@<site>` with its backup timer,
copies each database, `hub.db`, `/etc/ground` and `/etc/bale-hub/hub.toml` to
`/var/lib/private/ground-to-karb-<time>`, moves the trees to their `karb`
names (`ground.db` becomes `karb.db`, `ground-*.db` backups become
`karb-*.db`, each config's `data_dir` becomes `/var/lib/karb/<site>`; the
hub's state directory becomes `/var/lib/private/karb-hub` with `hub.db` and
its links unchanged, and `db_path` and `bale_token_file` in `hub.toml` follow;
`/etc/bale-hub` keeps its name), installs the binaries (`versions/karb-<label>`,
`hub/versions/karb-hub-<version>`), `karb-ctl` and the units, then starts
`karb@<site>` (checked on `/healthz`) and then `karb-hub` (it must stay
active). It prints the exact rollback and the follow-ups (anything reading
the old backup directory, such as an off-host copy script, must read
`/var/lib/private/karb-backups/<site>` and `karb-*.db`). The ground units,
`ground-ctl` and old binaries stay until the rollback window ends. It refuses
when both layouts exist and does nothing when the host is already moved.
Ports, and so the Caddy or Traefik routes, are unchanged. Plan the cutover as
an rfc-flow deploy.

## Release: deploy by tag (H0-14)

A production deploy ships a tagged release and nothing else:

- `deploy.sh` refuses (exit 4, before building) a tree with uncommitted
  changes or a `HEAD` without a `v*` tag. Tag with `scripts/promote vX.Y.Z`,
  check it out, then deploy. A lab or staging site opts out with
  `PRODUCTION=0` in its `deploy/<site>.env`; its version is then the commit
  (or the content hash on a dirty tree).
- The binary reports the tag: `karb --version` prints `karb X.Y.Z`. The
  version comes from `KARB_VERSION` at build time (`deploy.sh` sets it; the
  Dockerfile takes it as a build argument), else `git describe` over `v*`
  tags (`0.1.0-5-gabc1234` past a tag), else the Cargo version.
- After the switch, a smoke test runs on the host: the version, `karb
  health --ready`, the home page and `karb audit verify`.
- Every release builds both binaries from the same tree, features and
  version: the Dockerfile exports `/karb` and `/karb-hub`. The release
  upgrades each site (`karb-ctl upgrade` or `deploy`), then the hub on
  hosts that run one: copy `karb-hub` to the host and run
  `sudo karb-ctl hub-upgrade <file> vX.Y.Z` (see "Bale hub: upgrades").
- The Dockerfile compiles on the build machine's own CPU and cross-compiles
  to the target (zig as the C compiler, rust-lld as the linker), and keeps
  cargo's registry and build folder in BuildKit cache mounts: a release after
  a small change rebuilds only what changed. The caches live in the local
  builder; `docker builder prune` makes the next build cold again.
- The image is built in CI before a tag, not only after it (#476). The
  `release-image` workflow builds `deploy/Dockerfile` for amd64 with the
  production features, without pushing, and starts the three binaries. It
  runs on a pull request that changes the Dockerfile or the workflow itself,
  every night on `dev` when `dev` moved, and by hand. Before tagging, look at its last run on `dev`; if
  `dev` moved since, start one (Actions → release-image → Run workflow, or
  `gh workflow run release-image --ref dev`) and tag when it is green. It is
  not a required check: a cold build takes tens of minutes.
- When a tag's build fails all the same: the tag stays and is never reused
  or moved (others may have fetched it). Fix on `dev`, release the next patch
  version, and say in that version's release notes that the failed one never
  shipped.
- On-prem, the site stays closed to visitors until the new version has passed
  readiness and smoke; a failure puts back the program and the database from
  before the upgrade, with nothing lost.
- Cloud, a failed smoke exits 5 and prints the previous image; roll back by
  hand (`docker run` the previous image with the same flags). The database is
  not restored on this target.

## Measuring

The success metric is monthly infra cost and RAM per site. After a deploy:

```sh
ps -o rss= -p "$(pgrep -f 'karb serve' | head -1)"   # resident memory, KiB
```

Record idle RSS and RSS under light load in `docs/metrics.md`.

## Release gate: personal data

`deploy.sh` refuses (exit 3) to deploy a build that **contains the leads module**
until privacy-safe event payloads have landed (H0-3, marked by
`crates/core/tests/event_privacy.rs`). Without them, every lead's name, phone
and message would be copied into the immutable event log.

Build without leads by setting `FEATURES=` (empty) in `deploy/<site>.env`.
Such a build has no lead entity: forms targeting `lead` never store anything,
and `karb pack apply` refuses a pack whose forms target an entity the build
cannot accept. A server deployed by hand is bound by the same rule.

The shop module is a build feature too, and it is off unless asked for: a
store's binary is built with `FEATURES=leads,shop`. A build without `shop`
(the default, `FEATURES=leads`, and `FEATURES=`) has no shop screens in the
dashboard, no `shop` commands and no purchase-request intake, so it takes no
names or phone numbers through the shop.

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
# site_cap_bytes = 21474836480    # all files of the site together (here 20 GiB); default 0 = no cap.
#                                  # Uploads past it get 507 storage.site_full; reads and deletes still work.

# cloud: an S3-compatible bucket
# backend = "s3"
# [storage.s3]
# endpoint = "https://<provider endpoint>/"
# bucket = "<bucket>"
# region = "<region>"
# access_key = "<access key id>"
# secret_key_file = "s3.secret"   # /etc/karb/<site>.d/s3.secret (see Provider keys)
```

With a bucket, browsers upload parts straight to it through presigned URLs,
so the bucket needs a CORS rule allowing `PUT` from the site's origin and
exposing the `ETag` header. With `local`, the site signs its own part and
download URLs (`/blob/part`, `/blob/get`) with a key it creates in
`storage/signing.key`.

**Uploading from a script** (onboarding scripts do this for a site's media),
with a signed-in session that has `storage:write`:

1. `POST /v1/storage/uploads` with `{"filename", "content_type", "size_bytes"}`
   (optional: `kind`, `subject_id`, `expires_in_hours`). The answer carries the
   upload's id and one URL per part, each with its part number.
2. `PUT` each part to its URL and keep the `ETag` header of every answer.
3. `POST /v1/storage/uploads/{id}/complete` with
   `{"parts": [{"part_number": <number from step 1>, "etag": "<ETag>"}]}`.
   The field names are exactly `part_number` and `etag`; anything else in the
   body is refused with `422`.

A file no larger than `max_small_bytes` can skip the three steps:
`POST /v1/storage/small?filename=&kind=&subject=` with the file as the raw body.

Each owner has a quota (unfinished uploads count against it until they
finish or the hourly sweep aborts them after 24 hours). Files with an expiry
and spent or expired share links are removed by the same sweep. Usage is
recorded in the wallet under `storage` (`gb_uploaded`, `gb_downloaded`);
price it with `[[wallet.prices.units]]`.

`karb backup` copies the database only. On-prem, the backup unit then
archives `<data_dir>/storage` beside it (see "Backup and restore"); a
`local_dir` outside the data directory needs your own copy. In the cloud,
the bucket is the copy.

## Backup and restore (H0-6)

`karb backup --config <file> --dir <dir> [--keep-days 30]` writes
`<dir>/karb-<UTC time>.db`, a consistent copy taken while the site keeps
running, then deletes its own backups older than `--keep-days` (other files
in `<dir>` are never touched). It prints the new file's path.

On-prem, the daily timer does this as the site's user, then runs
`karb-ctl backup-files`, which writes `karb-<UTC time>.files.tar` beside the
database copy: `storage/`, `engine/`, `themes/` and `apps/` from the data
directory (regular files and folders only; unfinished uploads and links are
left out). Nothing else in the data directory is carried, set-aside copies
(`themes.before-*` and the like) included. Restore, `upgrade` and `status` go by the `.db` file. `karb-ctl`
must be installed with the unit:

```sh
sudo install -m 0755 deploy/karb-ctl /usr/local/sbin/karb-ctl
sudo install -m 0644 deploy/karb-backup@.service deploy/karb-backup@.timer \
  deploy/karb-recover@.service \
  /usr/local/lib/karb/units/        # installed by the next provision or upgrade
sudo systemctl enable --now karb-backup@<site>.timer   # 03:30 ± 30 min
sudo systemctl start karb-backup@<site>                # one now
sudo ls /var/lib/private/karb-backups/<site>/
```

**Retention.** Database copies are kept 30 days. Files archives are counted:
the newest 7 stay, or `FILES_KEEP=<n>` in `/etc/karb/ctl.env` (a positive
number, on its own line with no trailing comment). The setting is read at
every backup; any other value removes no archive and says so in the journal.
Every set counts, so a manual backup or an upgrade takes one of the places and
7 archives can be less than 7 nights. The archive just written and the one a
restore is using are never removed by that run. Restoring a database copy
older than the archives kept restores the database only, and the command says
the files were not restored: they stay as they are.

**Disk.** Each night adds one database copy and one files archive. The files
can take up to 7 times the size of those four directories (8 while the new
archive is being written). An archive identical to the one before it is stored
once (a hard link), so a site whose files do not change keeps one whatever the
number is; the lower number matters for a site whose files change between
backups, where every night is a full copy. The archive is not compressed. `karb upgrade` backs up with the site stopped, so it stays down
for as long as the files take to archive.

**Short disk.** The database copy is made first. The archive is written only
if, after it, at least 2 GiB (or 3 times the database, if more) stays free
(`FILES_RESERVE_KB`), and it gets its name only when complete. Otherwise the
unit fails: the database copy is there, the files are not in that set, and an
`upgrade` or `restore` goes on with a warning. The unit's
`OnFailure=karb-backup-alert@<site>.service` posts a line to the off-site
group once that alert unit is installed (below).

`karb-ctl backup <site>` exits 0 when database and files are saved, 7 when the
database copy is saved and the files are not, and otherwise no new copy was
made.

Copy backups off the machine too: a disk failure takes the backup
directory with it. Backups hold personal data: keep them private, and know
that a lead erased today stays in older backups until they rotate out.

### Rolling out the files backup (`rollout-backup`)

One command per host replaces `karb-ctl` and the shared `karb-backup@` units
with those of the release, after which every site's backup carries its files.
Run it as root from a clean checkout of the release tag (it refuses anything
else). It also refuses a release whose `karb-ctl` lacks `backup-files` or any
command the installed one has.

```bash
bash deploy/rollout-backup --check     # looks, changes nothing
bash deploy/rollout-backup             # installs; no site restarts
bash deploy/rollout-backup --morning   # the next day
bash deploy/rollout-backup --back      # puts back what was installed before
```

The install backs up the biggest site and reports the memory peak of that run.
If the backup fails, runs out of memory, writes no files archive or does not
match its checksums, everything is put back; the same after Ctrl-C or a lost
terminal. After `kill -9` or a power cut run `--back`. A peak at the limit with
a successful backup is reported and left installed. `--back` takes back the
last rollout only, and refuses, changing nothing, when `karb-ctl` or a unit is
no longer what that rollout installed or found (a later release or a deploy
replaced it). A finished rollout does not stand in the way of the next
release's. `--back` restores the units
first and `karb-ctl` second: the new unit calls `karb-ctl backup-files`, which
an older script does not have.

### Restore drill (`restore-drill`)

Proves backup and restore on a host, on a spare site of its own. Run it as root
from a clean checkout of the release tag to be rolled out (it refuses anything
else); it uses that checkout's
`karb-ctl` and backup unit from a side path, for the spare only. Nothing is
installed for the other sites.

```bash
bash deploy/restore-drill --check <spare> <port> <live>   # looks, changes nothing
bash deploy/restore-drill <spare> <port> <live>
```

`<spare>` is a name that is not in `/etc/karb/instances` (an old folder of that
name is moved aside and put back), `<port>` a free local port, `<live>` any
listed site, whose program the spare runs. It takes a backup, checks the memory
peak, loses the files and restores them, checks that a damaged copy of the set
is refused, restores over a damaged database, and then takes everything back.
The last lines are a short report ending in `UNCHANGED`, or naming what
differs. It stops at the first unexpected result, and the take-back runs also
after Ctrl-C or a lost terminal. After `kill -9` or a power cut run
`bash /root/drill-undo.sh`.

### Off-site copy (`karb-offsite`)

`deploy/karb-offsite` sends each site's newest nightly database copy (never
the files archive) off the host
as a document in a private Bale group, encrypted (zstd, then OpenPGP to a
public key; the private key stays with the operator, on no server). An
optional mirror goes to Telegram, only through `TG_PROXY`. Bale is always
reached directly. A backup older than 26 h is refused (its timer did not
run), every upload must come back `ok`, and the caption records the sha256
of the database and of the ciphertext. A failure posts one line to the same
group (`karb-offsite-alert.service`).

```sh
sudo install -m 0755 deploy/karb-offsite /usr/local/sbin/karb-offsite
sudo install -m 0644 deploy/karb-offsite.service deploy/karb-offsite.timer \
  deploy/karb-offsite-alert.service deploy/karb-backup-alert@.service /etc/systemd/system/
sudo install -m 0644 offsite.pub.asc /etc/karb/offsite.pub.asc   # the public key only
sudoedit /etc/karb/offsite.env    # 0600 root: BALE_BOT_TOKEN, BALE_CHAT_ID
                                  # optional: TG_BOT_TOKEN, TG_CHAT_ID, TG_PROXY
sudo systemctl daemon-reload && sudo systemctl start karb-offsite   # one now
sudo systemctl enable --now karb-offsite.timer                      # 04:30 daily
```

Restore from a copy: download the document, then on the operator's machine
`gpg --decrypt <file> | zstd -d > karb-<time>.db`, compare its sha256 with
the caption, copy it to the host and run `karb-ctl restore` as below.

### A cut in the middle of a restore or rollback

Both copy everything they will put in place first, then write
`/usr/local/lib/karb/sites/<site>.swap` and sync it, and only then move
anything. While that file exists nothing opens the database: `karb@`,
`karb-backup@` and `karb-home-commit@` do not start, and `exec` refuses.
`karb-recover@` (before each start) or `karb-ctl upgrade-recover <site>` (by
hand, after a killed script) finishes the swap; running it again is safe. A cut
before the file is written leaves the site as it was. The upgrade's own way
back goes through the same file.

So the unit files must be the current ones. `restore` and `rollback` install
the staged ones from `/usr/local/lib/karb/units` when the installed ones would
not hold a start back, and refuse, changing nothing, if that does not help.
`bash deploy/test-cut.sh` cuts both at every step.

### Whole backups

A backup is good when it is whole: the database copy and its files archive.
`restore` of a copy with no archive beside it (the backup unit died between the
two, the archive was rotated away past `FILES_KEEP`, or the file was copied
alone) says so and changes nothing; `--database-only` names it on purpose.
`status` shows the newest whole backup (`newest_whole_backup`) and says when the
newest one is not. The next backup that succeeds removes the unfinished
database copies (`.karb-STAMP.db.partial`) older than its own.

### Going back

`rollback <site>` keeps the present database, so nothing written since the
upgrade is lost. It does so only when it can find out, then and there, that
the old program may run on it:

1. the database carries no migration that the copy from before the upgrade did
   not (so none the old program does not know); and
2. there is a there-and-back proof for exactly these two programs:
   `/usr/local/lib/karb/proofs/<sha256 of old>-<sha256 of new>`, holding the
   lines `there-and-back 1`, `old <sha256>`, `new <sha256>` and one
   `unread <sentence>` for each thing the old program does not show. The check
   writes it when it passes; nothing else does.

Before either way back stops anything, the old program is asked to read the
site's config (`status`, run as the site's user). A line it does not know, such
as `currency`, `dashboard_languages`, `[stripe]` or `[ifthenpay]` for v0.18.35,
is named and nothing changes. `restore` needs no such check: it never changes
the program.

**Where the proof comes from.** `scripts/there-and-back` writes it beside the
new program, as `<program>.proof-<sha256 of the old one>`, when every pack
passed. The release carries that file beside the program, and `provision`,
`upgrade` and `deploy` install it where `rollback` looks. Nobody types one.
`karb-host-ops install-new-sites` does not carry it yet.

Otherwise it changes nothing and says whether the site is running, why, how to
get the proof, and last the way over the backup and since when it loses what
was entered. `--with-backup` is the way over the
pre-upgrade backup: it first says the time of that backup and how many
bookings, orders, enquiries, pages and posts are newer. `deploy`, which goes
back by itself when its smoke test fails, takes it without a proof only when
nothing was written since the backup: every row of every table is compared, by
a digest per table. Sign-ins, visit counts, the migration list, the backup's
own mark and the running program's bookkeeping (`heartbeat`, `job_state`,
`subscription_bookmark`) may differ. Otherwise it suspends the site, names the
tables and a person decides. An upgrade whose migration changes stored rows or
adds a column therefore waits for a person. `upgrade` does the
same when the new program does not become ready.

### Restore

```sh
sudo karb-ctl restore <site> /var/lib/private/karb-backups/<site>/karb-<time>.db
```

It takes a safety backup of the current database, stops the site, moves the
live database aside as `karb.db.before-<time>`, with its `-wal` and `-shm` as
`karb.db.before-<time>-wal` and `-shm` so that it opens as it lies (never
deleted), puts the backup's copy in, owned by the site's user, starts the site
and waits for `/readyz`. When `karb-<time>.files.tar` is beside the file, the
current `storage/`, `engine/`, `themes/` and `apps/` are moved aside the same
way and the archive's are put in their place; without it the command says the
files were not restored and leaves them.

Before anything is touched the chosen set is checked: the database copy is read
in full (SQLite's integrity check, through `python3`), the archive must be
listable to its end, and both must match `karb-<time>.sha256`, written beside
them at backup time. A set that fails is refused and the site is left as it is.
A set made before checksums were written is checked for database integrity and
a complete archive. `karb-ctl status` shows, for each site, the date from which
every set has its checksums (`CHECKED SINCE`, `none yet` until the first one;
`checked_since` in `--json`). If the integrity check itself cannot run,
`restore` stops; `--damaged` then restores without it.

Writing the checksums reads the files archive once more: about one second per
GiB of files, which `karb upgrade` spends with the site stopped.

If moving the files or the database into place fails half way, the command
leaves the site stopped, says which of the two was replaced, and prints the
`karb-ctl restore` command to run once the cause is fixed.

If the current database is unreadable the safety backup cannot be taken and
the command stops. `karb-ctl restore <site> <file> --damaged` sets the
damaged files aside and restores without it.

Then check: `sudo karb-ctl exec <site> -- audit verify --config
/etc/karb/<site>.toml` prints `ok`, the site and the dashboard load. The
steps after a restore (passwords, erasures, waiting messages) and the drill
are in `docs/runbooks/restore-proof.md`.

## Carrying a site to another machine

On the machine that has the site, then on an empty one, from a checkout:

```sh
karb-carry pack <site> site.tar --recipient operator.pub.asc   # writes site.tar.gpg
karb-carry unpack site.tar --program ./karb                    # after decrypting where the private key is
```

The bundle holds the order, the home, a fresh backup (database and files) and the host's settings
for new sites; no private key, no provider key. It holds personal data (accounts, phone numbers,
visitors' names and bookings, pictures), so it is encrypted before it leaves. Where it goes is not
decided. `unpack` takes the same program version that made the backup, installs the host, builds
from the home, restores the backup and checks the pages. It sends no setup link.

**Stored files stay with the backup, not the home:** the home names the pictures and the backup
carries them. A rebuild from a home alone prints `to enter:` lines (owner account, working hours,
missing pictures and so on); `karb-order --home` shows them.

`deploy/rehearsal OLD NEW` runs one invented business through this on fresh containers: built,
used, updated, one step back, carried to an empty machine.
One step back (`karb-ctl rollback`) puts the database of before the update in place: the page
change and the booking the rehearsal made after the update are both gone.

`karb-provision` (a site for a country other than Iran) is not folded into the job runner: it takes a
customer's own host name, brand folder and pack folder, and the runner's order format carries none
of these. So there are two ways to build a site.

## Host agent (#191)

`karb-agent` is a small signed-request API on a host, for the control room.
Version 1 answers `ping`, `status` and `capabilities`; the only thing it does
as root is `karb-agent-ops status` (read-only), through one sudo rule. It
listens on the tunnel address only and trusts only the control room's public
keys.

Install (as root; the binary comes from the release image, `/karb-agent`):

```sh
install -o root -g root -m 0755 karb-agent /usr/local/bin/karb-agent
install -m 0755 -o root -g root deploy/karb-agent-ops /usr/local/sbin/karb-agent-ops
install -m 0644 deploy/karb-agent.service /etc/systemd/system/
useradd --system --no-create-home --shell /usr/sbin/nologin karb-agent
install -d -m 0750 -o root -g karb-agent /etc/karb-agent
install -m 0640 -o root -g karb-agent deploy/agent.toml.example /etc/karb-agent/agent.toml
$EDITOR /etc/karb-agent/agent.toml   # host_id, listen, trusted_keys
```

The sudo rule. The target file name must contain **no dot**: sudo's
`#includedir` skips names with a `.` (or ending in `~`), so
`karb-agent.sudoers` would be silently ignored.

```sh
install -m 0440 deploy/karb-agent.sudoers /etc/sudoers.d/92-karb-agent \
  && visudo -cf /etc/sudoers.d/92-karb-agent
```

A host may run sudo-rs instead of classic sudo (`sudo --version` says which).
The rule has no `Defaults` lines, so it reads the same under both.

Keys. The control room signs with an Ed25519 key; each host trusts the public
half. On the control room's machine:

```sh
# the private key, PKCS#8 DER (keep it secret; this is the signing key)
openssl genpkey -algorithm ed25519 -outform DER -out control.key
# the public key as base64 of the raw 32 bytes: the last 32 bytes of the
# SPKI DER; paste this into trusted_keys on every host
openssl pkey -inform DER -in control.key -pubout -outform DER | tail -c 32 | base64
```

`crates/fleet-proto/tests/openssl_keys.rs` runs these exact commands and
checks the result against `SigningKey::from_pkcs8` and
`PublicKey::from_base64` (it skips if `openssl` is missing). To rotate, list
the old and new public keys together, switch the control room, then drop the
old one.

Check the setup before starting (the unit also runs it before every start):

```sh
sudo -u karb-agent /usr/local/bin/karb-agent --config /etc/karb-agent/agent.toml self-test
```

`self-test` checks the config, decodes the keys, refuses a wildcard `listen`,
and runs `ops_command status` once (read-only, 20 s timeout), requiring the
karb-ctl JSON array; a failure prints one line and exits non-zero. Because the
unit runs it as `ExecStartPre` inside its own sandbox, a broken sudo path
stops the unit from starting. Then `systemctl enable --now karb-agent`.

Firewall. Bind the tunnel address only (for example `listen =
"10.77.0.2:7700"`, never `0.0.0.0`), and let only the control room in:

```sh
ufw allow in on <tunnel-iface> from <control-room-tunnel-ip> to any port 7700 proto tcp
```

ufw must be active with default deny for incoming traffic (check with
`ufw status verbose`: `Default: deny (incoming)`).

Then, from a third machine (not the control room, not the host), check that
the port is closed on the public address: `nc -vz -w3 <public-ip> 7700` must
time out or be refused.

Offsite. `status` reads `/var/lib/karb-offsite/offsite-status.json` (the last
good `karb-offsite` run), so that file must be readable by the `karb-agent`
user: `karb-offsite` writes it `0644` in a `0755` directory
(`StateDirectoryMode=0755`); it holds only site names, backup file names and
hashes. A missing file is reported as no offsite; an unreadable or malformed
one is logged by kind and also reported as no offsite.

### What each site uses (metering)

`karb-ctl status --json` adds a `usage` object to each site; the agent carries it
in the signed status, and the control room keeps one line per site per day
(Tehran days) for 400 days. An older host or agent sends none and the panel says
"not reported". A number that cannot be read is left out, never shown as 0.

| Shown | Comes from | Does not count |
|---|---|---|
| memory now, most since the last start | `MemoryCurrent`, `MemoryPeak` of `karb@<site>`: the cgroup, file cache included, not RSS | the backup unit, the proxy, the hub |
| limit, and "slowed" | `MemoryHigh`; `high` in the cgroup's `memory.events` | |
| processor today | what `CPUUsageNSec` grew by between reports, against `CPUQuota` | what a run used after its last report before a restart |
| automatic restarts today | what `NRestarts` grew by | restarts by hand, upgrades |
| disk, database, files | `du` of the site's data directory; `karb.db` and its WAL; `storage`, `engine`, `themes`, `apps` | backup copies, files on S3 |

Traffic, SMS, AI and wallet use are not in it. All the `du` calls of one status
share 8 seconds (3 each at most); past that the disk numbers are left out. A host
whose check-in would pass 64 KiB sends it without `usage`.

### Outbound mode: the host calls the control room

For a host where a tunnel from the control room does not fit (a host abroad), the
same binary can check in instead of being polled. Design:
`docs/superpowers/specs/2026-12-22-host-agent-outbound-mode.md`.

- **No listening socket.** Config: `trusted_keys` (the control room's keys, used to
  verify commands), an `[outbound]` section (see `deploy/agent.toml.example`), and no
  `listen`. Unit: `deploy/karb-agent-outbound.service` instead of `karb-agent.service`.
- **The host's own key.** Run once as the agent's user:
  `karb-agent --config /etc/karb-agent/agent.toml outbound-keygen`. It writes a
  private key (mode 0600, never overwritten) and prints the public key once. The
  founder registers that public key for this host in the control room.
- **What it does.** Every `interval_secs` it POSTs a signed check-in (status, results of
  earlier commands) and reads the reply. A command runs only when it is signed by a
  trusted control-room key, addressed to this host, unexpired and not seen before (the
  id is written to `seen_ids_path` first). It runs through the same verb handlers and
  the same `allowed_verbs` list as a served request: no new verb, no new privilege.
- **Failure.** Backoff up to five minutes. The host keeps serving its sites whatever
  the control room does.
- `karb-agent --config ... self-test` also checks the host key is readable and private.

### Job runner: provision, suspend, resume (#191)

The agent gains **no sudo right** for writes (`karb-agent.sudoers` is
unchanged). It writes a job file `<id>.job` (and, for `provision`, a vars
file `<id>.vars` with the business name and city, then any of the
client's other details the request gave: `phone`, `mobile`, `address`,
`map_link`, `instagram`, `hours`, `tagline`, RFC §10.9) into
`/var/lib/karb-agent/jobs`; `karb-job-runner.path` starts the root
`karb-job-runner`, which treats every file there as hostile (RFC
`2026-12-11-host-agent-wireguard-rfc.md` §10, FD-48):

- a job is taken by a hard link into its root-only work directory
  (`/var/lib/karb-agent/runner`), never by opening the spool name: a
  symlink, fifo, directory, second hard link, other owner or file over
  1024 bytes (vars: 2048) is refused unopened. Only a byte-capped copy is
  parsed, lines in fixed order, one pattern per key; an unknown or
  repeated key refuses the whole job;
- the vars file is never parsed by root: its bytes are copied, the copy
  (root, 0600) is handed to `karb-ctl pack-apply` and so to `karb pack
  apply --vars` as a systemd credential of the site's own process, and is
  deleted once the pack step ends, whatever the outcome;
- preflight before any change: name free (inventory, `provisioned`, config,
  data and route), not reserved (built-in list plus
  `/etc/karb/reserved-sites`, one name per line), pack directory with a
  `pack.json`, the release binary (root's, not writable by others), site
  count, free disk, jobs per hour and per day, spool size; and when the
  job names a look (a line `look=<id>` after the pack and the release),
  that the pack offers it (`karb-ctl pack-looks`, which asks the pack with
  the release that will apply it);
- then, one job at a time under `runner.lock`, oldest first, until the
  spool holds no job: inventory line `site site.<zone> port` (lowest free
  port) → `karb-ctl provision` → `karb-ctl pack-apply` (with the look,
  when there is one) → `karb user
  create-owner --config /etc/karb/<site>.toml owner --setup-link` as the
  site's user → `karb-ctl smoke` and `karb-ctl pages` → the site is added to
  `/var/lib/karb-agent/provisioned` → only then the token goes to
  `/var/lib/karb-agent/results/<id>.token` (the agent's, 0600, by rename), so
  the owner gets no link to a site that did not pass its check;
- the state file `/var/lib/karb-agent/state/<id>` (root, 0644) says
  `verb=`, `steps=queued,allocated,provisioned,pack_applied,owner_created,ready`
  (`queued,suspended` / `queued,resumed` for the other verbs) and, on
  failure, `failed=<step>`; a refusal before any change is
  `steps=queued` and `failed=preflight`. A failed job also has `reason=`:
  the last error lines of `karb-ctl` or `karb`, or the runner's own words,
  in plain ASCII, with no line that holds a value of the details file.
  No token and no personal data are ever in it;
- a job that was begun and not finished (a kill, a power cut) leaves
  `/var/lib/karb-agent/running`; `karb-job-runner.path` starts the runner for
  it, which marks the job failed at the step it was in and pauses the
  half-built site. **A host that already runs the job runner needs the new
  `karb-job-runner.path` file** (copy it, `systemctl daemon-reload`,
  `systemctl restart karb-job-runner.path`); `karb-host-renew` does not copy
  unit files;
- a new job for the same name clears a half-built site first: only one the
  runner made, that never reached `ready` and whose config is as that job left
  it. Config, keys, data and backups move to `runner/<old id>/cleared/`.
  Anything else under the name is left alone (`failed=name_taken`). **What
  was set aside holds the site's database and keys and is removed 30 days
  later** (`cleared/keep-until`, by the first job run after that time): copy
  out before then anything you want to keep;
- a `ctl.env` or inventory the runner refuses is told to the oldest waiting
  job (`failed=host_config`), which is taken off the spool; the others wait
  and run once the file is put right and the path unit is started again
  (`systemctl reset-failed karb-job-runner.path karb-job-runner.service`,
  then `systemctl start karb-job-runner.path`);
- a provision that fails after preflight also stops the site's daily backup
  timer (`karb-ctl backup-off`);
- a failure after preflight stops: the site is put behind its paused page
  (`karb-ctl suspend`), nothing is deleted, the job copy stays in the work
  directory, nothing is retried on its own. To clear it without building
  again, a person does, in this order:
  `karb-ctl remove <site>` first (it looks the site up in the inventory and
  refuses once the line is gone), then the site's line out of
  `/etc/karb/instances`, then out of `/var/lib/karb-agent/provisioned`; a new
  attempt is a new job id. A job id that already
  has a state file is dropped (a retry after a timeout makes one site);
- `suspend`, `resume` and `relink` act only on sites listed in `provisioned`,
  never on a site provisioned by hand;
- `relink` (#355) is for an owner whose setup link SMS never arrived: it runs
  `karb user setup-link owner` as the site's user, which replaces the unused
  link, and hands the new token to the agent as a provision does
  (`steps=queued,link_issued`). When the owner has already set a password
  the site issues nothing and the state says `failed=owner_active`; any other
  failure is `failed=link_issued`. Neither stops or changes the site. A site
  gets at most `RELINK_MAX_PER_SITE_PER_DAY` links in 24 hours (the count is
  in `/var/lib/karb-agent/runner/relinks`); past that the job is refused at
  preflight. The site's binary must have the `user setup-link` command. A relink
  writes no route file, so unlike suspend and resume it is not refused when
  the route directory is out of the runner's reach.

Keys in `/etc/karb/ctl.env` (root-owned, not writable by others; the runner
parses only these, each against its own pattern, and never sources the
file; `"..."` around a value is allowed, a repeated key is an error):

| Key | Meaning |
|---|---|
| `PROVISION_ZONE` | new sites are `<site>.<zone>`, e.g. `karbaft.ir` |
| `PROVISION_PORT_MIN`, `PROVISION_PORT_MAX` | the range the lowest free port is taken from |
| `PROVISION_MAX_SITES` | inventory lines (hand-made sites included) above which a provision is refused |
| `PROVISION_MIN_FREE_MB` | free MB on `/var/lib` needed before a provision starts |
| `PROVISION_MAX_JOBS_PER_HOUR`, `PROVISION_MAX_JOBS_PER_DAY` | provisions that passed preflight in the last hour / day |
| `RELINK_MAX_PER_SITE_PER_DAY` | optional, default 3: new setup links (`relink` jobs) one site may be issued in 24 hours |
| `SPOOL_MAX_FILES` | a job is refused while the spool holds more files than this |
| `PACKS_DIR` | root-owned directory of packs; a job's `pack` is a directory name in it (`0755`, so the site's user can read it) |
| `RELEASES_DIR` | root-owned directory of release pointers: `new-sites` (the default) and any name a job may give as `release`, each a symlink to an installed binary such as `/usr/local/lib/karb/versions/karb-v0.13.0` (its `karb-` suffix becomes the label) |
| `PAUSED_URL` | as for `karb-ctl suspend`; required here because a failed job is suspended |
| `TRAEFIK_DYNAMIC` | optional, as for karb-ctl; a route file for the name refuses a provision. The runner must be able to write here from inside its own sandbox (see below) |
| `PRICES_FILE` | optional: the host's price list, root's and readable by all; set on every new site before its content, so a priced feature is off until paid for or granted |

#### Orders: the operator's way in

`karb-order ORDER.json --send PROGRAM [--home DIR] [--release NAME]` turns an
order (`order.example.json`) into a job in `/var/lib/karb-agent/orders`, a
spool only root can write, runs the runner and gives the owner's link to
PROGRAM. There is one engine: the same parser, limits, names, lock and checks.
Only an order may carry `features=` (which of the pack's features) and
`home=1` (content from the site's home repository, copied beside the job);
neither can grant a paid feature. Its link is written beside the job, for
root, never to the agent's results.

A site is handed over after `karb-ctl smoke` and `karb-ctl pages` (the home
page and every page in the sitemap opens with no placeholder left). What it
was built from (program, pack version, features, price list) is recorded in
`/etc/karb/built/<site>`. A half-built site is cleared on the next try only
if nobody has an account on it or has signed in (`karb-ctl unused`).

A bad or missing key makes the runner exit 4 and leave every job queued; the
path unit's trigger limit then stops it until the operator fixes `ctl.env`
and runs `systemctl reset-failed karb-job-runner.path`.

**`TRAEFIK_DYNAMIC` under `/home`.** `karb-job-runner.service` sets
`ProtectHome=yes`, which hides all of `/home` from the runner, so a route
directory such as `/home/<user>/traefik/dynamic` does not exist for it
(`karb-ctl` run by hand is not sandboxed and still works). Either keep
`TRAEFIK_DYNAMIC` outside `/home`, or install a drop-in that exposes only
that one directory:

```sh
install -d -m 0755 /etc/systemd/system/karb-job-runner.service.d
cat >/etc/systemd/system/karb-job-runner.service.d/traefik.conf <<'EOF'
[Service]
ProtectHome=tmpfs
BindPaths=<TRAEFIK_DYNAMIC>
EOF
systemctl daemon-reload
```

The runner checks this in its preflight: a job (provision, suspend or
resume) is refused with `TRAEFIK_DYNAMIC is missing or not writable from
the runner` before anything is changed, where it used to fail in the middle
of a provision (#332).

Install (as root; a production step, only with the founder's go):

On a host that has no site yet, first lay down what `karb-ctl` and
`karb-host-ops` expect to find (the unit is `karb.service`, installed under its
template name):

```sh
install -d -m 0755 -o root -g root /etc/karb /usr/local/lib/karb /usr/local/lib/karb/units /usr/local/lib/karb/versions
for d in /etc/systemd/system /usr/local/lib/karb/units; do
  install -m 0644 deploy/karb.service "$d/karb@.service"
  install -m 0644 deploy/karb-backup@.service deploy/karb-backup@.timer deploy/karb-backup-alert@.service "$d/"
done
install -m 0644 -o root -g root /dev/null /etc/karb/instances   # empty; only on a new host
```

`ctl.env` and `instances` must not be writable by group or others.

```sh
install -m 0755 -o root -g root deploy/karb-job-runner /usr/local/sbin/karb-job-runner
install -m 0755 -o root -g root deploy/karb-ctl /usr/local/sbin/karb-ctl
install -d -m 0755 -o root -g root /var/lib/karb-agent
install -d -m 0770 -o root -g karb-agent /var/lib/karb-agent/jobs /var/lib/karb-agent/results
install -m 0644 deploy/karb-job-runner.path deploy/karb-job-runner.service /etc/systemd/system/
install -d -m 0755 -o root -g root /usr/local/share/karb/paused
install -m 0644 -o root -g root deploy/traefik/paused.html /usr/local/share/karb/paused/
install -m 0644 deploy/karb-paused.service /etc/systemd/system/
$EDITOR /etc/karb/ctl.env          # the keys above; PAUSED_URL=http://127.0.0.1:18999
systemctl daemon-reload && systemctl enable --now karb-paused.service
curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:18999/paused.html   # 200
systemctl restart karb-agent       # picks up the shipped unit's ReadWritePaths=
systemctl enable --now karb-job-runner.path
```

The spool and results directories must be on the same filesystem as
`/var/lib/karb-agent/runner` (all under `/var/lib/karb-agent`). The agent's
unit (`deploy/karb-agent.service`) gives the agent write access to `jobs`
and `results` only (`ReadWritePaths=`, each with a leading `-` so a
status-only host without them still starts); `state` stays read-only to it.
If `spool_dir` or `result_dir` in `agent.toml` are moved, change those lines
with a drop-in to match.

The paused page. `deploy/karb-paused.service` serves
`/usr/local/share/karb/paused` with `python3 -I -m http.server` bound to
`127.0.0.1:18999`, as a `DynamicUser` with `ProtectSystem=strict`, the
directory read-only, no capabilities, and `IPAddressAllow=localhost` /
`IPAddressDeny=any`. It uses python3 because `karb` cannot serve a plain
directory and python3 is already on the host: nothing new is installed and
nothing is fetched. Check `python3 --version` on the host first. To use
another port, add a drop-in with `Environment=PAUSED_PORT=<port>` and set the
same port in `PAUSED_URL`. Traefik reaches it on `127.0.0.1`, as it reaches
the sites themselves.

`deploy/test-job-runner.sh` (run in CI; the behaviour part needs Linux)
builds a copy of the runner with only the root prefix and uid changed, and
covers every refusal above, the vars hand-over, the token, the same id twice,
two queued jobs, a runner waiting on the lock, and a failure at each step.

### Renewing a host's programs

A release that changes the agent, the job runner or `karb-ctl` renews all
three together, on the host first and the control room after it. Put the
release's `karb-agent` binary, `deploy/karb-job-runner`, `deploy/karb-ctl`
and `deploy/karb-host-renew` in one directory on the host, then (a production
step, only with the founder's go). Where the installed backup unit calls
`karb-ctl backup-files`, a `karb-ctl` without that command is refused, both
when renewing and when going back:

```sh
sudo bash karb-host-renew --check .   # which unit runs, what would change
sudo bash karb-host-renew .           # renew; prints the way back
sudo bash karb-host-renew --back <stamp>
```

Before anything is replaced, the files are checked (a `SHA256SUMS` beside them,
the agent's machine type, that the scripts are whole) and the new agent runs its
own self-test. It refuses while `karb-ctl` or a job is running.

The old files stay beside the new ones as `<name>.before-<stamp>` (hard links:
going back needs no free space; do not overwrite an installed program in place).
If a copy fails, the run is interrupted, or the new agent fails its self-test or
does not stay running, they are put back at once. A kill that cannot be caught
(`kill -9`, power loss) leaves each file whole but may leave some old and some
new: run the renewal again, or `--back` with the stamp it printed first. It
renews no unit file, and it renews only: a host with no agent needs "Host agent"
above first. The release for new sites and the packs are renewed apart
(`karb-host-ops`).

### Control room

The control room is the one karb site with a `[control_room]` section in its
config (`/etc/karb/<site>.toml`). It polls every listed host agent with
signed `GET /v1/status` requests and shows the results on the «سایت‌های
مشتری» dashboard page; on every other site that page and
`/v1/fleet/status` do not exist.

- `signing_key_file`: the control room's private key, PKCS#8 DER (the
  `openssl genpkey` command above). Keep it root-only in the site's key
  directory `/etc/karb/<site>.d/` and name it by its bare file name: it
  resolves through the systemd credential directory like any provider key
  (see "Provider keys"). It is read once at start; a missing or bad key
  stops the site from starting.
- `poll_secs`: seconds between polls; default 300, at least 30.
- `stale_after_secs`: a host with no good report for this long is shown as
  «بی‌خبر»; default 900, and it must be at least `poll_secs`.
- `[[control_room.hosts]]`, one per host:
  - `id`: must equal that agent's `host_id`. Requests are signed for this id
    and the agent verifies them with its own `host_id`, so a wrong id is
    refused (`auth`); a report naming another host is stored as `mismatch`.
  - `base_url`: `http://<tunnel ip>:<port>/`, path `/` only, no user or
    password (the agent's routes are signed as `/v1/...`).
  - `transport = "http"` (the default and the only one; WireGuard is the
    tunnel underneath, outside the agent).

```toml
[control_room]
signing_key_file = "fleet.key"   # /etc/karb/<site>.d/fleet.key
poll_secs = 300
stale_after_secs = 900

[[control_room.hosts]]
id = "arvan-box"                 # = host_id in that host's agent.toml
base_url = "http://10.77.0.2:7700/"
transport = "http"
```

Register a host:

1. Make the control room's key once (see "Keys" above): install the private
   key with `sudo install -m 600 /dev/stdin /etc/karb/<site>.d/fleet.key`
   (from the DER file: `sudo install -m 600 control.key
   /etc/karb/<site>.d/fleet.key`), and derive its public key.
2. On the host, put that public key in `trusted_keys` in
   `/etc/karb-agent/agent.toml`, set `host_id`, and restart `karb-agent`.
3. In the control room's config add a `[[control_room.hosts]]` entry whose
   `id` is the agent's `host_id` and whose `base_url` is its tunnel address.
4. `sudo systemctl restart karb@<site>` for the control room.
5. Open the «سایت‌های مشتری» page: the host appears at once as «بی‌خبر»
   («هنوز گزارشی نرسیده است.») and shows its sites after the first poll. An
   `auth` badge means a key or `id` mismatch or a skewed clock.

## Health, readiness and status (H0-12, #58)

- `GET /healthz` is public and cheap: `ok` when the process answers and the
  database reads (`maintenance`, still 200, in maintenance mode), 503
  otherwise. It writes nothing and returns no details.
  Use it for the proxy's or Traefik's health check.
- `GET /readyz` answers on loopback only. A request carrying
  `X-Forwarded-For`, `Forwarded` or `X-Real-IP` (anything through the
  proxy), or from another host, gets 404. Deploys and upgrades check it with
  `karb health --config <file> --ready` on the host (exit 1 if not ready).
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
- `karb status --config <file> [--backup-dir <dir>]` reads the site's
  database read-only and prints the full picture: migrations, heartbeat
  age, audit chain, outbox (pending, oldest due, failed in 24 h), configured
  providers and, with `--backup-dir`, the newest backup's age. It ends with
  an overall level and exits 0 `healthy`, 1 `degraded` or 2 `critical`. An
  outbox, provider or backup problem is `degraded`; a stale heartbeat, a
  missing migration or a broken audit chain is `critical`. Task restarts
  live in the running process; read them in the service log.

## Bale hub

`karb-hub` is one small process that long-polls the shared Bale bot and
routes each private text message to the site the user linked. It holds the
bot token and per-link site tokens; it never sees a password, a dashboard
session or an AI key. Files: `karb-hub.service`, `hub.toml.example`.

Install (as root):

1. Install `karb-ctl` (see onprem) and put the binary in place:
   `install -d -m 755 /usr/local/lib/karb/hub/versions`, copy the binary to
   `/usr/local/lib/karb/hub/versions/karb-hub-<version>` (mode 0755) and
   `ln -sfn versions/karb-hub-<version> /usr/local/lib/karb/hub/current`.
   The unit runs that symlink; later releases move it with
   `karb-ctl hub-upgrade`.
2. `install -d -m 700 /etc/bale-hub`, then `install -m 600` the config
   (from `hub.toml.example`) as `/etc/bale-hub/hub.toml` and a file holding
   only the bot token as `/etc/bale-hub/bale.token` (both `root:root`). These
   are the default paths; the unit's `LoadCredential=` lines name them. Never
   commit either.
3. Copy `karb-hub.service` to `/etc/systemd/system/`, run
   `systemd-analyze verify` on it, then `systemctl daemon-reload` and
   `systemctl enable --now karb-hub`.
4. Before every start the unit runs `karb-hub check` on the credential
   copies: it validates the files offline (modes, placeholder token, database
   directory) and refuses to start on a problem; `systemctl status karb-hub`
   and `journalctl -u karb-hub` show why. Run by hand against
   `/etc/bale-hub/hub.toml` it reports the token file missing, because
   `bale_token_file` names the path inside the unit's credentials directory.

### Bale hub: upgrades

`sudo karb-ctl hub-upgrade <binary> <version>` (#137), after the sites in
a release:

1. Installs the binary as `/usr/local/lib/karb/hub/versions/karb-hub-<version>`
   (immutable, like the sites' versions) and checks that it reports
   `karb-hub <version>` (run once with `DynamicUser=yes`, no privileges).
2. A unit from before this command runs `/usr/local/bin/karb-hub`: the
   binary there is adopted once as `karb-hub-adopted-<sha256 prefix>` (the
   file itself is left in place), the unit is rewritten to run
   `/usr/local/lib/karb/hub/current` and `systemctl daemon-reload` runs.
   Nothing else in the unit changes.
3. Moves `current` to the new version and restarts the hub (the unit's
   `ExecStartPre` runs `karb-hub check`). The hub must then be `active`
   after `HUB_SETTLE` seconds (default 8, longer than `RestartSec=5`) with
   no automatic restart in between (`NRestarts` unchanged).
4. If it is not, `current` goes back to the previous version, the hub is
   restarted, and the command exits non-zero saying it rolled back.

The same version twice is a no-op. A hub that was stopped is switched and
left stopped. To go back by hand, run `hub-upgrade` again with the older
binary and its version: versions are kept, so it only moves the symlink.
`sudo karb-ctl hub-status` shows the state, version and restarts.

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
     sudo sqlite3 -readonly /var/lib/karb/<site>/karb.db \
       "SELECT u.username, l.external_ref, l.created_at FROM chat_link l
        JOIN users u ON u.id = l.user_id
        WHERE l.revoked_at IS NULL AND l.external_ref LIKE 'bale:%';"
     ```
4. Put the digits (without `bale:`) in `hub.toml`:
   `allowed_users = ["<digits>"]` (keep the file `0600`), then
   `systemctl restart karb-hub` (the unit re-runs `karb-hub check`) and
   `journalctl -u karb-hub -n 20`: the start line must read
   `allowlist=true`.
5. From another Bale account, send the bot anything: it must answer only the
   fixed "private" sentence. Your own messages still reach the site.

Removing `allowed_users` (and restarting) opens the bot to everyone again.

## A site's home repository

Each site's definition can be kept in its own private git repository: what
`karb home export` writes (public pages, posts, catalogue and set-up records,
public settings, published translations, which modules are on). **This backs
up the definition, not your data.** The database, visitors and customers,
orders, the wallet, the event log, keys and stored files are never in it;
`karb-backup@` stays the backup of the data.

Nothing is installed until `home init`. `deploy.sh onprem` stages the home
units and GitHub's host keys beside the other units; on a host updated another
way, copy them once (git and ssh must be installed):

```bash
sudo install -m 0644 deploy/karb-home-* /usr/local/lib/karb/units/
```

Then, per site:

```bash
sudo karb-ctl home init <site> --remote git@github.com:<owner>/<repo>.git
sudo karb-ctl home status <site>
sudo karb-ctl home status          # one line per site on the host
sudo karb-ctl home off <site>
```

`init` prints the site's public key; add it to that one repository as a deploy
key with write access. Without `--remote` the commits stay on the host. For a
remote that is not GitHub, add its host key to
`/etc/karb/<site>.home/known_hosts`.

- `karb-home-commit@<site>` runs every five minutes, spread over the host's
  sites. It has the database and no network, and exports only when the site
  changed.
- `karb-home-push@<site>` runs as its own user (`kh-<site>`), has the network,
  and never opens the repository: the commit unit writes `main` as a bundle
  into a folder the push unit sees read only, and the push unit checks and
  sends from a bare repository of its own. It has no view of the database or
  the site's config, and it never forces a push.
- A repository is sent to only when it answers, over https and without a key,
  that it cannot be read (401 or 404). For a server that cannot be asked, make
  sure yourself that it is private and add `--unchecked` to `home init`; GitHub
  is always asked. An address has no trailing slash.
- Every commit to be sent is checked: no merge commit, only plain files in the
  export's layout, JSON apart from `README.md`, 4 MiB a file, `cell.json`
  naming this site. Nothing goes to another site's repository or over commits
  this site does not have. `home status` says why.
- If the remote cannot be reached, commits wait on the host and the push is
  tried again; the site is not affected.
- `home off <site>` stops both timers; the repository and the deploy key stay
  on the host (delete the key from the remote repository to end its access).
  `home init` again turns it on. `home init` without `--remote` turns only the
  push off and forgets the address.
- `suspend` stops the site's home timers and `resume` starts the ones `home
  init` turned on.

The repository is in `/var/lib/private/karb-home/<site>/repo`.

### Building a site again from its repository

Provision an empty site under the same name, clone the repository, then:

```bash
sudo karb-ctl home restore <site> <clone>
```

It refuses a site that has any record, setting or stored file, and a
repository whose `cell.json` names another site. `karb pack apply` writes all
of the definition or nothing. Accounts, drafts, people and business records
and stored files are not in a repository: pictures the pages name come from a
backup. `bash deploy/test-home-restore.sh` goes there and back with a built
`karb` (`KARB_BIN`) and compares the two exports.
