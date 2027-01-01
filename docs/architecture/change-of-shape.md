# Change of shape: a design (part 10 of `KERNEL.md`)

For: F first, then the founder. A design only: no code, no migration, nothing stored changes. Read on `train/b2`
`f34ba46ea`; nothing was run.

## Page 1 · برای بنیان‌گذار

**موضوع.** برنامه‌ای که دستِ مشتری است داده‌های او را نگه می‌دارد. گاهی می‌خواهیم **شکلِ** نگهداریِ یک داده را عوض
کنیم. برنامه با به‌روزرسانی عوض می‌شود، ولی داده‌ی قدیمِ مشتری سرِ جایش می‌ماند. این طرح می‌گوید چطور این کار را
بکنیم که چیزی گم نشود و اگر مشکلی پیش آمد بشود برگشت.

**مثال.** نشانیِ شبکه‌های اجتماعیِ یک کسب‌وکار امروز یک متنِ چندخطی است. می‌خواهیم یک فهرست بشود که هر خانه‌اش یک
نشانی است.

```text
امروز:   "https://example.com/a
          https://example.com/b"

بعد:     [ https://example.com/a ] [ https://example.com/b ]
```

**راهِ کار: دو به‌روزرسانی، نه یکی.**

```mermaid
flowchart RL
    A["امروز<br/>فقط شکلِ قدیم را می‌فهمد"] --> B["به‌روزرسانیِ اول<br/>هر دو را می‌فهمد<br/>هنوز قدیم می‌نویسد"]
    B --> C["به‌روزرسانیِ دوم<br/>هر دو را می‌فهمد<br/>جدید می‌نویسد"]
    C -. "برگشت" .-> B
```

- اول برنامه **یاد می‌گیرد** شکلِ تازه را بخواند، بعد شروع می‌کند به نوشتنش.
- داده یک‌جا زیر و رو نمی‌شود. هر مورد وقتی ذخیره شد شکلِ تازه می‌گیرد.
- برنامه خودش می‌سنجد که رفت و برگشت بینِ دو شکل دقیقاً همان داده را بدهد. اگر ندهد، ذخیره نمی‌کند.

**چه چیزی ممکن است از دست برود.**

| اتفاق | چه گم می‌شود |
| --- | --- |
| به‌روزرسانی | هیچ |
| برگشت به نسخه‌ی قبل روی همان داده، **برای سایتی که هر دو به‌روزرسانی را پشتِ سرِ هم گرفته** | هیچ |
| همان برگشت، برای سایتی که **به‌روزرسانیِ اول را رد کرده** و یک‌راست دوم را گرفته | نسخه‌ی قبلی‌اش مواردِ تازه‌ذخیره را نمی‌خواند |
| برگشت با برگرداندنِ نسخه‌ی پشتیبان | هرچه بعد از آن پشتیبان انجام شده (مثلِ امروز) |
| قطعِ برق وسطِ کار | هیچ |

**بهای آن.** هر تغییر دو انتشار می‌خواهد. و در این نسخه‌ی اول، چیزهایی که جست‌وجو و گزارش‌ها رویشان تکیه دارند
عوض‌شدنی نیستند.

**امروز چه می‌خواهیم.** هیچ داده‌ی مشتری عوض نمی‌شود. اگر بپسندید، اول فقط روی یک داده‌ی ساختگی در آزمون‌ها ساخته
می‌شود.

## Page 2 · for makers

### 1. What a module writes

The keys of both shapes, and two pure functions. No database, clock, ids, settings or other records.

```rust
impl Entity for Notice {
    const CHANGES: &'static [Change] =
        &[Change { to: 2, old: &["body"], new: &["parts"], writes: false, up, down }];
}

fn up(mut d: Value) -> Option<Value> {
    let body = d.as_object_mut()?.remove("body")?;
    let body = body.as_str()?;
    let parts: Vec<&str> = if body.is_empty() { vec![] } else { body.split("\n\n").collect() };
    d["parts"] = json!(parts);
    Some(d)
}

fn down(mut d: Value) -> Option<Value> {
    let parts: Vec<String> = serde_json::from_value(d.as_object_mut()?.remove("parts")?).ok()?;
    d["body"] = json!(parts.join("\n\n"));
    Some(d)
}
```

- **The kernel tells the shape from the declared keys,** not from the functions, on the record's first level only (a
  change inside a list renames the list):

  | the row holds | it is | |
  | --- | --- | --- |
  | a key of `old` | old | |
  | a key of `new` | new | |
  | both | unreadable (point 5) | |
  | neither | nothing to convert | left as it is, `up` and `down` are not called; an optional field |

  `old` and `new` share no key: a change of meaning renames (`amount_rial` → `amount_toman`).
- Keys that are in neither list pass through untouched; the kernel compares them.
- **The kernel checks the round trip:** `down(up(x)) == x` when an old row is converted, and `up(down(y)) == y` on every
  write of the new shape; a write that fails is refused. So a part that holds a blank line is refused, and so is a list
  of one empty part. Empty text and the empty list are a pair.
- **Nothing is dropped.** A change that loses information is not a change of this kind.
- The code of a release works in one shape only, the one it writes. Conversion happens at the door, before validation
  and before any module code sees the record.

### 2. Two releases

| | reads | writes | in memory |
| --- | --- | --- | --- |
| R1, `writes: false` | 1 and 2 | 1 | 1 (`down` on the way in) |
| R2, `writes: true` | 1 and 2 | 2 | 2 (`up` on the way in) |

- **How the program knows which it is:** `writes` is a constant compiled into it. There is no setting and nothing in the
  database.
- **What stops both at once:** a build test. `crates/server/tests/names_list.rs` already compares what a tree holds with
  `shapes.txt` of the release before. The list gains a line `change notice 2 reads`; `writes: true` passes only if that
  line is in the list of the **previous release**. One release cannot satisfy it alone.
- When R2 ships, the oldest release a site may go back to (`STORED_SHAPES.md`, rule 2) moves to R1. A site may still
  go from before R1 straight to R2; its previous release then cannot read what R2 saves (the founder's page says so).
- `up` stays for ever: an old backup can always be restored. `down` may go once no way back to R1 is offered.

### 3. What exists, and its use here

- `shape_stamp.rs`, `record_shape`: written after the data, in the same transaction, on every write of a changed type.
  It never decides how to read (rule 1: the data does). It counts rows still in the old shape, and a stamp that
  disagrees with the data is named. No row means unknown, as today. The triggers already drop a stale one.
- Side tables: `shape != 1` stays refused. They hold no free text and no case is known. The same two functions over a
  row would fit later.
- `scripts/there-and-back`: gains a row of a changed type, made on the new program and opened and saved on the old.

### 4. Six moments

| Moment | What the owner loses |
| --- | --- |
| Update (to R1, then to R2) | Nothing. No bulk rewrite; a row changes when it is next saved. A **waiting approval** holds a command's input: these functions do not convert it, so a command whose input changes must keep taking the old one, or that item is refused and typed again. |
| Way back R2 → R1 on the same data | Nothing, for a site that ran R1. A site that jumped to R2 has a previous release that cannot read shape 2. |
| Way back by `karb-ctl rollback` | Everything done since the update: it restores the copy, as today. |
| Way back past R1 | Rows in shape 2 may not be read, and saving over one is not guaranteed to be refused. What guards the way: the last section. |
| Restoring an older backup | What was done after the backup, as always. Shapes: nothing. |
| Crash in the middle | Nothing: data, stamp and event are one transaction per row. |
| Export of a site | Written in the shape this program writes, converted on the way out, with the shape number. Today `home export` reads past the door (point 6). |
| Import of a site | There is no import yet. A pack or an import file in the old shape passes `up`. |
| Two programs on one folder | R1 with R2: nothing (both read both; the row version still refuses a lost update). One older than R1: as "way back past R1". I found no lock that forbids two programs (read, not tried). |

**A program from before R1 that has the unknown-fields rule** (`unknown-fields.md`) keeps the new key, which it does
not know, and writes the old one only when a person gives it a value. A save that leaves the field alone loses
nothing. A save that gives it a value leaves a row that holds both shapes.

**The rule for such a row: a person settles it.** The program cannot know which value is meant, so it picks none, not
even when the two agree. Until then the row is unreadable (point 5): a list counts it and gives its id
(`unreadable_ids`), a read says which it is, and no save goes over it. The way out is `<type>.settle`, a command
every changed type has, for a person signed in, never an agent or a job: with the id it answers what each side holds (`older`, what the
program before the change wrote; `newer`, what was stored before that) and the row's version (the two values only for who may also read the type); with `keep` and that
version it stores that side as any update does. Erasing and `forget` need no settling.

Old copies of record data (versions of a page in `document_version`, changesets) are read back through the same door;
rule 1 tells their shape.

### 5. A row `up()` cannot read

Kept byte for byte. Named to the owner by type and id. Reading it gives an error for that row; a list leaves it out and
says how many it left out. Saving over it is refused. Export carries it as stored, marked. **Deleting and erasing it
works** and must never need the conversion. Before R2 is installed, a check should run `up` and the round trip over
every row and report, so that this is known before and not after.

### 6. Reading has no single door today

The store's and a module's record reads now give a row in the program's shape and then without unknown keys, and the
export of the site goes through the same step (a row it cannot read keeps the keys of both shapes). SQL in modules
still passes beside them.

About 30 places in core and server read `data` with a `SELECT`, two of them the home export (F's count, not mine). For
a type with `CHANGES`, no read may pass beside the door, and a guard holds it. They need not all move at once: only
those that can meet the changing type, before its first change.

### 7. Search, indexes, uniqueness, references

This is the real limit. SQL cannot be converted: modules read record fields with `json_extract` in 384 places, and the
server in 74. While two shapes exist, a query on a changed field sees only half the rows. So, **in the first version, a
change may not touch a field that** is a reference, is unique, feeds `search_key` or the title, is used by retention or
marks personal data, or is named in any SQL or `Find` condition. The start refuses the first five from the
declaration; a guard test refuses the last by name. Lifting this needs a design of its own (write both keys for a
release, or sweep all rows first).

### 8. The event log

Old entries stay as written and are never converted: the chain is hashed over them. Whoever reads old events must know
the old names. In a new event, `before` is what was stored, as it was; `changed` is computed from two values of the
same shape, or the first save would say a person changed what they did not.

### 9. What does not belong here

Conditions, defaults computed from anything, calculations, currency or unit conversion that rounds, looking up another
record, merging or splitting records, moving between tables, dropping information. A new optional field is not a change
of shape either: at the first level the unknown-fields rule keeps it through an older program's save. The rest is a command a
person runs.

### 10. Tests that would have caught a loss

1. Round trip over every row of a fixture site, both directions.
2. R1 opens and saves a row R2 wrote; nothing in it changes (there-and-back).
3. A backup made before R1 is restored and every row reads.
4. The process is killed during a write: the row is wholly old or wholly new, stamp included.
5. An old-shape row saved through every door: command, API, pack, assistant, restore of a version.
6. An unreadable row stays byte for byte through list, save attempts and export, and can be erased.
7. A row with neither key is untouched by both releases; empty text and the empty list go both ways.
8. Guards: no SQL names a field of an open change; no read of a changed type passes beside the door.

A key of either shape counts as known: the unknown-fields rule never takes it off a stored row, and its name cannot
be in `RETIRED`.

### 11. Where it lives

- The pure half, one file with no dependency on the kernel (`Change`, the chain, the round-trip check; only
  `serde_json`), so it can go under the kernel later. The door's file takes nothing from `entity`: only `&[Change]`
  and a `Value` (F).
- The door (convert on read, stamp on write, refuse) in a second file beside the record store.
- A module sees one name, `Change`, and one constant, `CHANGES`.

### Answered by F (31 December, 04:00 UTC)

The data says the shape and the stamp only counts. Rows change when saved; a slow sweep only if one day needed, in a
release after R2. The limit of point 7 is accepted for a first version. No mark in the database for the way back.

## The first trial, and the first real case

**The first trial is on an invented type in a test.** No customer's data is changed to try this.

**The first real one afterwards, if wanted: `seo_site.profiles`,** one text with one link per line, one row per site.
I found it in no SQL and no `Find`, and it is not the title, a reference, unique or used by retention.

- `old: &["profiles"]`, `new: &["links"]` (a new shape needs a new key), `links: [{ "url": "…" }]`: a list of objects,
  because the generic form's list editor is made for objects (read, not tried with plain texts).
- `up` cuts at each newline and `down` joins with one; empty text pairs with the empty list.
- The gain is small. A mistake is seen at once and costs little.

**One that looks right and is not:** `knowledge` `tags`. Both `,` and `،` separate, so a list cannot say which was
typed; `down(up(x))` differs.

## Way back past R1

- `upgrade-release` already refuses an older version, and `rollback` brings the old database back with the old program.
- Open is `karb-ctl upgrade` by hand, which the release note names as a way back. So **the running program says the
  oldest release one may go back to** (the one that first writes a new shape has it compiled in), and `upgrade`
  installs nothing older, except with the copy restored. A running program that says nothing: as today.
- Not covered: an older `karb-ctl`, which does not ask, and a start by hand.
