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

## Against the thirteen rows of "what a program declares"

The proposal is session F's hypothesis
(`docs/architecture/proposals/what-a-program-declares.md` at 7f3822ceb), not
approved. This part is **reading only**: nothing here was built or tested.

| # | Requirement | Rows that would carry it | Is "can it be data" enough, or does code stay | Smallest addition to the row |
|---|---|---|---|---|
| 1 | Stock per article and place | 2 records, 4 rules | Data for the records. Neither row names a reference or "one row per pair" | row 2: references, and fields that are unique together |
| 2 | A sale lowers stock | 3 commands (6 events cannot: a reaction is not the same transaction) | **Code stays**: row 3 allows only create, edit, delete as data | row 3: a declared effect, "creating this adds or subtracts its number on the one record of that type matching these fields, both or neither" |
| 3 | Never below zero, two at once | 2 or 4 for the floor; 3 for sale and count together | Data for the floor. **Code stays** for "no sale when refused" | the effect of row 3, refused when the target breaks its rule |
| 4 | A purchase raises stock | 3 | **Code stays** | the same effect, adding |
| 5 | Price in the site's currency | 2, 10, rule 2 | Data, if a declaration says what the list shows | row 10: which fields are columns. A currency other than rial is the site's matter, not a row |
| 6 | A return | 2 (points at its sale), 4 (the limit), 3 (goods back) | **Code stays**: the limit is a sum over other returns, and a condition without loops has no sum; the article and place come through the sale | row 4: one word, "the sum of this field over records pointing at the same one stays within its field". Row 3: the effect may match through a reference |
| 7 | Low-stock warning | 4 (quantity against the article's minimum), 8 (waits for a person) | Not enough as written: no row says that a condition puts something in front of a person. Row 7 only sends after N days | row 8: "the records of this type where this condition holds are waiting for a person" |
| 8 | Who corrects, and the trace | 5 (permission names), 4 (reason required) | Permission names: data. Granting stays outside the file, as rule 4 says. **No row carries** the old and new number, and a condition that sees only the record cannot ask for a new reason | row 2: fields whose old and new values the log keeps (never personal ones). Row 4: a condition may see the old value and what this edit sends. Outside the rows: the owner needs a way to make a storekeeper role |
| 9 | A list and a form for each | 10, 2 | Data (the empty references were the throwaway loader's fault) | row 10: columns and a filter |
| 10 | Second business, another language | 11, rule 2 | Data, if the file may carry its own texts for every language | none, if row 11 means that |

**No requirement is without a row. One part is:** the old and new number in the
log (8). Making the role that may correct (8) is rightly not the file's, but no
program row or kernel screen gives it today.

**With all thirteen rows as written, what would a person still program?** The
warehouse. Recording a sale that takes goods off the shelf or is refused
whole, a purchase that puts them on, a return that puts them back and cannot
exceed what was sold: three commands, the transaction around each, and the sum
behind the return. With them goes the screen a seller would use, since a
command that is code is not one of the generated forms. What the rows give as
data is the registers around it: articles, places, a table of counts anyone
with the permission can overwrite, and lists of sales that change nothing. The
additions above would move this into data only by putting stock movement and a
sum into the contract as two fixed words; if they are refused, the shop's core
is a program, and the next shape of it (reservations, cost price, units and
packs) is likely to ask for further words.

## The two answers

Programming starts where one record must change or be judged by another: references and "one row per pair" can stay as declared words, "a sale moves stock, or neither happens" could be one more fixed word, but "returns may not exceed what was sold less earlier returns" or "a reason only when correcting" needs expressions over other rows and over the old value, which is a programming language.
To change it safely the next person or agent needs the file refused when it says something the program will ignore, a dry run of the new file against the existing rows before it applies, the file kept and backed up with the data, and these acceptance tests run on the changed file.
