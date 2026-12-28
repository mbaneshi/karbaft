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

## F's points

| Point | Now |
|---|---|
| One document for all languages | done for the visits page; `operator-home` still has its `en/` copy |
| `shape`; unknown keys refused | done. A test refuses with a sentence; at run time the route draws today's page. The kernel does not check the new keys |
| Waiting and failed without `states` | done |
| `emptyWhenZero` gone | done; `states` holds only words for `nothingYet` / `nothingHere` |
| One failure, one retry for the page | the frame can (`oneFailure`); not on, so a person sees what they see today |
| `{"field": …}` for `{{item.…}}` | not built: the visits header has no such value, and checking it needs the screen's named read. Inside `root` the kernel already checks `{{item.x}}` against the read |

## Waits for the named read (job 5); no substitute built

- "Nothing yet" against "nothing here": today the route decides "empty" as before and says only "here".
- The range as the read's own input: today the route still reads it.
- `{"field": …}` checked against the read's fields.

## Kernel check at start (not built)

The kernel would read `shape`, `header` and `states` and refuse at registration. Not estimated in lines yet.

## Weight (all dashboard JS and CSS, gzip each file; the page-load measure was not run)

| Build | Bytes | Against v0.18.49 |
|---|---|---|
| v0.18.49 (d0d7891c7) | 832,370 | |
| trial, both drawings | 833,305 | +935 |
| hand-written visits page removed (throw-away, type check only) | 832,152 | **−218** |

So the hand-written page goes in the same merge that switches the new one on (FD-81).

## Proof

48 pairs, today's page against the document's: Persian, English, Portuguese; light, dark; 360, 1280; normal, waiting, failed, empty. All pixel-identical (Chromium, invented data).

## Not tried

`operator-home` and `daftar-table`. Header actions and `parent` come with the second page that needs them.
