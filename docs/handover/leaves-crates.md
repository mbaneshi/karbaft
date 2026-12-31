# The count reads every crate that took lines

31 December: `claude/leaves-crates` `c8b7a92c1` on dev `a665a113a`. Run: boundary-check, boundary-rises, test-ci-features, fmt, clippy of karb-core.

Rows added, lines that had dropped out of the count (7,424 in all): Stays: public side 1,076; Stays: visits 3,143; Stays: notices 76; Stays: engine 1,912 (only what came from core and server); Stays: fleet net 347; Stays: providers 870 (disk, fleet_http). No line number of another row changes. Calls, not limited: Agent and brief 23 -> 27, Page builder and look 171 -> 176, Files 29 -> 39.

`every_crate_is_counted_or_named_as_outside` is red when a crate under `crates/` (modules aside) is in neither list. Today: Stays: server 9,412; Stays: kernel 26,022.
