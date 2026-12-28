# How long a site is away at an upgrade

**One line in `karb-ctl` brings it from 9.2 s to 1.8 s in this rebuild: a `sync` before the site is stopped.** Stopped early on request, so not everything was measured (see the end). No server was touched.

The real `karb-ctl upgrade`, v0.18.51 to v0.18.52, on a disk held to 30 MB/s and 200 writes a second. systemd is a stand-in. The site is made up: database 29 MB, files 100 MB, program 101 MB. The real disk and sizes are not known here, so compare the rows, not the seconds. Three runs each, one at a time, within 0.3 s of each other.

| | Away, mean | Copying the database and files | Start |
|---|---|---|---|
| **An upgrade that has triggers to make** (v0.18.52, once per site) | | | |
| today | 14.2 s | 8.6 s | 5.6 s |
| `sync` before the stop | 7.0 s | 1.3 s | 5.6 s |
| the same, and the files copied before the stop | 6.7 s | 0.9 s | 5.7 s |
| the same, and all triggers in one write | **1.6 s** | 0.9 s | 0.6 s |
| **Every other upgrade** (no triggers to make) | | | |
| today | 9.2 s | 8.6 s | 0.6 s |
| `sync` before the stop | **1.8 s** | 1.2 s | 0.5 s |
| the same, and the files copied before the stop | 1.4 s | 0.9 s | 0.5 s |

- **Backup:** it is not taken before the stop but after it, while the site is away. It has to wait for the disk, which is still writing the copies of the new programs made just before.
- **Triggers:** each is its own write (`shape_stamp::ensure`), about 150 in a row. In one transaction they cost almost nothing. A site that made them once does not pay again; a site coming from an older version will.
- **Proxy:** measured before, `2026-12-28-restart-behind-caddy.md`: `lb_try_duration 30s` in place of `health_uri` lets visitors wait instead of seeing an error.

## The smallest change

```diff
--- a/deploy/karb-ctl
+++ b/deploy/karb-ctl
@@ cmd_upgrade
+	# The copies of the new programs reach the disk while the site still answers.
+	sync
 	"$SYSTEMCTL" stop "karb@$site.service"
```

It makes the upgrade itself about 7 s longer here, with the site up. It loses nothing: the backup is still taken after the stop. `cmd_upgrade_release` was not looked at.

## Visit counts at the stop

If "analytics flush at shutdown failed" appears, the page views counted since the last write, at most about a minute, are lost. A write once before the port closes, and a second try at the end, would keep them. This was read, not measured; no measured run lost any.

## Not done

- The slow stop of 9 s was not reproduced: in these runs a stop took 0.1 s. Stops of 2 to 9 s appeared only in a first round that ran four at once and was thrown away, so a disk busy at that moment is likely, not proved.
- One single trigger taking 6 s was not seen either; here the seconds are the sum of all.
- No clean run of: no backup at all, a pause instead of `sync`, a second disk speed.
- The triggers in one write were a trial, not a finished change.
