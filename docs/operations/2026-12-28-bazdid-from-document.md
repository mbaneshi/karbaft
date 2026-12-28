# The visits overview from its document: what the form cannot say yet

Job 6, first page (`/bazdid`). Base: `v0.18.49` d0d7891c7. Today's look and tokens; F's sample is not in the repository yet. Nothing is switched on.

## Drawn from the document today

The four figures, the daily trend, their words in Persian, English and Portuguese (the Portuguese file is from 782ac85ea), and the trend panel's own "no data" words.

## Still drawn by the route, because the form has no key or node for it

A screen document has exactly `screen`, `arguments` and `root` (held by `crates/server/tests/screens.rs`), and none of the 15 view types is a header, a tab row, a control or an empty state. **None of these is added; one sample line each, for the founder to see the form first.**

| Part | Sample line |
|---|---|
| Title and description | `"header": {"title": "آمار بازدید", "description": "…"}` |
| The eight section tabs (shared by all eight pages of the section) | `{"id": "sections", "type": "view-tabs", "props": {"items": [{"label": "نمای کلی", "href": "/bazdid"}]}}` |
| Range and "compare with previous period" | `{"id": "range", "type": "view-range", "props": {"compare": "مقایسه با دورهٔ قبل"}}` |
| The range reaching the read | `"bind": {"from": "bazdid.overview", "with": {"range": "{{arg.range}}"}}` |
| Failed, with "try again" | `"states": {"error": {"retry": true}}` on the grid's `bind` |
| Nothing in the range: one message instead of figures and trend | `"empty": {"when": "{{item.empty}}", "title": "در این بازه داده‌ای نیست", "text": "…"}` |
| The privacy line under the page | `{"id": "privacy", "type": "view-note", "props": {"text": "بدون کوکی؛ …"}}` |

**Waiting** needs no key: the tree already draws a placeholder per node. It is not turned on here, because the route shows one placeholder for the block and the tree would show five; that is a choice of look.

So "the whole page from its document" is not possible without new form. The smallest useful first step is probably empty and failed (they repeat on every page); tabs and range are the section's frame and may rightly stay code.
