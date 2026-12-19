# Old backend shutdown checklist (DRAFT, after webcad is live on Karbaft)

Do nothing here until the RFC is accepted and one week of use is clean. Founder runs every production step.

## Before
- [ ] Fresh encrypted export taken the same day (db + storage tar + sha256), key backed up off the Mac.
- [ ] Every one of the 12 projects opens from Karbaft; counts match (12 projects, 12 files).
- [ ] Nothing else uses Supabase: check `docker ps` dependents and proxy routes for the old backend's services; the other sites on that server do not use its auth or storage (verify, do not assume).
- [ ] The SMS bridge on that server: confirm who uses it before touching anything near SMS.
- [ ] Disk free noted (note the number before and after).

## Stop (not delete)
- [ ] `docker stop` the webcad app and the old backend's services in dependency order (database last).
- [ ] Remove their proxy routes; keep compose files and volumes in place.
- [ ] Verify the Karbaft site, every other site on that server still answers.

## Watch (30 days)
- [ ] Day 1, 7, 30 checks: Karbaft site healthy, backups running, disk free.
- [ ] Nobody asked for the old data.

## Remove (day 30+)
- [ ] Final export copy kept; then remove containers, volumes, images; reclaim disk.
- [ ] Update docs, DNS records, and the org inventory.

## Not part of this list
Retiring the old server: only after the other sites and the SMS bridge are moved or dropped.
