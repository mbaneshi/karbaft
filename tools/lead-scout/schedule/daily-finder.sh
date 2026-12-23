#!/usr/bin/env bash
# The daily finder, one run: ask the open map for the trades in the settings,
# look at the sites of what is new, hand at most `per_day` businesses to the
# site. Nothing here writes to anyone. Off until the settings say "enabled".
#
#   KARB_BIN         the site's binary          (default: karb)
#   KARB_CONFIG      the site's config file     (required)
#   FINDER_BIN       the finder as one compiled file, for a host without bun
#                    (default: `bun run src/daily.ts` beside this script)
#   FINDER_SETTINGS  this site's settings file  (required)
#   FINDER_STATE     what was already handed over (required; kept between runs)
set -euo pipefail
cd "$(dirname "$0")/.."

: "${KARB_CONFIG:?set KARB_CONFIG to the config file of the site}"
: "${FINDER_SETTINGS:?set FINDER_SETTINGS to the finder settings of the site}"
: "${FINDER_STATE:?set FINDER_STATE to a file that outlives the run}"
KARB_BIN="${KARB_BIN:-karb}"
if [ -n "${FINDER_BIN:-}" ]; then finder=("$FINDER_BIN"); else finder=(bun run src/daily.ts); fi

# The run's files hold business contact details: a folder of their own,
# readable by this user only, removed however the run ends.
umask 077
run="$(mktemp -d)"
trap 'rm -rf -- "$run"' EXIT

# A file left by a run whose import failed: those were never handed over.
rm -f -- "$FINDER_STATE.pending"

status=0
"${finder[@]}" --settings "$FINDER_SETTINGS" --state "$FINDER_STATE" --out "$run" || status=$?
# A run that stopped half way still files what it found before it stopped.
if [ -s "$run/prospects.jsonl" ]; then
  "$KARB_BIN" data import --config "$KARB_CONFIG" --command crm.import --input "$run/prospects.jsonl"
fi
if [ -f "$FINDER_STATE.pending" ]; then
  mv -- "$FINDER_STATE.pending" "$FINDER_STATE"
fi
exit "$status"
