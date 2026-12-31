# A page loads only its own language's words

State on 2026-12-31: built on this branch, stands on claude/views-by-address 7c6aaf0a5. Unit tests and the new browser tests are green; the full browser suite is still running.

In the built program the English and Portuguese twins of the message files are one file per language, asked for only by a reader who needs it (`web/dashboard/scripts/vite-own-words.mjs`, `src/lib/words.ts`). Sources and unit tests are as before. Persian stays inside each message file.

| /shop/orders, first visit | before | after |
|---|---|---|
| Persian | 349 KB, 5.3 s | 247 KB, 4.6 s |
| English | 390 KB, 6.0 s | 346 KB, 6.4 s |
| Portuguese | 430 KB, 7.5 s | 440 KB, 8.1 s |

Packed scripts; time until the heading on 100 KB/s with 300 ms, five runs. English and Portuguese are slower: the words file is asked for only after the program has arrived. Asking for it in the page's head is the open repair.

## For the sentences work (claude/sentences)

1. **Does it fit?** Yes. The split moves whole twin files and does not care whether a value is a text or a function. Loading first, sentences on top. In `i18n.ts` this branch adds `WORDS_FOR` and leaves `bilingual()` alone, so the one-word change to the test registry is separate.
2. **Does a file know its own name at run time?** Not yet. The build step knows each twin's path under `src` and uses it to find the words, but `bilingual()` is given no name. The same step could hand it over in a few lines; it would have to match the name tests see (`callerFile`), and files that use `resolve()` instead need a look.
