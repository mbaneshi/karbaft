# Installing the site alarms on a host

What `karb-watch` says is in `deploy/README.md`, "Alarms". Each host that runs
sites needs these steps once. Run them as root from a checkout of the release
that holds this file. Each host is a separate decision.

A site kept away for three checks by a manual `karb-ctl upgrade` does send a
line to the group (the time its backup runs is not counted). `karb-ctl
upgrade-release` sends none while it runs.

Before:

1. `test -s /etc/karb/offsite.env` — the group that gets the lines
   (`BALE_BOT_TOKEN`, `BALE_CHAT_ID`; mode 0600). If it is missing, create it.
2. `command -v python3 curl flock jq` — all four are found. Without `jq` no
   line is ever confirmed.
3. `ls /etc/systemd/system/karb-care-*.timer` — write down whether the host
   already has the site-care timers; the way back depends on it.
4. `cp -a /usr/local/sbin/karb-offsite /root/karb-offsite.before-watch` (skip
   if the host has none).

Install:

5. `bash deploy/care-install` — `karb-ctl`, and the certificate and backup-copy
   checks that two of the lines read. Run it also where the timers are already
   there. If it says nothing changed, stop here. `karb-ctl` is installed only
   by this step: it first checks that the host loses no verb.
6. `install -m 0755 deploy/karb-offsite /usr/local/sbin/karb-offsite`
7. `install -m 0755 deploy/karb-watch /usr/local/sbin/karb-watch`
8. `install -m 0644 deploy/karb-watch.service deploy/karb-watch.timer /etc/systemd/system/`
9. `systemctl daemon-reload`

Check, then switch on:

10. `karb-offsite --alert "test line from the alarm install"` — this sends one
    real message to the group. It arrives, and `echo $?` prints 0.
11. `systemctl start karb-watch && karb-watch status` — `door: ok`, a time
    under `last check`, and under `on:` only things that are wrong now. This
    first run sends a real line for each of them, at most ten.
12. `systemctl enable --now karb-watch.timer`

Take back:

13. `systemctl disable --now karb-watch.timer`
14. `rm /etc/systemd/system/karb-watch.{service,timer} /usr/local/sbin/karb-watch`
15. `rm -r /var/lib/private/karb-watch`
16. Only if step 3 found no timers: `bash deploy/care-install --undo` — removes
    `karb-care` and its three timers, and puts the earlier `karb-ctl` back if
    it was another one. Its numbers stay in `/var/lib/private/karb-care`.
    Where the timers were there before, leave both as they are.
17. `install -m 0755 /root/karb-offsite.before-watch /usr/local/sbin/karb-offsite`
    — where step 4 was skipped: `rm /usr/local/sbin/karb-offsite`
18. `systemctl daemon-reload`
19. `systemctl list-unit-files 'karb-watch*' 'karb-care*'; ls -d /usr/local/sbin/karb-{watch,care} /var/lib/private/karb-watch`
    — all gone: no unit files, and "No such file" three times. Where step 16
    was not run, the `karb-care` units and program are still listed.

A host that is switched off or cut off from the network sends nothing: noticing
that needs a watcher outside the host.
