#!/bin/sh
# Fetch every license title from the national licensing portal (mojavez.ir).
#
# mojavez.ir refuses connections from outside Iran, so run this on a host with
# Iranian egress and stream the result back, e.g.:
#   ssh arvan-box sh -s < fetch.sh > .cache/raw-pages.jsonl
#
# Output: one JSON line per page of the portal's public search endpoint (the
# same call its own search box makes). Polite by design: one request per
# second, one pass, 100 rows a page (the portal's cap).
set -eu
BASE="${MOJAVEZ_BASE:-https://mojavez.ir/api/1.0/g4bv2}"
SIZE=100
UA="karbaft-license-catalogue/0.1 (+https://karbaft.ir)"

page() {
  curl -sS --fail -m 60 -A "$UA" -H 'Content-Type: application/json' \
    -X POST -d "{\"page\":$1,\"size\":$SIZE,\"searchValue\":\"\"}" \
    "$BASE/nlp/nama/search" | tr -d '\n'
  echo
}

first=$(page 1)
echo "$first"
total=$(printf '%s' "$first" | sed -n 's/^{"total":\([0-9]*\).*/\1/p')
[ -n "$total" ] || { echo "fetch.sh: no total in first page" >&2; exit 1; }
pages=$(( (total + SIZE - 1) / SIZE ))
echo "fetch.sh: total=$total pages=$pages" >&2
p=2
while [ "$p" -le "$pages" ]; do
  sleep 1
  page "$p"
  p=$((p + 1))
done
