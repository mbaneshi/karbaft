# A module's step inside another's write

`claude/tx-run-crm`, on `claude/batch-8-w1`. `claude/tx-run` holds the kernel part
alone, on `train/settings`.

- `m.step(name, run)` opens a piece of work; a module whose `module.toml` says
  `runs = [..]` calls it with `tx.run` inside its own write: the owner's records
  and tables, one commit, the events under the caller command's name.
- The owner runs it switched off or not. `None`: the owner is not in this build.
- After a failed or dropped step nothing of the write is committed. A step runs
  no step, and asks no right of its own.
- The first steps are CRM's: `crm.message.send`, `crm.message.check`,
  `crm.contact.reach`. Appointments, channels and leads send through them.
  `crates/server/tests/runs_list.rs` lists every `runs`.

## Left

- Those three modules still link the CRM crate: their previews call
  `direct::check_sms` on a read, and channels reads the length limit. A named
  read takes that over.
- The other writes across modules that wait for this.

## The 21st way to register

`m.step`: the founder's yes, 31 December 2026, 19:40, in session 5 (as session 5
passed it on); the list is closed again at 21. F: back to 20 when the page builder
is out. It joins after batches 8 and 9.
