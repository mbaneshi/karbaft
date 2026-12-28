# A release built on a cloud machine: PASSED for v0.18.37 (2026-12-28)

Nothing was installed and nothing uploaded. Session 1's command, from `git archive` of 302c6c80e (tag v0.18.37).

| build | seconds | what |
|---|---|---|
| v0.18.37 (a76d408cc) | **319** | cold: base images present, no build cache |
| v0.18.36 (35747afd8) | 223 | warm, one version back |
| v0.18.37 (302c6c80e, the tag) | **99** | warm, one version on; the usual case |

Native amd64, 4 cores. On the Mac (emulated, session 1): about 8 minutes cold, 40 s to 3 min warm.

## Pass line

- **Starts, version:** `karb`, `karb-hub`, `karb-agent` say 0.18.37. `/v1/version`: `{"version":"0.18.37","build":"a76d408ccf20"}`.
- **Features:** the program lists 14 modules: site, faq, leads, crm, fleet, knowledge, appointments, shop, licenses, journeys, content, seo,
  redirects, aliases. In its strings each has its own source paths; cad has none.
- **Opens a v0.18.36 database of invented data:** made with the v0.18.36 program (packs mobile-shop and dental with `--demo`,
  812 rows in 156 tables). On a copy v0.18.37 migrates, starts, takes the login and stops with exit 0. Integrity ok, audit chain ok (286 events).
  Every table is the same afterwards except sessions (the login) and heartbeat. The front page is the same; `/blog` differs, as v0.18.37 intends.
- **Sizes:** karb 93.1 MB, karb-hub 14.1 MB, karb-agent 10.7 MB, as session 1 gave them.

sha256 of the tag's build, for session 1 to compare with the Mac's:

```text
f03052a02f6bb6d745668d228a221bb9daff7f7d5d2382996fdcd9bd66053060  karb
5d51eba1cd695ad335f29137bf1c1a2ff2bc9c0e0c4d67e5579b3448c295173d  karb-hub
8b2e96dd5fd6214fcc4ec0258b3e70b4a6460295976c818ebff8bac792f9b506  karb-agent
```

karb-hub and karb-agent came out bit for bit the same from the a76d408cc and the tag build; karb differs, it carries the commit.

## What differs from session 1's build

- This session's network refuses deb.debian.org and ziglang.org. Two steps of the Dockerfile (apt: rsync; the zig download) were left
  out and their tools put into the base image. All other lines are the same.
- **zig 0.17.0 comes from PyPI** (package `ziglang`), not from ziglang.org, so the Dockerfile's sha256 was not checked. PyPI marks
  that upload as withdrawn: "partial upload due to hitting a PyPI limit". **Do not ship from this source.** For real
  releases ziglang.org must be allowed for this environment, which is the founder's setting.
- `rsync` is a small stand-in script with the same rule (same content keeps its time). It affects only the warm time.

## What this does not show

- A migration: both versions have the same 40, so none ran.
- Opening a copy of real data, and `deploy/karb-ctl` upgrading a host.
- Whether the Mac's files have the same sha256. If they do, the zig question above is answered too.
