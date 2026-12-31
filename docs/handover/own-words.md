# A page loads only its own language's words

State on 2026-12-31: built on this branch, stands on claude/views-by-address 7c6aaf0a5.

In the built program each language's words are one file, asked for only by a reader who needs it: none for Persian, one for English, one for Portuguese (which holds Portuguese and only the English it lacks). Persian stays inside each message file. The page's head asks for the words and for the font with the program. Who this is, the settings groups and the modules are asked at once. A words file that is refused, or silent for ten seconds, leaves a page that stands, says so and offers to load again (`web/dashboard/src/lib/lostWords.ts`).

First visit of a phone, 100 KB/s and 300 ms, API answers 300 ms late; seconds until the page stands in its own font, median of five:

| | before | after |
|---|---|---|
| fa /outbox | 6.5 | 4.8 |
| fa /shop/orders | 7.2 | 5.4 |
| fa /end-users | 7.0 | 5.4 |
| en /shop/orders | 8.7 | 7.0 |
| pt /shop/orders | 9.4 | 8.1 |

## For the sentences work (claude/sentences)

1. **Does it fit?** Yes. The split moves whole twin files and does not care whether a value is a text or a function. Loading first, sentences on top. One thing to check there: `scripts/words-rest.mjs` cuts an English text only where Portuguese has a string, list or function under the same key; an object of plural forms is looked into, form by form, so a language that lacks a form keeps the English one.
2. **Does a file know its own name at run time?** Not yet. The build step knows each twin's path under `src`, but `bilingual()` is given no name.

## Open

A window for any lost piece of the program is being built on claude/lost-piece; when it is in, `showLostWords` can give way to it.
