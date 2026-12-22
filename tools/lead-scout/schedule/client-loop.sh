#!/usr/bin/env bash
# The client loop, one run: find → look at each business's own site → hand
# the list to the site, which files the deals and writes the first messages.
# Nothing here sends anything: every message waits in the site's inbox for a
# person. Run it from a timer (see client-loop.timer); a second run over the
# same businesses changes nothing.
#
#   KARB_BIN     the site's binary              (default: karb)
#   KARB_CONFIG  the site's config file         (required)
#   CAMPAIGN     the run's name                 (default: scout:dental:shiraz)
#   ASSET_TAG    the approved first message     (default: first-contact)
#   SCOPE        shiraz | fars                  (default: shiraz)
#   OUT          where the run's files go       (default: out/loop)
set -euo pipefail
cd "$(dirname "$0")/.."

: "${KARB_CONFIG:?set KARB_CONFIG to the config file of the site}"
KARB_BIN="${KARB_BIN:-karb}"
CAMPAIGN="${CAMPAIGN:-scout:dental:shiraz}"
ASSET_TAG="${ASSET_TAG:-first-contact}"
SCOPE="${SCOPE:-shiraz}"
OUT="${OUT:-out/loop}"

# The run's files hold business contact details: readable by this user only,
# and removed when the run ends, whichever way it ends.
umask 077
trap 'rm -rf "$OUT"' EXIT

bun run scout --scope "$SCOPE" --refresh --presence --out "$OUT"
bun run prospects --out "$OUT" --campaign "$CAMPAIGN" --asset-tag "$ASSET_TAG"
"$KARB_BIN" data import --config "$KARB_CONFIG" --command crm.import --input "$OUT/prospects.jsonl"
