# shellcheck shell=bash
# Read by check-queue, queue-status and check-share, not run by itself: gives them the
# function holds of the mac-check beside it, so that there is one, and its mark covers it.
# shellcheck disable=SC1090
eval "$(sed -n '/^holds() {$/,/^}$/p' "$(dirname "${BASH_SOURCE[0]}")/mac-check")"
declare -F holds >/dev/null || { echo "scripts/mac-check beside check-holds.sh has no function holds" >&2; exit 2; }
