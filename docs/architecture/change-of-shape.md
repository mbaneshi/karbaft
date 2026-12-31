# Change of shape: a design (part 10 of `KERNEL.md`)

For: F first, then the founder. A design only: no code, no migration, nothing stored changes. Read on `train/b2`
`f34ba46ea`; nothing was run.

## Page 1 · برای بنیان‌گذار

**مسئله.** گاهی باید شکلِ چیزی که ذخیره شده عوض شود. برنامه به‌روز می‌شود، ولی داده‌ی مشتری از قبل روی دیسک است. قول
ما این است: به‌روزرسانی چیزی از مشتری کم نمی‌کند، و راهِ برگشت باز می‌ماند.

**یک مثال (داده‌ی ساختگی).** فرض کنید «اطلاعیه» متنش یک تکه است و می‌خواهیم آن را بندبندی نگه داریم. (اطلاعیه امروز
record نیست؛ این فقط مثال است.)

پیش از تغییر:

```json
{ "kind": "service", "body": "فردا تعطیلیم.\n\nشنبه باز می‌کنیم." }
```

پس از تغییر:

```json
{ "kind": "service", "parts": ["فردا تعطیلیم.", "شنبه باز می‌کنیم."] }
```

**چطور بی‌خطر می‌شود.** برنامه‌نویس دو دستورِ کوچک می‌نویسد: «قدیم ← جدید» و «جدید ← قدیم». رفت‌وبرگشت باید همان
داده را بدهد. بعد تغییر در **دو نسخه** می‌آید، نه یکی:

```mermaid
flowchart RL
    A["نسخه‌ی امروز<br/>فقط شکلِ قدیم را می‌شناسد"] --> B["نسخه‌ی اول<br/>هر دو را می‌خواند<br/>قدیم می‌نویسد"]
    B --> C["نسخه‌ی دوم<br/>هر دو را می‌خواند<br/>جدید می‌نویسد"]
    C -. "راهِ برگشت" .-> B
```

هیچ ردیفی یک‌جا و دسته‌ای عوض نمی‌شود. هر ردیف وقتی ذخیره می‌شود شکلِ تازه می‌گیرد.

**شما چه چیزی از دست می‌دهید.**

| چه اتفاقی می‌افتد | چه چیزی گم می‌شود |
| --- | --- |
| به‌روزرسانی | هیچ |
| برگشت به نسخه‌ی قبل، روی همان داده | هیچ |
| برگشت با `karb-ctl rollback` | هرچه بعد از به‌روزرسانی انجام شده (رفتارِ امروز؛ ربطی به شکل ندارد) |
| برگشت به نسخه‌ای **قدیمی‌تر از نسخه‌ی اول** | ممکن است بعضی ردیف‌ها خوانده نشوند. نصب‌کننده بعضی راه‌ها را می‌بندد، نه همه را (بخشِ آخر). |
| برگرداندنِ پشتیبانِ قدیمی | هرچه بعد از آن پشتیبان انجام شده (مثلِ همیشه) |
| قطعِ برق وسطِ کار | هیچ |

**بهای این طرح.** هر تغییر دو انتشار می‌خواهد. و در نسخه‌ی اولِ طرح، فیلدهایی که جست‌وجو، یکتایی، ارجاع یا گزارش‌های
ماژول رویشان تکیه دارد **نمی‌توانند** عوض شوند.

**تصمیمی که امروز لازم نیست.** F اول این صفحه را می‌خواند.

## Page 2 · for makers

### 1. What a module writes

Two pure functions beside the record type. No database, clock, ids, settings or other records.

```rust
impl Entity for Notice {
    const CHANGES: &'static [Change] = &[Change { to: 2, writes: false, up, down }];
}

fn up(mut d: Value) -> Option<Value> {
    let body = d.as_object_mut()?.remove("body")?;
    d["parts"] = json!(body.as_str()?.split("\n\n").collect::<Vec<_>>());
    Some(d)
}

fn down(mut d: Value) -> Option<Value> {
    let parts: Vec<String> = serde_json::from_value(d.as_object_mut()?.remove("parts")?).ok()?;
    d["body"] = json!(parts.join("\n\n"));
    Some(d)
}
```

- Keys they do not name pass through untouched.
- **The kernel checks the round trip, not the maker:** `down(up(x)) == x` when an old row is converted, and
  `up(down(y)) == y` on every write of the new shape. A write that fails it is refused. In the example, a part that holds
  a blank line is refused, because it would come back as two.
- **The data alone says which shape a row is in.** The two shapes must never both accept the same object. A change of
  meaning renames the key (`amount_rial` → `amount_toman`, never the same key with a new meaning).
- **Nothing is dropped.** A change that loses information has no way back and is not a change of this kind.
- The code of a release works in one shape only, the one it writes. Conversion happens at the door where a record is
  read, before validation and before any module code sees it.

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
- When R2 ships, the oldest release a site may go back to (`STORED_SHAPES.md`, rule 2) moves to R1.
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
| Way back R2 → R1 on the same data | Nothing. |
| Way back by `karb-ctl rollback` | Everything done since the update: it restores the copy, as today. |
| Way back past R1 | Rows in shape 2 may not be read, and saving over one is not guaranteed to be refused. Which ways lead there, and what can guard them: the last section. |
| Restoring an older backup | What was done after the backup, as always. Shapes: nothing. |
| Crash in the middle | Nothing: data, stamp and event are one transaction per row. |
| Export of a site | Written in the shape this program writes, converted on the way out, with the shape number. Today `home export` reads `data` with SQL, past the door: it must be moved to it. |
| Import of a site | There is no import yet. A pack or an import file in the old shape passes `up`. |
| Two programs on one folder | R1 with R2: nothing (both read both; the row version still refuses a lost update). One older than R1: as "way back past R1". I found no lock that forbids two programs (read, not tried). |

Old copies of record data (versions of a page in `document_version`, changesets) are read back through the same door;
rule 1 tells their shape.

### 5. A row `up()` cannot read

Kept byte for byte. Named to the owner by type and id. Reading it gives an error for that row; a list leaves it out and
says how many it left out. Saving over it is refused. Export carries it as stored, marked. **Deleting and erasing it
works** and must never need the conversion. Before R2 is installed, a check should run `up` and the round trip over
every row and report, so that this is known before and not after.

### 6. Search, indexes, uniqueness, references

This is the real limit. SQL cannot be converted: modules read record fields with `json_extract` in 384 places, and the
server in 74. While two shapes exist, a query on a changed field sees only half the rows. So, **in the first version, a
change may not touch a field that** is a reference, is unique, feeds `search_key` or the title, is used by retention or
marks personal data, or is named in any SQL or `Find` condition. The start refuses the first five from the
declaration; a guard test refuses the last by name. Lifting this needs a design of its own (write both keys for a
release, or sweep all rows first).

### 7. The event log

Old entries stay as written and are never converted: the chain is hashed over them. Whoever reads old events must know
the old names.

### 8. What does not belong here

Conditions, defaults computed from anything, calculations, currency or unit conversion that rounds, looking up another
record, merging or splitting records, moving between tables, dropping information. A new optional field is not a change
of shape either: it follows `STORED_SHAPES.md` (read one release before anything writes it). The rest is a command a
person runs.

### 9. Tests that would have caught a loss

1. Round trip over every row of a fixture site, both directions.
2. R1 opens and saves a row R2 wrote; nothing in it changes (there-and-back).
3. A backup made before R1 is restored and every row reads.
4. The process is killed during a write: the row is wholly old or wholly new, stamp included.
5. An old-shape row saved through every door: command, API, pack, assistant, restore of a version.
6. An unreadable row stays byte for byte through list, save attempts and export, and can be erased.
7. A guard: no SQL names a field of an open change.

### 10. Where it lives

- The pure half, one file with no dependency on the kernel (`Change`, the chain, the round-trip check; only
  `serde_json`), so it can go under the kernel later (F, 03:08 and 03:46 UTC).
- The door (convert on read, stamp on write, refuse) in a second file beside the record store.
- A module sees one name, `Change`, and one constant, `CHANGES`.

### For F

1. Is "the data alone says the shape" right, with the stamp only counting? The other way is to trust the stamp, which an
   old program or a restored version can leave absent.
2. Lazy rewrite only, or a sweep too? Without one, both shapes live for ever.
3. Is the limit of point 6 acceptable for a first version? It rules out titles and anything a report reads.
4. Way back past R1: leave it to the written rule, or is there a mark worth its cost?

## The first real case

**`seo_site.profiles`** (the links to a business's social pages): one text, "one per line", that the program cuts into a
list every time it draws a page (`crates/modules/seo/src/lib.rs`). It is not the title, not a reference, not unique, not
used by retention, not logged by value, and no SQL or `Find` names it.

- Shape 2: `[{ "url": "…" }]`, checked link by link and edited as a list. A list of objects, because the generic form's
  list editor is made for objects (read, not tried with plain texts).
- `up` cuts at each newline and `down` joins with one: exact for every stored text, blank lines included.
- The gain is small and nobody has asked for it. It is a good first case because a mistake is seen at once and costs
  little. A packed site and `home export` carry this type, so both would be tried.

**One that looks right and is not:** `knowledge` `tags` (a text, "separate with commas"). Both `,` and `،` separate, so a
list cannot say which was typed; `down(up(x))` differs and such rows would be refused. A tidying change is not a change of
shape.

I looked at text fields that hold several things, not at every field.

## Way back past R1, and the installer

1. **A new `karb-ctl` can refuse:** it keeps one line per site, `$KARB_LIB/sites/<site>.floor`, the oldest version that
   reads the site's data; the release that first writes a new shape brings that number compiled in (made at release time
   from `shapes.txt`, which is not on the host), and `upgrade` refuses a program below it.
2. **An old `karb-ctl` sees no new number,** wherever it is kept. It is already safe on two paths: `upgrade-release`
   refuses an older version than the running one, and `rollback` puts the old database back with the old program. Open are
   `upgrade <site> <older binary>` and a start by hand.
3. **Not the config file:** an older program refuses a config key it does not know, which would stop it, but it would also
   leave a site down after a safe `rollback`, since rollback does not restore the config. (Read in the code, not run.)
