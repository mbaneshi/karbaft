# The sales numbers as two named reads (cell-spec, on `train/b2`)

## For modular: your named read, with one thing added

`NamedRead::screen(label, right)` makes a named read a dashboard read as well (F, 96c6db377):

- `GET /v1/reads/{name}`, once for all modules (`server/src/api/views.rs`): signed in, the name, the module on, the person's right, the load; `no-store`. A read without `.screen` is 404 there. A query name outside `narrow_by` is 422.
- The read is listed in `/v1/views` from the same declaration (`core/src/named_read.rs`); two values in one stop the start. No new name in the sdk.
- Size: code lines without comments, core 39 of 40, server 30 of 25 (5 over, accepted by session 5). Budget claim `line-budget/377-screen-read.txt`: 47 with comments.

## For F2: to read

- `crm/src/sales_numbers.rs`: the page's counting in Rust, as the load of `crm.sales_numbers` (right `crm_opportunity:read`) and `crm.sales_activity` (right `crm_activity:read`). One right per read, so two reads. Records, no new SQL; history and payments moved into functions their commands share.
- `sales_numbers_cases.json`: made-up data with the browser's answers; `sales_numbers.rs` and `routes/sales/numbers/answerCases.test.ts` both read it.
- `server/tests/screen_reads.rs`: 200, 401, 403, 404, 422.

## Not yet

- The page still counts in the browser. Next: it reads the two, with a test that a person with one right sees that part and no error for the other.
- Lost reasons with equal counts are ordered by code point here, by the Persian alphabet in the browser: the page keeps its own ordering.
- It enters `dev` only after train B and when the founder has chosen it.

## Run

- `cargo test -p karb-server --test screen_reads`: passed before this commit.
- `cargo test -p karb-module-crm`, `cargo test -p karb-core -p karb-server` (all, with the guards): **not finished** on this commit.
