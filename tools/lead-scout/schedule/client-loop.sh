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
set -euo pipefail
cd "$(dirname "$0")/.."

: "${KARB_CONFIG:?set KARB_CONFIG to the config file of the site}"
KARB_BIN="${KARB_BIN:-karb}"
CAMPAIGN="${CAMPAIGN:-scout:dental:shiraz}"
ASSET_TAG="${ASSET_TAG:-first-contact}"
SCOPE="${SCOPE:-shiraz}"

# The run's files and the map's raw answer hold business contact details: they
# live in a folder of their own, readable by this user only, which is removed
# when the run ends, whichever way it ends.
umask 077
run="$(mktemp -d)"
trap 'rm -rf -- "$run"' EXIT

bun run scout --scope "$SCOPE" --refresh --presence --cache "$run/overpass.json" --out "$run"
bun run prospects --out "$run" --campaign "$CAMPAIGN" --asset-tag "$ASSET_TAG"
"$KARB_BIN" data import --config "$KARB_CONFIG" --command crm.import --input "$run/prospects.jsonl"
