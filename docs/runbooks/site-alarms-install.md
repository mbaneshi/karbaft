# Installing the site alarms on a host

What `karb-watch` says is in `deploy/README.md`, "Alarms". Each host that runs
sites needs these steps once. Run them as root from a checkout of the release
that holds this file. Each host is a separate decision.

Before:

1. `test -s /etc/karb/offsite.env` — the group that gets the lines
   (`BALE_BOT_TOKEN`, `BALE_CHAT_ID`; mode 0600). If it is missing, create it.
2. `command -v python3 curl flock` — all three are found.
3. `cp -a /usr/local/sbin/karb-ctl /root/karb-ctl.before-watch`
4. `cp -a /usr/local/sbin/karb-offsite /root/karb-offsite.before-watch` (skip
   if the host has none).

Install:

5. `install -m 0755 deploy/karb-offsite /usr/local/sbin/karb-offsite`
6. `install -m 0755 deploy/karb-ctl /usr/local/sbin/karb-ctl`
7. `install -m 0755 deploy/karb-watch /usr/local/sbin/karb-watch`
8. `install -m 0644 deploy/karb-watch.service deploy/karb-watch.timer /etc/systemd/system/`
9. `bash deploy/care-install` — the certificate and backup-copy checks that two
   of the lines read (skip if already installed).
10. `systemctl daemon-reload`

Check, then switch on:

11. `karb-offsite --alert "test line from the alarm install"` — this sends one
    real message to the group. It arrives, and `echo $?` prints 0.
12. `systemctl start karb-watch && karb-watch status` — `door: ok`, a time
    under `last check`, and under `on:` only things that are wrong now (each
    was also sent to the group).
13. `systemctl enable --now karb-watch.timer`

Take back:

14. `systemctl disable --now karb-watch.timer`
15. `rm /etc/systemd/system/karb-watch.{service,timer} /usr/local/sbin/karb-watch`
16. `rm -r /var/lib/private/karb-watch`
17. `install -m 0755 /root/karb-ctl.before-watch /usr/local/sbin/karb-ctl`
18. `install -m 0755 /root/karb-offsite.before-watch /usr/local/sbin/karb-offsite`
19. `systemctl daemon-reload`

A host that is switched off or cut off from the network sends nothing: noticing
that needs a watcher outside the host.
