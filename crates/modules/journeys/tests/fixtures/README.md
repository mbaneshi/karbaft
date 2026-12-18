# Sample licences

`sample-licenses.jsonl`: 20 licences, one JSON object per line, in the shape of
one entry of `licenses.import`'s `licenses` array. Public catalogue data only
(no personal data).

How it was sampled (2026-12-18): the 4,902-licence export of
`scripts/export-licenses.py`, sorted by id; for each of the first 17 sectors
(alphabetical) the lowest-id licence with 5 to 40 items; plus the first licence
with no items; the licence with 118 items (the largest); and one more licence
with a description and an amount. Text is stored as exported (Persian digits,
half-spaces, Arabic variants all occur).

Not in the sample: two items sharing `(kind, seq)`. The table's primary key
forbids it, so the parity test builds that case in memory.
