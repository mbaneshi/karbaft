# The screen document's new form (shape 1): where the trial stands

For the three pages; tried on the visits page only, behind the screen switch, which is off. Nothing is fixed: nothing stores such a document.

## The visits page's one document, for every language (shortened)

```json
{ "shape": 1, "screen": "bazdid-overview", "arguments": {"range": {…}},
  "header": { "title": "text:title", "description": "text:description" },
  "states": { "nothingHere": { "emptyTitle": "text:emptyTitle", "emptyText": "text:emptyWhy" } },
  "root": { … "label": "text:visitorsTitle", "value": "{{item.visitors}}" … } }
```

`text:…` is a key of the module's own words. `en/` and `pt/` copies of this document are gone.

## The form's rules (F's answer on shape 1)

- A visible value is `text:key` or one whole `{{item.x}}`; gluing and raw text are refused (a test reads the files as written). `{"field": …}` is withdrawn.
- Every text key exists in every language, or the tests are red.
- `{{item.x}}` in a header needs a declared main read. None is declared, so the table page has **no header in its document for now**.
- Text with a number in it: shape 2, when needed.
- A refused document with no hand-written page: the content is replaced by "made with a newer version" and one reload button; after one try, "could not be shown" with the screen's name. Built (`ScreenRefused`), used by the operator home. The Portuguese and English words are unread.

## F's points

| Point | Now |
|---|---|
| One document for all languages | done: no document exists twice (`operator-home`'s `en/` copy is gone too) |
| `shape`; unknown keys refused | done. The tests refuse with a sentence, so a wrong document does not ship; in the browser a document that does not draw says so (`ScreenRefused`). The kernel does not check the new keys |
| Waiting and failed without `states` | done |
| `emptyWhenZero` gone | done; `states` holds only words for `nothingYet` / `nothingHere` |
| One failure, one retry for the page | not built: no page uses it, so it was taken out for weight |
| `{"field": …}` for `{{item.…}}` | withdrawn (F). Inside `root` a value is one whole `{{item.x}}`; no header takes one until a main read is declared |

## Waits for the named read (job 5); no substitute built

- "Nothing yet" against "nothing here": today the route decides "empty" as before and says only "here".
- The range as the read's own input: today the route still reads it.
- `{"field": …}` checked against the read's fields.

## Kernel check at start (not built)

Estimate from reading the code, not from a trial: **60 to 90 lines in `core`** (a typed document that refuses unknown keys, `shape`, the header and states words, then `check_view` on `root`) and **15 to 25 in `server`**, which today holds no screen document at all and would have to embed them. It cannot check that a `text:` key has a word, because the words live in the dashboard.

## A limit on the form's words

Inside `root` the kernel accepts only a string for a word (`label`, `title`, …), so `{"text": "title"}` there would be refused. One form everywhere means either the marked string (`"text:title"`, today) or a kernel change to accept the structure in `root`.

## Weight (all dashboard JS and CSS, gzip each file; the page-load measure was not run)

| Build | Bytes | Against v0.18.49 |
|---|---|---|
| v0.18.49 (d0d7891c7) | 832,370 | |
| trial, both drawings | 833,305 | +935 |
| hand-written visits page removed (throw-away, type check only) | 832,152 | **−218** |

So the hand-written page goes in the same merge that switches the new one on (FD-81).

## Proof

48 pairs, today's page against the document's: Persian, English, Portuguese; light, dark; 360, 1280; normal, waiting, failed, empty. All pixel-identical (Chromium, invented data).

## The second and third page

`daftar-table`: no header until a main read is declared. No `states`: the list says its own empty.

`operator-home` (no switch, live): words are text keys. Nothing a person sees changes: in Portuguese these words stay English on purpose (listed in the screens test) until the texts are approved; the Portuguese is held in a stacked draft.

The switch for the visits page is one prepared commit on `claude/dashboard-bazdid-switch`: −416 bytes against v0.18.49; 81 browser tests give the same pictures before and after.

Header actions and `parent` come with the first page that needs them.
