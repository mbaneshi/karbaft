# Sentences as texts, not functions: the shape, on three files

The founder wants every sentence of the dashboard to be a replaceable field. Today about 800 of them, in some 118 files, are functions. A function cannot be listed, stored, replaced by a site or named in a screen document. A text with named places can.

| | Before | After |
|---|---|---|
| A word or a date | `` offTitle: (name: string) => `Switch off ${name}?` `` | `offTitle: 'Switch off {name}?'` |
| A count | `` (n) => n === 0 ? 'No other …' : `… ${n} device${n === 1 ? '' : 's'}.` `` | `{ none: 'No other …', one: '… {n} other device.', other: '… {n} other devices.' }` |
| On the page | `T.offTitle(name)` | `phrase(T.offTitle, { name })` |

**One function**, `phrase` in `web/dashboard/src/lib/phrase.ts`. No library.

- `{n}` is the form the server's words already use (`crates/words`).
- A number is given as a number and written in the reader's digits. A text goes in as it is.
- `none` is for exactly 0. `one`, `two`, `few`, `many`, `other` are the language's own plural forms, from the browser. A language writes those it has: Persian here only `none` and `other`.
- A place without a value stays visible as `{name}`.

**What a translator sees.** `Switch off {name}?`: a whole sentence. They may move `{name}` anywhere in it, use it twice, and must not translate the word in the braces. For a count they see one sentence for each form, and write those their language has. No code.

**When a place is missing.** Forgotten or misspelt in a translation: the test is red and names the file and the sentence. Forgotten by the page: the reader sees `{name}` in the sentence; nothing breaks and nothing is hidden.

**How a site could replace one sentence later** (not built). Each text has an address, such as `colleagues.offTitle`. A site keeps a small list, address to text, for one language; it is laid over the language's texts before the page draws, where `bilingual()` picks the language today. Two things are needed first: a message file must know its own name when the program runs (today only tests know it), and saving must refuse a text whose places are not those of the original. The text is shown as text, never as HTML.

**Done as the sample:** `account.ts`, `colleagues.ts`, `brief.ts`, in Persian, English and Portuguese: 8 sentences. Their words are unchanged, held in each language by `phrase.test.ts`. The same test holds that these files have no function left and that each sentence has the same places in all three languages; a file joins it when it is done.

**For F and cell-spec to say yes or no to**

1. The shape: `{name}`, and `none / one / other` as fields of their own.
2. A wrong or missing place is caught by the test and seen on the screen, but not by the type checker, as a function's argument was. Proposed: accept it.
3. `i18n.ts` changes by one word: the test registry also keeps the Persian text. cell-spec is working on that file.

**Not in this shape:** a function that chooses between two different sentences (`on ? … : …`), about one in ten. Each becomes two texts, and the page chooses. The six with a body of their own are looked at one by one.
