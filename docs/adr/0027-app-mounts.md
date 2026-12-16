# 0027 — A module can mount a built browser app · two-way

**Status.** Approved by the founder 2026-12-17 (design `docs/superpowers/specs/2026-12-17-webcad-in-karbaft-design.md`).

**Context.** A module may ship public pages (ADR 0026) but no script and no dashboard page. The first engineering product is a CAD editor that runs in the browser and is built on its own.

**Decision.**

1. A module declares an app mount, a first path segment, with `m.app_mount(..)`. The segment is reserved like a public page prefix and checked at boot.
2. The site config names the built app's directory: `[apps] <module id> = "<dir>"`. Without it nothing is served and nothing new is allowed.
3. The server serves the directory to signed-in end users only. The app talks to the engine through the HTTP API like any other client.
4. While an app is configured, end users may keep private files, with tighter limits than staff: small private files only, no shares, a per-member quota.

**Consequences.** The kernel grows, so the F20 budget is raised in the same change. The app is built and versioned outside this repository; a public clone still builds without it.

**Reversal.** Additive: remove the seam, the `[apps]` table and the module. Members' files stay in storage.
