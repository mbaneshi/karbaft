# Can the runner hand a command a `Db` that carries the actor?

31 December 2026, code read, nothing built. For F.

1. Not as asked: a module's `Db` is built once at start and held by the command itself (`m.command_with(|db| ..)`), so `Commands::run`, which passes only `ctx` and the input, has no handle on which to set a field.
2. The two ways left are a task-local set in `Commands::run` (about 15 lines there and in `Db::read`/`write`, no call site changes, but it is not carried into a spawned task, which must then be refused) or two names on `Db`, `read_for(ctx)` and `write_for(ctx, command)`, with the plain ones refusing every `CUSTOMER` type (about 15 lines, no call site changes today because no module has such a type).
3. Either way the value has three states, not two (a person or a job: all rows; a customer: their own; nothing said: refused), since a module's daily job must still read its own customer records, and the tests are: own rows only; another's row is "not found"; a write to another's row refused; the plain handle (or a spawned task) refused; a job and a staff command unchanged.
