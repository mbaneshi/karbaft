# Lease title and demo result: fields the program writes

`claude/program-fields`, on dev `6f8cc193e` with `claude/hook-three`.

- `Entity::fill` writes what the program knows before the row is written. The
  lease's title is the first user.
- `Entity::PROGRAM_FIELDS`: the kernel's create, update and intake refuse another
  value. A demo's check result is the first user, written by `fleet.demo.record`.
- `fleet_demo_check` is still made and no longer written. After a rollback a
  demo reads as never checked until the next check.

## Measured

Release build, a 427 KB page of 384 blocks, 60 updates, median of four
alternating rounds: dev and `hook-three` cost the same, `program-fields` about
1 ms more (the clone and compare around `fill`). Left as it is: not worth
another shape of `fill`.

## For the release note of the batch

A new lease's search key is now made from its unit's label. Existing rows are
not touched.

## Next

`hook.set::<T>`, then CRM, shop last.

- F (31 December): PROGRAM_FIELDS is the floor; a module that wants it stricter keeps
  its own hold beside it (crm keeps `assess::hold` for `next_step`).
