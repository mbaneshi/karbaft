# Taken: the sales numbers page, made from a document

`web/dashboard/src/routes/sales/numbers` (cell-spec, base `train/b2` d9f7a3ec9). Read-only, about 340 lines of its own drawing and styles. Same behaviour, same tests.

## What it takes (found before building)

The page works its figures out in the browser from raw records. A document takes facts only from named reads, so this needs a new read in the CRM module (no SQL), its names in three languages, and the calculation and its tests moved from `logic.ts` to Rust. Waiting for 5: is moved tests still "same tests"? Nothing is built yet.
