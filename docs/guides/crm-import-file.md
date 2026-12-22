# The prospect hand-over file (`crm.import`)

A list of found businesses becomes pipeline rows through one file and one command:

```sh
karb data import --config site.toml --command crm.import --input prospects.jsonl
```

Anything may write the file: `tools/lead-scout` (`bun run prospects`), a person, or
another tool. This page is its format. The format only grows: a field is never
renamed or removed, and a new field is always optional.

**The file is personal data.** It names businesses and may name the person who
works each deal. Keep it out of every repository, and delete it after the import.

## Shape

One JSON object per line. Each line is one batch, filed business by business; 
`tools/lead-scout` writes 50 businesses a line; use the same.

```json
{"prospects": [ { "business": { … }, "audit": { … }, "plan": { … }, "campaign": "…", "asset_tag": "…", "min_score": 25 } ]}
```

### `business` (required)

| Field | Required | Meaning |
| --- | --- | --- |
| `name` | yes | The business's name |
| `source` | yes | `osm`, `directory`, `website`, `manual` or `import` |
| `source_ref` | yes | A stable id at the source, e.g. `osm:node/123` or the page's address. The same value twice is the same business |
| `category` | | The industry, e.g. `dental clinic` |
| `city`, `district`, `address` | | |
| `website` | | The current website; empty means it has none |
| `phone` | | The business's public landline, never a person's mobile; a mobile number is not stored |
| `collected_at` | | When the source's data was read (UTC, `2026-12-22T09:00:00.000Z`) |
| `verified_at` | | When a person checked the business at its source, as a time. With it the business is filed as verified; without it, or with anything else, as unverified |
| `usage_restrictions` | | A licence condition of the source, e.g. `ODbL: attribution required` |

### `audit` (optional)

What a look at the business's own homepage showed. Leave it out when the business
has no website or its site was not looked at.

Every field below is required once `audit` is given, and no other is taken. The look
is at the first page of the site: a `website` with a path or a query counts as not
checked.

| Field | Meaning |
| --- | --- |
| `status` | `ok`, `no_site`, `error` (unreachable), `robots_disallowed`, `not_html` |
| `https`, `mobile`, `booking`, `contact` | true or false: secure connection, phone-ready, online booking, a way to ask |
| `checked_at` | When the look was made. One older than 30 days is not a look |

The site works out a score from 0 to 100 (higher means more to offer) and the
reasons behind it. The file does not carry a score. A look with `status`
`error`, `robots_disallowed` or `not_html`, or `no_site` beside a stored website, says
nothing about the site: no score and no message. So does a `website` on a host many businesses share (a social page, a
directory).

### `plan` (optional)

What the person who qualified the prospect wrote down. Every field is optional.

| Field | Meaning |
| --- | --- |
| `observed_problems` | What is wrong today, in plain words (up to 1,000 characters) |
| `recommended_solution` | What we would build (up to 1,000 characters) |
| `effort_days` | Estimated delivery effort in working days, 0 to 365 |
| `estimated_value_rial` | Estimated value in whole rials |
| `priority` | `low`, `normal` or `high` |
| `next_action` | The next thing to do (up to 300 characters) |
| `next_follow_up` | When to do it (UTC) |
| `owner` | The username of the person who works the deal |

An unknown field inside `plan` is refused, so a misspelt name does not pass silently.

### The rest

| Field | Meaning |
| --- | --- |
| `campaign` | Which run found it, e.g. `scout:dental:shiraz` |
| `asset_tag` | The approved message asset the first message is written from; empty files the deal with no message |
| `min_score` | A business scoring below this gets a deal and no message (default 25) |

## What the site does with a line

- **A new business** is filed with one deal, its audit, its score, and the plan
  on the deal. The deal starts as `qualified` when the business has `verified_at`
  and the plan has `recommended_solution`; otherwise as `discovered`.
- **A business already filed** (the same `source_ref`): only its score moves, and
  not once a person has set it; a website a person added is the one that counts, and
  one a person cleared does not come back. On
  its open deal the plan fills fields that are still empty and never replaces
  what a person wrote.
- **A possible duplicate** (the same phone, site or name in the same city under
  another `source_ref`) is skipped and left for a person.
- **A business a person rejected** is skipped.
- **A first message**, where `asset_tag` is given, is written once per business,
  ever (also after its deal is deleted), as a draft
  that waits in the inbox. Nothing is sent. A business that was contacted, said
  no, or whose deal moved on gets none. A waiting message is checked again at
  approval: it is refused when the look is older than 30 days, the website has
  changed, the finding no longer holds or the business was rejected. The approval
  card links to the site, to be opened once before approving.

For each line the command prints `{filed, updated, skipped, drafted,
mobiles_dropped, failed, possible_duplicates, refused}`: counts, and for the last
three the `source_ref` of each record with why. A record that cannot be read or
filed is counted in `failed` and the run goes on; a line that is not JSON is skipped,
and the command ends with an error naming it. Running the same file twice changes
nothing the second time.
