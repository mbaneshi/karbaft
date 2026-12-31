# The translator's program (`karb-translations`)

**Replaced by `claude/translator-program-2`: do not join this branch.**

The read of one record in one language left the server for a program of its own,
at the same address, `GET /v1/translations/{lang}/{type}/{id}`.

- It asks one kernel read, `kernel.translation`, which no other module may ask.
- Answers are as before, with two differences: they carry `cache-control: no-store`,
  and a language code the program does not know is refused as
  `translation.lang_off` (422, or 403 without the right), not as a plain 400.
- `translation.rs` stays in the Languages row; it goes with the page builder.

## For the one who joins

- `LINES_IN_A_CIRCLE` rises 11037 -> 11483: this is the first kernel file to name
  `translation.rs`, so it and what it uses join the circle. The other way found is
  a new kernel name, to hand a read in from outside. Not decided here.
