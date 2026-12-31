# Scenarios for a comparison by use

One batch, one comparison: the same scenarios run on dev (old) and on the whole head (new), and every answer, row, event and message is compared. Made-up data only, fixed seeds, nothing leaves the machine. Kept by the steward; each area's makers add theirs.

| File | Module | Asks | State |
|---|---|---|---|
| `crm-deals.rs.txt` | crm | activities, demo links, a deal won, rows spoiled by hand | ready |
| `crm-prospects.rs.txt` | crm | filing and importing found businesses, the first message, the referral ask | ready |
| `booking.rs.txt` | appointments | book, hold as a visitor, the low-slots alert going out, the counts and names the server asks for | ready |
| crm-notices | crm | notices and reminders: who gets a message | from m2 |
| booking, the hourly pass and the reads | appointments | reminders over hours; same key, same mobile, eight at once | from m1 |
| `shop.rs.txt` | shop | orders, claims, notes, the number counter, stock, purchase requests, over-long values | ready |
| `channels.rs.txt` | channels | sending and answering by SMS and Bale, every refusal, read and unread | ready |
| content | content | the plan: `../2026-12-31-content-plan-compare/` is another form, over HTTP | to be brought here |

## How a file runs

It is a test of its module: copy it to `crates/modules/<module>/tests/by_use_tmp.rs` in BOTH checkouts, then in each:

```bash
git ls-files -z crates Cargo.lock Cargo.toml | xargs -0 touch -c
```

```bash
CARGO_TARGET_DIR=<a folder of this side alone> OUT=<absolute path>/old.txt cargo test -p karb-module-crm --locked --test by_use_tmp
```

```bash
sha256sum <the program named in the line "Running tests/by_use_tmp.rs">
```

```bash
python3 docs/operations/by-use/compare.py old.txt new.txt 9
```

`scripts/by-use` (steward worker 2) takes these steps over when it is there.

## What makes a result count

1. A target of its own for each side, and the files touched before the build. On 31 December seven comparisons were void: one shared target, or old sources with old file times, and cargo gave the same program twice.
2. Both SHA-256 on the page, and they differ.
3. One planted fault in the new side, and the comparison shows it.
4. The page says what was NOT asked, and how often the interesting cases came: a case that came 0 times was not compared.
5. A difference is named, even when it is only the words of an error.

## Rules for a new file

One line at the top: what it asks. `OUT` names the file it writes, one line for each answer, `== site N` before each site. Its clock is its own, in whole seconds (`run_at`): `compare.py` masks only times with thousandths. A command that isn't there on the old side belongs in a file of its own.
