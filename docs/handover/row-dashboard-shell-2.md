# Dashboard shell, the first three moves

Branch `claude/row-shell-2` on `train/3` `517e2ecf4`, as `docs/answers.md` on `claude/f-answers` (`589e2cc7b`) asked.

- `booking_hours` is the appointments module's own owner step. The host puts it in its place and drops it on a sample site. Providers with no hours leave it open.
- The registration of the modules' dashboard reads is `core/screen_reads.rs`; `screen_reads::may_ask` is the three checks before a load. Not in `core::sdk`.
- The month's spending is `wallet::captured_since`, the newest migration `db::last_migration`.
- `server/admin.rs` and `server/api/daftar.rs` stand under "Stays: server" in `LEAVES.md`.

Old and new programs, built in two target folders with `KARB_BUILD=cmp KARB_VERSION=cmp`, gave the same bytes for `/v1/onboarding`, `/v1/overview`, `/v1/views` and `/v1/reads/{name}` over 23 sites of invented data (booking on, off, half filled, sample site). The one field set aside is a read's `since`, the time of the request. A planted change turns the comparison red.

The row's guarded numbers, `train/3` to here: lines 2,561 to 1,901, doors 62 to 59.

`api/daftar.rs` now asks the policy itself whether someone may pay, in place of a function of `api/wallet.rs`.

Left for later: the checks of `GET /v1/sources/{name}` (`items` in `api/views.rs`: the source, its module on, the filters and the limit) as one function beside `core/site/source.rs`. That folder is another session's.

`claude/row-shell-2-join` is this branch with `e9b875bdc` (the fourth piece of crm and booking on `train/3`). There booking's step asks `src/sql/readiness.rs` with a `Read`, the SQL text unchanged, and the four answers above compare the same against `train/3`.
