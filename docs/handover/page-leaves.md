# `LEAVES.md`: what was never the page builder's, and the change sets

Branch `claude/page-leaves`, on `claude/karb-sheet` `31af76153` (which holds `claude/public-cut` `7250eb56f`, `dev`
`7dda0aa75` and the brand, `claude/row-brand-6` `c20956cf1`). F, `claude/f-answers`, 31 December 13:22. No code moves.

- 2,001 lines leave the row for the rows that stay: `pages_cli.rs` to the server (675), `core/document*`,
  `site/source.rs` and `site/action.rs` to the kernel (1,326). They are not counted as gone.
- The change sets (1,464) come from "Agent and brief" to "Page builder and look".
- `core/site/` is now listed file by file, since two of its files stay.

| Row | Lines | Doors |
|---|---|---|
| Page builder and look | 7,808 to 7,271 | 63 to 68 |
| Agent and brief | 5,131 to 3,667 | 72 to 46 |
| Stays, server | 9,560 to 10,235 | |
| Stays, kernel | 26,451 to 27,777 | |

F's 11,004 was on the base before the brand and the sheets left; 7,271 is today's measure.

## Added after the first handover

- `claude/karb-sheet` `13a5ddc68` is merged in: the sheet's line is out of `scripts/boundary-check` (see `karb-sheet.md`),
  so this head changes nothing under `scripts/` or `.github`.
- The versions stay in the kernel by the founder's yes, as the coordinating session passed it on. Measured on this head:
  `core/document.rs` 318, `document/commands.rs` 444, `document/sqlite.rs` 358, `site/source.rs` 187,
  `site/action.rs` 19: 1,326 lines, all in "Stays: kernel" (27,777).
