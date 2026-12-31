# The server's SQL on another owner's table

- L1 of `boundary_ratchet.rs` now counts a table of any module, and by name
  those of files, packs and the engine. The baseline lists what already stood.
- `readiness.rs` no longer reads the licences: `Readiness::only_samples` (FD-87,
  F's yes) is answered by the module. Journeys get it with the licences'
  readiness, which they already share. With one real licence it is false.
- The two reads of the leads' table wait for `m.follow_ups`.
- Still to do here: `api/fleet.rs`, by the fleet's named read.
- `SERVER_TO_MODULE_LINES` fell 60 -> 58.
