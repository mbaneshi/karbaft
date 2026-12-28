# webcad lab site on Karbaft: founder runbook (Task 1.2)

Everything here is the founder's to run (root on the host, private ops script, DNS). None of it has been run. Lab hostname: `lab.sample-customer-41.example` (decided 2026-12-18; DNS and server steps still need the founder's own go). Placeholders: `<PORT>` a free port (`8083` in the docs; check `/etc/karb/instances` first), `<TAG>` a lab tag.

Why a separate site: the real karbaft.ir stays untouched. `upgrade` cannot add a feature, but `provision` can start a new site on a binary that already has it.

## 0. What you need in hand
| Item | Where |
|---|---|
| Binary with `cad` | Linux static build, features `leads,cad`. The build machine has no musl cross-compiler, so use your private the private ship script flow (or build where you normally build) from commit `e02d060` or later of `dev` (CI leg for `cad` is PR #455). `deploy/deploy.sh onprem <site>` builds with `cargo build --release --locked --bin karb --target x86_64-unknown-linux-musl --no-default-features --features leads,cad`; with `PRODUCTION=0` it accepts any commit (a lab). |
| Built webcad bundle | `<bundle-dir>/` on the build machine (35 files, 5.8 MB, built from NEXUS `65bf5a7`; `BUILD-INFO.txt` inside) |
| An SMS provider | Kavenegar key (`[[sms]]`), as for any site; for the lab you may use an SMS path you already have. Real SMS costs money: leave `[auth] sign_in_codes_per_day` low (for example 20) |

## 1. DNS and route (founder, Cloudflare via the `infra` tools or the dashboard)
- An A/AAAA record for `lab.sample-customer-41.example` to the host. The host's Traefik routes it once `karb-ctl provision` writes the route (it only overwrites its own generated files).

## 2. On the host
```sh
echo 'lab lab.sample-customer-41.example <PORT>' | sudo tee -a /etc/karb/instances
# stage the cad binary (from step 0) on the host first, then:
sudo karb-ctl provision lab ./karb-<TAG>-f.leads.cad <TAG>-f.leads.cad
```
`provision` writes `/etc/karb/lab.toml` once and never overwrites it.

## 3. Bundle onto the host
```sh
# from the build machine
rsync -a --delete <bundle-dir>/ <host>:/tmp/cad-bundle/
# on the host
sudo install -d -m 755 /var/lib/karb/lab/apps
sudo rsync -a --delete /tmp/cad-bundle/ /var/lib/karb/lab/apps/cad/
```
The directory must not overlap `data_dir` itself or the storage directory in the way the guide forbids; `/var/lib/karb/lab/apps/cad` sits under data_dir but is a separate subtree, as `deploy/site.toml.example` shows. If the server refuses the mount at boot, use `/srv/karb/apps/cad` instead (the guide's own example).

## 4. Config: edit `/etc/karb/lab.toml`
```toml
base_url = "https://lab.sample-customer-41.example/"
trust_proxy = true

[end_users]                      # members sign in by SMS code

[auth]
sign_in_codes_per_day = 20       # cap SMS spend on the lab

[apps]
cad = "/var/lib/karb/lab/apps/cad"

[[sms]]
provider = "kavenegar"
key_file = "kavenegar.key"       # /etc/karb/lab.d/kavenegar.key
```
Install the key without it touching history: `sudo install -m 600 /dev/stdin /etc/karb/lab.d/kavenegar.key` (paste, Enter, Ctrl-D). Then:
```sh
sudo systemctl restart karb@lab
sudo karb-ctl smoke lab
sudo karb-ctl status
```

## 5. Checks before you hand it to me (no secrets needed)
```sh
curl -sI https://lab.sample-customer-41.example/cad/        # expect 30x to /u/sign-in?next=...
curl -sI https://lab.sample-customer-41.example/cad/deep/link   # same redirect, not 404
curl -s  https://lab.sample-customer-41.example/readyz
```
If the service refuses to start, `sudo -n /usr/local/sbin/karbaft-ops logs karb 30 warning` (or `journalctl -u karb@lab`) names the mount problem.

## 6. Then I run Task 1.3 (acceptance)
When the lab is up, tell me. I drive the browser through sign-in, save, reload, open from cloud, save-as, replace, sign-out recovery, each limit once, and open a drawing exported from the old webcad. **You** type the SMS code (I never see your phone). I will also take a backup, remove a test file and restore it.

## Rollback
`sudo karb-ctl remove lab` (check `karb-ctl` help first for what it keeps), delete the DNS record, remove the `/etc/karb/instances` line. karbaft.ir is never touched.

## Status and handoff (2026-12-20)

Parked, not started. Facts that decide the order: the production build is leads-only and the `host` builds are `leads,appointments,shop`, so **neither includes the `cad` feature**; the lab needs its own build with `cad` (CI has built and tested the `cad` feature since #455, and #480 and #486 hardened the app mount and storage). Founder-only steps, in order: the DNS record for `lab.sample-customer-41.example`; a go for the server steps in section 2 and 3; the `approved` label on NEXUS #619 (SD-05c, scope-lock amendment); a backup of the age key that protects the encrypted safety export of the old backend. After the lab is up, the acceptance checklist is run in a browser, the founder types the SMS code, and the 12 exported projects are imported into the founder's member account.
