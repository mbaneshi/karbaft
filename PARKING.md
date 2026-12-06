# Parking lot

New ideas land here the moment they appear: recorded, not built. Something moves out of this file only when it becomes the current rung of the build ladder (see [`VISION.md`](VISION.md)).

| Date | Idea | Why it's interesting |
|---|---|---|
| 2026-12-06 | WASM plugin runtime (e.g. extism) | Plugins in any language, installed at runtime. Compile-time crate plugins cover our needs until a third party wants to write one. |
| 2026-12-06 | Kanidm as identity provider (OIDC/SSO) | Adopt when the first adopted tool needs single sign-on. |
| 2026-12-06 | Move the owner's own sites (project site, dideeno and the rest) onto `ground`: cost inventory, MDX/Directus importers, redirects (the old M6) | Revisit after wave 1. Their infra cost is cut by server migration outside ground ([ADR 0018](docs/adr/0018-own-infra-cost.md)); moving them later is dogfooding, not a cost lever. |
| 2026-12-06 | Sign or HMAC the event-log head with a key held outside the DB | Closes the full-rewrite and tail-truncation gap in ADR 0005; until then operators anchor the head printed by `ground audit verify`. |
