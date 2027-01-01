# The sales numbers as two named reads (cell-spec, on `train/b2`)

## For modular: your named read, with one thing added

`NamedRead::screen(label, right)` makes a named read a dashboard read as well (F, 96c6db377):

- `GET /v1/reads/{name}`, once for all modules (`server/src/api/views.rs`): signed in, the name, the module on, the person's right, the load; `no-store`. A read without `.screen` is 404 there. A query name outside `narrow_by` is 422.
- The read is listed in `/v1/views` from the same declaration (`core/src/named_read.rs`); two values in one stop the start. No new name in the sdk.
- F2 4f30b7553, all five: a made-up or empty right stops the start with the read's name; a second declaration with another right is refused; the address asks `state.policy.check`; the two comments. F has lifted the line limits.

## For F2: to read

- `crm/src/sales_numbers.rs`: the page's counting in Rust, as the load of `crm.sales_numbers` (right `crm_opportunity:read`) and `crm.sales_activity` (right `crm_activity:read`). One right per read, so two reads. Records, no new SQL; history and payments moved into functions their commands share.
- `sales_numbers_cases.json`: made-up data with the browser's answers; `sales_numbers.rs` and `routes/sales/numbers/answerCases.test.ts` both read it.
- `server/tests/screen_reads.rs`: 200, 401, 403, 404, 422.

## The page reads the two

`routes/sales/numbers` no longer counts in the browser. With one right it shows that part and no error.

- Same pictures: the four of the numbers page (360/1280, light/dark), old page against new, 0 differences.
- `numbers.test.ts`: the mocked server is the two reads now. One case is gone, "shows unknown, not a rate, when the history cannot be read" (history is inside the deals read and cannot fail alone); in its place: the deals read fails, an error with a retry, the activities still stand. Added: one right each.
- Changed behaviour: without the activities the daily table is not shown (before: rows of zeros) and the activity cells of the weekly table say unknown.
- `conversations` is in `crm.sales_numbers` (session 5): it counts deals that answered and names nobody; the page says unknown without the activity right, as before. `demos_presented` is in `crm.sales_activity`.

Release line: «در «آمار فروش»، کسی که حق دیدن فعالیت‌ها را ندارد دیگر جدول روزانهٔ صفر نمی‌بیند.»

## For F's list

- A read asks one right; `conversations` would have wanted two (deals and activities). One case, so no read with two rights now.
- `logic.ts` stays for the side-by-side cases; its counting can go after F2 has read.

It enters `dev` only after train B and when the founder has chosen it.

## Run

- `cargo test -p karb-server --test screen_reads`, `npx vitest run src/routes/sales` (81), `npm run check` (0 errors), `e2e/sales.spec.ts` (35, pictures not compared except the four above): passed.
- All Rust tests of core, CRM and server: **running**, not finished on this commit. All dashboard tests: **not run**.
