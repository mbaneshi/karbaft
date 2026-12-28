# Nine old pull requests we believe are finished

By the steward, 2026-12-28, for session 5. The founder decides on all nine at once. **Nothing was closed or commented.**

**Advice: close all nine, delete no branch.** Eight are documents and are in `dev`. The ninth, #1006, is **not** in `dev` and must not be closed as done: its status is deferred, with #972 as its home.

Checked against `dev` `67052936f` by comparing every changed file of each request with the same file in `dev`. The eight documents came in with #1446 (v0.18.41, texts). All nine branches are still on the server. None has a review or a line comment. "Not built" is from reading and searching the code; nothing was run.

| PR | What it wanted | Where it stands in `dev` | What of the request is not in `dev` | Advice |
|---|---|---|---|---|
| #829 | the design for paid features | `docs/superpowers/specs/2026-12-22-feature-gate-design.md`, 2 lines differ. The first slice is built too: `crates/core/src/entitlement.rs:613`, `:715`, `:783` | the words that the founder accepted every default on 22 December (note 1) | close, completed |
| #902 | the design for a channel hub abroad | `docs/superpowers/specs/2026-12-23-channel-hub-on-the-foreign-host.md`, 4 lines differ | the words that the founder accepted it on 23 December (note 1); two half-sentences about the host and the bot | close, completed as a document; the hub itself stays open in #803 |
| #912 | eight notes on the interface | the eight files `2026-12-22-ui-shape-drawings.md` and `2026-12-23-ui-shape-*.md` in `docs/superpowers/specs/`, whole, each with a line on what exists | nothing | close, completed as documents |
| #840 | the shapes of layout and motion | `docs/superpowers/specs/2026-12-22-ui-shape-layout-reach.md` and `-motion.md`, whole, each with a table of what exists | nothing | close, completed as documents |
| #844 | five landing sketches as data | `docs/research/2026-12-22-five-sketches-as-data.md`, whole; its five `pack.json` are identical | nothing | close, completed |
| #830 | two landing sketches as data | `docs/research/2026-12-22-two-sketches-as-data.md`, whole; its two `pack.json` are identical | nothing | close, completed |
| #1380 | the design for country profiles | `docs/superpowers/specs/2026-12-26-country-profiles-and-provisioning.md`, 1 line differs. Partly built: `countries/PT/profile.toml`, `deploy/karb-provision` | only the old sentence "Nothing here is built" | close, completed as a document |
| #1358 | facts about foreign providers | `docs/superpowers/specs/2026-12-24-foreign-adapter-facts.md`, 2 lines differ | the old status sentence, and one sentence on OpenRouter's fee | close, completed as a document |
| #1006 | an outreach message stopped on purpose is noted as "stopped", not "failed" | **not there.** `crates/modules/crm/src/outreach.rs:1162` to `:1190` counts only sent and failed. By session 13's check it can't happen today, because nothing in `dev` can stop a message; a search for `DeliveryCheck` and `enqueue_checked` finds nothing | all of it: one commit, `3da1bb7a`, four files with a test. The other four commits on the branch are #972 | close as **deferred**, home #972. Branch `claude/outreach-stopped` stays |

## Described in these documents and not built

Closing the requests doesn't make these done. Each stays written in the document in `dev`:

- **#829:** trials and bundles. The table accepts `trial` as a source, but no command creates one.
- **#840:** `fold_by`; `field` and `submit` in a form; `overlap`, `tilt` and `shape`; `sequence`, the drawn connector and `scroll: drift`; `hold`. `span` and `span_rows` are read, but nobody can write them yet (`crates/core/src/stored_shapes.rs:22`).
- **#912:** the connector (#950, open), the text fill and the swatches (#1008, open), the film as a `video` block, the opening sequence and light sweep, the one-play picture.
- **#902, #1358:** Telegram, Instagram and WhatsApp (#803, open).
- **#1380:** a second country; adapters for mail, SMS and invoicing outside Iran.

`NOW.md` names branches that build some of these; they are not in `dev`.

## Notes

1. **Two acceptances have no entry in the decisions file.** The requests quote the founder: "Accept gate defaults" (#829) and "go with your recommendation" (#902). The text in `dev` says "no entry in FOUNDER_DECISIONS.md". Closing loses nothing, because branch and request keep the words. If the founder confirms them, each deserves an entry; I didn't write one.
2. **For #1006, one line belongs in #972 when it is closed:** "When a message can be stopped, outreach must note it as stopped, not failed: commit `3da1bb7a` on `claude/outreach-stopped`." Without it #1006 has no home. It adds one name to the sdk (`STOPPED`), so `F` reads it when #972 moves.
