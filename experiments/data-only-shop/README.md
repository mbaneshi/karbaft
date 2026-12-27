# Experiment: a small shop with a warehouse, described as data (not for `dev`)

Base: `claude/data-only-app` 2e2119602 (`dev` b812767b8 plus the throwaway
loader). Invented data, throwaway sites. No kernel or server code was changed
here. Requirements and tests were committed first (30619284a, `REQUIREMENTS.md`);
they are this lane's own example, so one example, not a proof about all
applications. The shop karb already ships keeps only "in stock: yes/no"
(`crates/modules/shop/src/product.rs:77`), so no counting was borrowed from it.

## The ten answers

A requirement gets the answer of its worst clause. **No requirement passed
whole with data alone.**

| # | Requirement | Answer | What data alone did | What it did not, and where the code is |
|---|---|---|---|---|
| 1 | Stock per article and place | **Rust** | rows kept, pickers in the form | a row for a missing article or place is accepted: references are derived at `crates/core/src/entity/mod.rs:285` and checked at `:454`, and the loader sets none (`data_def.rs:67`). A second row for one pair is accepted: only a hook could refuse it (`mod.rs:88`, `:99`) |
| 2 | A sale lowers stock | **Rust** | the sale is recorded | the stock row does not move. `Entity::on_created`, `mod.rs:88` (same transaction) |
| 3 | Never below zero, two sales at once | **Rust** | the count itself is safe: `minimum: 0` plus the row version. 40 rounds of two writes from one reading gave one success each; 4 sellers retrying sold exactly 30 of 30 | the sale record and the count are two writes: the count was refused and the sale stayed. `mod.rs:88` |
| 4 | A purchase raises stock | **Rust** | the purchase is recorded | the stock row does not move. `mod.rs:88` |
| 5 | A price in the site's currency | **none** | whole numbers only, no negative, shown in the form as "قیمت (ریال)" | the generic list has no price column (`web/dashboard/src/routes/e/[type]/+page.svelte:76`). Every site is rial only for now |
| 6 | A return | **Rust** | the return is recorded | 100 returned on a sale of 2 is accepted, so is a return of no sale, stock does not move. `mod.rs:88`, `:454` |
| 7 | Low-stock warning | **Rust** | nothing | nothing is queued for anyone; the list cannot filter or order by quantity. A subscription would do it: `crates/core/src/module.rs:236` |
| 8 | Who corrects a count, and the trace | **Rust** | a seller's account is refused (403); the log has who, when, which field; its chain verifies | no old or new number (`Entity::AUDIT_VALUES`, `mod.rs:72`; loader: empty, `data_def.rs:60`). A role for a storekeeper or a seller is a list in code (`crates/server/src/colleagues.rs:18`), so the seller cannot record a sale either. A required reason is satisfied by the old one |
| 9 | A list and a form for each | **Rust** | 6 menu entries, lists and forms; a place and a stock row saved through the forms | **every reference shows in the lists as "حذف‌شده" (removed)**, because the loader registers none (`data_def.rs:67`, `mod.rs:285`). Quantity shows only because it was made the title |
| 10 | Second business, another language | **code only** (TypeScript) | the same file runs a second, separate site | an English site gets a mixed screen: words another module already had ("Products", "Name", "Price") are translated, the rest stay Persian. The dictionary is compiled in (`web/dashboard/src/lib/serverNames.ts:59`). A translated copy of the file would be two definitions to keep in step (not tried) |

The loader accepted `x-ref` and ignored it without a word. The only place that
showed it was the screen.

## Size

The definition is 1 file (`shop.json`), 39 lines, 3.4 KB: 6 record types,
19 fields. The loader under it (from the first experiment) is 124 added lines
in 4 files. The tests are `test.py` (184 lines) and `browser.cjs` (80).

## Run

Build the dashboard (`pnpm build` in `web/dashboard`), then
`cargo build -p karb-server --no-default-features --features leads`, then:

```
python3 experiments/data-only-shop/test.py <path to karb> <empty work dir>
```

Every line prints `ok` when the site still behaves as this table says.

**Not checked:** delete, a large number of rows, the assistant, backup and
export of these rows, a phone screen, two sites sharing one changed file.

## The two answers

Programming starts where one record must change or be judged by another: references and "one row per pair" can stay as declared words, "a sale moves stock, or neither happens" could be one more fixed word, but "returns may not exceed what was sold less earlier returns" or "a reason only when correcting" needs expressions over other rows and over the old value, which is a programming language.
To change it safely the next person or agent needs the file refused when it says something the program will ignore, a dry run of the new file against the existing rows before it applies, the file kept and backed up with the data, and these acceptance tests run on the changed file.
