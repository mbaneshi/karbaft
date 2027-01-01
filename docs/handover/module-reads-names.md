# A module declares its own dashboard reads: names, for F

From cell-spec, asked by 5. First user: `crm.sales_numbers`. Nothing built.

**Today.** A screen document may name only a read listed in `server/src/views.rs` (`ReadDecl`, `core/src/view.rs:119`). A new module page means a line in the server.

**Proposal: two methods on `Address`, both with defaults. No new sdk name.**

```rust
/// Non-empty: this address is a dashboard read.
fn label(&self) -> &'static str { "" }
/// The fields of its one answer a document may name; empty: taken whole.
fn fields(&self) -> &'static [&'static str] { &[] }
```

The door knows the rest: **name** `<module>.<x>` from the path `/v1/<module>/<x>`; **route** `GET <path>`; **permission** the rights in `who()`. **Shape** is `Scalar` and **filters** none: no module read needs more yet; they come with their first user.

**What stops the start:** a label on an address that is not `GET`, takes a body, is not `Who::Person`, or is not at `/v1/<its module>/<a-z0-9_>`; two reads of one name declared differently (`register_read` refuses already).

**Not at start:** a document naming an unknown read or field. Documents are dashboard files: `server/tests/screens.rs` catches both, once it also takes the modules' reads (one change to the test, once). At run time `check_view` says `bind.source`.

**Module off:** the name stays known, as the fleet reads do today; `/v1/reads` leaves it out; the address answers as every off module's does.

**Lines.** Come: about 20 in core (the trait and registering where addresses are declared), about 3 in `server/src/api/views.rs`, 6 in the module. Go from `views.rs`: **none today.** `bazdid.*`, `daftar.*`, `inbox.waiting`, `wallet.status` belong to areas of the server, not to a module. `fleet.requests` reads the general records route. Only `fleet.status` (about 16 lines) would leave, on the day its route moves from `server/src/api/fleet.rs` into the fleet module; then 3 lines come there.
