# Back from v0.18.36 with the old program, run in a container (2026-12-28)

**Result: green.** `karb-ctl upgrade <site> <old program>` goes back and keeps everything written since the
upgrade. Forward again keeps it too. If the old program does not start, the site returns to the new program
with its data.

Tried: old = v0.18.35, new = train/v0.18.36 `71b8afc8f`, both release builds with the nine features
(leads, appointments, shop, licenses, journeys, redirects, seo, aliases, content). Host tools: `karb-ctl` and
the unit files of `f43a9cb84`, `karbaft-ops` of v0.18.35.

## What was done

1. v0.18.35 site (salon pack, demo data, the nine modules on), upgraded with `karbaft-ops upgrade v0.18.36`.
2. On the new program: an enquiry, a booking, an order, a page change filed and approved, a page edited, a
   setting, a file, and two ten-day-old finished messages that the new program itself then emptied of their
   recipient.
3. Back: `karb-ctl upgrade`, `karb-ctl hub-upgrade`, `karb-ctl smoke`.
4. Forward again the same way.
5. Again from 2, with an old program that does not start (a `currency` line in the config, which it refuses).

## What was found

| Step | Result |
|---|---|
| Back (3) | No table lost a row. All 52 files the same, byte for byte. The owner reads the same records and settings; all 7 pages answer and say the same words. |
| Old program after going back | Confirms the new order, edits the new pages, changes and approves the new piece, changes the setting, takes a booking, a form and an order; audit verifies. |
| Emptied messages | The old program lists the failed one (recipient shown as `…`). Retry answers 422 "text was removed", as it should: nothing is left to send. |
| Forward (4) | The same comparison, nothing lost. |
| Old program does not start (5) | `karb-ctl` exits 1 after putting the new program back with the backup it took just before. Nothing lost. **The site was down 62 s.** |

The new program refuses to write the block styles `span`, `span_rows`, `stay` (422 `style.not_yet`), so it
leaves none of them for the old program to meet.

## The way back, on the host

`karbaft-ops` refuses an older version, so this needs the password. `<F>` is the feature suffix of the running
program (`readlink /usr/local/lib/karb/sites/karbaft`). Use the old files already installed there: a rebuilt
v0.18.35 under the same name is refused.

```bash
sudo karb-ctl upgrade karbaft /usr/local/lib/karb/versions/karb-v0.18.35-<F> v0.18.35-<F>
```

```bash
sudo karb-ctl hub-upgrade /usr/local/lib/karb/hub/versions/karb-hub-v0.18.35 v0.18.35
```

```bash
sudo karb-ctl smoke karbaft v0.18.35
```

**Do not run `karb-ctl rollback` after this.** It puts back a database from before:

- after a way back that worked: it brings the new program back and drops what was done on the old one since;
- after a way back that failed (step 5): it still points at the backup from before the upgrade, and drops
  **everything** since the upgrade.

If the old program starts and answers `/readyz` but misbehaves later, nothing returns by itself; go forward
again with `karb-ctl upgrade` and the new program.

## What this does not prove

Real systemd, the real units, `karb-ctl` and `karbaft-ops` ran; no systemd call was stubbed. Different from the
host:

- Ubuntu 24.04 in a privileged container; one site, little data.
- Binaries built here and stripped, not the operator's. New reports 0.18.36 through `KARB_VERSION`.
- No outside network: SMS, Bale and payment were not reached. The hub ran against a dead address.
- No Traefik (no `ctl.env`).
- The two old messages were inserted by hand, dated ten days back.
- The host's own `/etc/karb/karbaft.toml` was not seen. A key in it that v0.18.35 does not know (`currency`,
  `dashboard_languages`, `[stripe]`, `[ifthenpay]`) makes step 3 end as step 5 did. Check it before the release.

## Run it again

Folder `RB` holds `bin/` (`karb-old`, `karb-new`, `karb-hub-old`, `karb-hub-new`), `drive/` (`drive.py` here and
`scripts/upgrade_owner.py`), `host/deploy` (`git archive f43a9cb84 deploy`), `host/ops/karbaft-ops` and
`host/packs` (both from v0.18.35). Needs Docker and the image `deploy/rehearsal` builds.

```bash
RB=$PWD/rb bash docs/operations/2026-12-28-back-with-old-program/run.sh h1
```

```bash
for p in setup upgrade work back forward; do docker exec h1 python3 /opt/drive/drive.py $p; done
```

For step 5: `setup upgrade work oldfails` on a second host.

## Later: the lock alone

`claude/release-lock` `f1a141d03` is the lock without `karb-order`, the setup link or the home piece. But it
opens only on a green rehearsal, and without `deploy/rehearsal` it stays closed: merged alone, `scripts/promote`
refuses every release. Whether the lock waits for the rehearsal is the founder's choice.
