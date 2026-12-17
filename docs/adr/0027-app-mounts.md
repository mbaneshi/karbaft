# 0027 — A module can mount a built browser app · two-way

**Status.** Approved by the founder 2026-12-17 (design `docs/superpowers/specs/2026-12-17-webcad-in-karbaft-design.md`).

**Context.** A module may ship public pages (ADR 0026) but no script and no dashboard page. The first engineering product is a CAD editor that runs in the browser and is built on its own.

**Decision.**

1. A module declares an app mount, a first path segment, with `m.app_mount(..)`. The segment is reserved like a public page prefix and checked at boot.
2. The site config names the built app's directory: `[apps] <module id> = "<dir>"`. Without it nothing is served and nothing new is allowed.
3. The server serves the directory to signed-in end users only. The app talks to the engine through the HTTP API like any other client.
4. While an app is configured for an enabled module, end users may keep private files, with tighter limits than staff: small private files only, no shares, a per-member quota.

**Members' files, as built.**

| Limit | As built |
|---|---|
| One file | 10 MiB (`[storage] max_small_bytes`), small upload path only |
| Total per member | 100 MiB, unless a quota is set for them |
| Files kept | 1000 |
| Upload attempts | 120 per hour (in memory, per process) |
| Uploads at once | one; a second gets `429` before its body is read |
| Empty files | refused |
| Visibility | private only: no share links, no `media` kind, no multipart |

- A client sends `X-Karb-As: member` to act as the signed-in member: the dashboard session in the
  same browser is then not looked at.
- An account that has stored files is not erased automatically for inactivity.
- Erasing an account, by the member or by staff, deletes its files.
- A member's upload is charged to the operator's wallet, at the same price as staff uploads.
- There is no site-wide total: the limits are per member, and sign-up is open to any phone.
- A mount whose directory is or holds `data_dir` (the database and, by default, the stored files),
  or overlaps the local storage directory in either direction, is refused: nothing is served, member
  storage is not opened by it, and an error is logged. Checked at boot and on every request, symlinks
  followed. A directory nested inside `data_dir` (outside the storage directory) is allowed.

**Consequences.** The kernel grows, so the F20 budget is raised in the same change. The app is built and versioned outside this repository; a public clone still builds without it.

**Reversal.** Additive: remove the seam, the `[apps]` table and the module. Members' files stay in storage.
