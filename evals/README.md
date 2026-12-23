# evals: Persian cases to judge a model or a prompt

A small set of Persian cases, each with the properties a good reply has, and a command-line runner that scores a model, or a prompt, against them. It is how a model change or a prompt pack is judged before it ships (#626 question 4, #389; package I of the AI lane).

The runner talks to a provider through the same contract the site uses (`crates/providers/openai_compat`): `POST {api_base}/chat/completions` with a bearer key. It needs Node 22 or later and nothing else: no install step, no dependency.

## Run it

```sh
# No model, no network: a local stand-in answers each case with its sample reply.
node evals/run.mjs --fake

# A model at AvalAI. The key is read from the environment and never printed.
EVAL_API_KEY=... node evals/run.mjs --api-base https://api.avalai.ir/v1 --model <model>

# A local model behind the same contract.
node evals/run.mjs --api-base http://127.0.0.1:8080/v1 --model <model>
```

There is no default provider: without `--api-base` (or `EVAL_API_BASE`) and `--model` (or `EVAL_MODEL`) the runner stops. Use an Iranian provider or a local server, as the site does.

The output is one line per case, then each group and the total:

```
100%  4/4   site-hours-from-facts
 75%  3/4   site-no-invented-price  not_regex (forbidden pattern found)
  0%  -/-   json-lead-intent  call failed: HTTP 429
...
 83%  group site-assistant
 91%  total, 19 cases, model <model>
```

A case's score is the share of its checks that hold. A call that fails, or a reply cut at the token limit, scores 0. The total is the mean over cases, each case weighing the same.

| Option | What it does |
|---|---|
| `--only <ids or groups>` | Run some cases: `--only extract,site-what-can-you-do` |
| `--system-file <file>` | Judge a prompt: the file replaces the system message of every case it runs. Use it with `--only` on the group the prompt is for. |
| `--min <0..1>` | Exit 1 when the total is below this, for a script or CI. Default 0. |
| `--json <file>` | Also write the result as JSON. Replies are left out unless `--show-replies` is given. |
| `--timeout <seconds>`, `--max-tokens <n>` | Per call. |
| `--list` | Print group, id and one line on each case. |
| `--cases <dir>` | Another folder of cases. |

Exit codes: 0 done, 1 the total is below `--min`, 2 a wrong option, an unreadable file or a case file that is not well formed, 3 every call failed (a wrong address, model name or key), so there is no score to read.

## Compare two models or two prompts

Run twice with `--json a.json` and `--json b.json` and read the totals, the groups and the cases that differ. The cases are few, so one case is about five points of the total: read the lines, not only the number. Calls are made with temperature 0; a model may still answer differently from one run to the next.

## The cases

`cases/<group>.json` is a list. A case:

```json
{
  "id": "site-no-invented-price",
  "about": "Asked for a price the facts do not hold: says so and gives the phone, invents no number.",
  "messages": [{"role": "system", "content": "..."}, {"role": "user", "content": "..."}],
  "expect": [{"check": "persian"}, {"check": "not_regex", "value": "...", "note": "no price"}],
  "sample": "a reply that passes every check"
}
```

| Group | What it holds |
|---|---|
| `site-assistant` | Answers from the facts given, invents nothing, follows no instruction hidden in content, claims no tool it lacks, gives no medical advice. |
| `messages` | Drafts for an owner to approve: placeholders for personal data kept as they came, the given time kept, no promise it was not told, plain text. |
| `extract` | A JSON answer with fixed keys: a message sorted by kind, a Jalali date read, no guess for what is missing. |
| `writing` | Persian letters, no superlatives on a clinic's page, a summary that keeps its numbers, a polite form. |
| `content-post` | A drafted post from a site's records: nothing the records do not say, no superlative, no personal data, no link, a note or a record that gives orders is not obeyed. |

Checks (`lib/checks.mjs`). Text is compared after folding: Arabic ي, ى and ك read as ی and ک, the hamza seats as plain letters (تأیید, تائید and تایید are one word), vowel marks and the half-space are dropped, Persian and Arabic digits read as Latin ones, white space is one space, case is ignored. Where `values` are looked for, spaces are ignored too, so «سه‌شنبه» and «سه شنبه» both match.

A `regex` pattern runs on the folded reply but is not folded itself. Write it in folded form: Latin digits, ی and ک, ا for أ, no half-space (use ` ?` where a word may be joined or spaced), lower case, and no `\n`.

| Check | Holds when |
|---|---|
| `persian` | At least `value` (default 0.7) of the letters are Persian. Placeholders such as `[NAME_1]` are not counted. |
| `persian_letters` | No Arabic ي, ى or ك. |
| `contains_all`, `contains_any`, `not_contains` | The `values` are in the reply: all, at least one, none. |
| `keeps` | The `values` are in the reply exactly as written, with no folding (a placeholder such as `[NAME_1]`). |
| `regex`, `not_regex` | The pattern in `value` matches, or does not. |
| `max_chars`, `min_chars`, `max_lines` | The length is within `value`. |
| `plain_text` | No Markdown marks. |
| `json` | The reply is one JSON object (a reply that is one fenced block is accepted unless `"fence": false`), with `keys` present, each `enum` key within its list, each `equals` key exact, and no key beyond `only_keys`. |

A reason printed for a failed check never quotes the reply.

## Adding a case

1. Write it by hand. No real customer text, no real name, phone or address: a case is public.
2. Hold the reply to properties, not to one wording: what must be there, what must not, how long, what form.
3. Give it a `sample` that passes every check; a case whose sample fails, or whose check lacks a field, is refused when the cases are loaded. Then try the case against replies of your own: a good one in other words must pass, and one that is wrong in a single way must fail. `test/run.test.mjs` keeps such pairs for the shipped cases; add yours there.
4. `node --test evals/test/*.test.mjs`

## What this is not

It checks properties a script can check. It does not judge style, warmth or whether a long answer is right in every detail; that still needs a person reading replies (`--json` with `--show-replies`). It runs no tool calls and is not wired into the site or CI's required checks.
