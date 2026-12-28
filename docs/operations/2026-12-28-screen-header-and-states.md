# A screen document's `header` and `states`: a proposal and a trial

For all three pages. Nothing is fixed or switched on. Pictures: `docs/design/2026-12-28-screen-frame/`.

## The visits page, before and after (Persian file, shortened)

Before:

```json
{ "screen": "bazdid-overview", "arguments": {"range": {…}}, "root": {…} }
```

After:

```json
{ "screen": "bazdid-overview", "arguments": {"range": {…}},
  "header": { "title": "آمار بازدید",
              "description": "بازدیدکنندگان سایت، بدون کوکی و بدون ذخیرهٔ نشانی یا مشخصات مرورگر." },
  "states": { "emptyWhenZero": ["views", "visitors"],
              "emptyTitle": "در این بازه داده‌ای نیست", "emptyText": "…" },
  "root": {…} }
```

- **Waiting** and **failed with "try again"** need no key: a document with `states` has both, with one placeholder where today has one.
- **Empty** takes the words a list already uses (`emptyTitle`, `emptyText`, later `emptyAction`), so there is one way to say it. A list keeps its own, on its node.
- **An older dashboard:** documents ship inside the build, so none meets a newer one today. An older one would skip both keys and draw no title or states of its own, so if documents are ever stored, reading must be released before writing.
- **A wrong value:** the unit test refuses it with a sentence (`states.emptyWhenZero must be a list of field names.`); at run time the route draws today's page, never a blank one. A page with no hand-written twin would need the sentence on screen.
- The kernel is not touched: both keys stand outside `root`.

## The other two pages: what the form still cannot say

| `operator-home` (already drawn from its document) | `daftar-table` |
|---|---|
| title, description: `header` | title and line under it: `header`, from the record (`{{item.title}}`, not tried) |
| waiting, failed, empty: each block has its own; no `states` | waiting, failed: `states`; empty: the list's own |
| open: two header actions (site status, refresh) | open: two header links (back, owner screen) |
| stays code: new-requests block, accept dialog, row action | stays code: facts line, "table not found", export |

## Open

- The range still reaches the figures through the route, not the read's `bind`: figures and range come from two places.
- Section tabs, range control, privacy line: code.
- One container per screen is assumed.

## The trial

Behind the screen switch. 32 pairs (normal, waiting, failed, empty; Persian and Portuguese; 360 and 1280; light and dark): today's page and the document's are **pixel-identical** (Chromium, invented data). The dashboard's files grow by 1,058 bytes gzip in all; **FD-81 says weight must not rise**. The page-load measure was not run.

Seen in passing, both today and here: in Portuguese the failure sentence is in English.
