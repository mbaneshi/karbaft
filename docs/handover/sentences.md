# Sentences as texts, not functions: the shape, on three files

The founder wants every sentence of the dashboard to be a replaceable field. Today about 267 of them are functions. A function cannot be listed, stored, replaced by a site or named in a screen document. A text with named places can.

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

**When a place is missing.** Forgotten or misspelt in a translation: the test is red and names the file and the sentence. Forgotten by the page: the type check is red. Should it still happen, the reader sees `{name}` in the sentence; nothing breaks and nothing is hidden.

**How a site could replace one sentence later** (not built). Each text has an address, such as `colleagues.offTitle`. A site keeps a small list, address to text, for one language; it is laid over the language's texts before the page draws, where `bilingual()` picks the language today. Two things are needed first: a message file must know its own name when the program runs (today only tests know it), and saving must refuse a text whose places are not those of the original. The text is shown as text, never as HTML.

**Done as the sample:** `account.ts`, `colleagues.ts`, `brief.ts`, in Persian, English and Portuguese: 8 sentences. Their words are unchanged, held in each language by `phrase.test.ts`. The same test holds, for every message file, that a sentence has the same places in all three languages, and that the list of functions only gets shorter.

**F's yes, with four conditions** (31 December; each has a test in `phrase.test.ts`)

1. A number that is no amount (a year, a phone, a code) is given as text. `phrase` writes every number with thousands.
2. `{n}` alone chooses the form of a sentence that counts.
3. A text's address (`colleagues.offTitle`) is a contract after its first use. `messages/sentences.json` holds the addresses; the test is red when one goes.
4. The text is chosen first and filled once, always as plain text. A person named `{n}` stays `{n}`.

TypeScript reads the places out of the text: one forgotten by the page, misspelt or too many is a type error. The server's own filling of `{n}` is not touched. `claude/own-words` goes in first, this on top.

**Not in this shape:** a function that chooses between two different sentences (`on ? … : …`), about one in ten. Each becomes two texts, and the page chooses. The six with a body of their own are looked at one by one.

## The order of the rest

252 sentences in 31 files, each in three languages, and those of `agent.ts` in shapes of their own, by hand at the end. A file is free when no open branch touches it, its twins or a page that uses its sentences. The free ones were 8, with 29 sentences: one group, done. The others follow as their branches land.

`node scripts/sentences.mjs` (in `web/dashboard`) lists what it can turn and what it does not dare, and why; `--write` turns. It goes away with the last function. "By hand": the function chooses between texts, counts, or calls something.

| Group | File | By itself | By hand | Waits for |
|---|---|---|---|---|
| 1, done | `channels.ts` | 1 | 3 | – |
| 1, done | `docHistory.ts` | 2 | 0 | – |
| 1, done | `end-users.ts` | 1 | 2 | – |
| 1, done | `files.ts` | 6 | 1 | – |
| 1, done | `languages.ts` | 0 | 1 | – |
| 1, done | `onboarding.ts` | 1 | 0 | – |
| 1, done | `plans.ts` | 0 | 4 | – |
| 1, done | `settings.ts` | 6 | 1 | – |
| 2 | `guide.ts` | 2 | 1 | closed-days |
| 2 | `login.ts` | 1 | 2 | signin-again |
| 2 | `outbox.ts` | 1 | 2 | closed-days |
| 2 | `translations.ts` | 3 | 4 | closed-days |
| 2 | `appointments/messages.ts` | 21 | 1 | closed-days |
| 2 | `charges/messages.ts` | 14 | 0 | signin-again |
| 2 | `studio/messages.ts` | 0 | 8 | signin-again |
| 2 | `overview.ts` | 3 | 0 | ui-1-join-3, ui-2-join |
| 2 | `pagePreview.ts` | 2 | 0 | ui-1-join-3, ui-2-join |
| 2 | `crm/messages.ts` | 24 | 3 | ui-1-join-3, ui-2-join |
| 2 | `bazdid.ts` | 8 | 1 | closed-days, ui-1-join-3, ui-2-join |
| 2 | `daftar.ts` | 1 | 4 | closed-days, ui-1-join-3, ui-2-join |
| 2 | `entities.ts` | 9 | 3 | closed-days, ui-1-join-3, ui-2-join |
| 2 | `fleet.ts` | 3 | 3 | closed-days, ui-1-join-3, ui-2-join |
| 2 | `home.ts` | 2 | 4 | closed-days, ui-1-join-3, ui-2-join |
| 2 | `kit-data.ts` | 13 | 0 | closed-days, ui-1-join-3, ui-2-join |
| 2 | `modules.ts` | 10 | 4 | closed-days, program-is-newer, signin-again |
| 2 | `patterns.ts` | 7 | 0 | closed-days, ui-1-join-3, ui-2-join |
| 2 | `usage.ts` | 1 | 0 | closed-days, ui-1-join-3, ui-2-join |
| 2 | `inbox/messages.ts` | 3 | 0 | closed-days, ui-1-join-3, ui-2-join |
| 2 | `shop/messages.ts` | 26 | 3 | closed-days, ui-1-join-3, ui-2-join |
| 2 | `sales/messages.ts` | 11 | 10 | closed-days, sales-currency, ui-1-join-3, ui-2-join |
| 2 | `kit.ts` | 5 | 0 | closed-days, program-is-newer, signin-again, ui-1-join-3, ui-2-join |
| | **Together** | **187** | **65** | |
