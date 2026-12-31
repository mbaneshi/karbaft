# Taken: the sales numbers page, made from a document

`web/dashboard/src/routes/sales/numbers` (cell-spec, base `train/b2` d9f7a3ec9). Read-only, about 340 lines of its own drawing and styles. Same behaviour, same tests.

## Stopped: one thing is missing (5's condition 1)

A dashboard document can only name a read listed in `crates/server/src/views.rs`; a module cannot declare one (`karb_core::view::register_read` is not in the sdk, `ModuleBuilder` has nothing for it). So the page cannot be a document with changes in the CRM module alone.

**Needed, one of:** a) one `ReadDecl` entry in `server/src/views.rs` (about ten lines, the list's length goes 9 to 10); b) the kernel lets a module declare its reads (F's word).

**Ready to build in the module once that is settled:** a command in a new file `crm/src/sales_numbers.rs` (deal rights to run; `ctx.actor.can("crm_activity:read")` or activity figures are unknown, as today), a GET address that runs it, records through `Records`, history and payments through their existing commands, no new SQL. One difference to decide on the way: equal lost reasons are ordered by the Persian alphabet in the browser; I would keep that ordering in the page.

Nothing is built yet.
