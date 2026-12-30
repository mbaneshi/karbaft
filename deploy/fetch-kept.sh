#!/bin/sh
# Fetches one pinned file for the image build and keeps it, so that a lost
# build layer does not mean a new download.
#
#   fetch-kept.sh <url> <sha256> <folder that is kept> [seconds to wait, 5400]
#
# Prints the path of the file, whose sum is right. Everything else goes to
# stderr. In deploy/Dockerfile the folder is a BuildKit cache mount.
#
# - A copy that is kept is used without the network. Its sum is checked every
#   time; a wrong sum is red, and the copy is removed so that the next build
#   fetches it again.
# - A line that stands still (under 1 KB/s for 30 s) or breaks off is tried
#   again and goes on where it stopped: the part is kept in the same folder,
#   also for the next build.
# - A line that crawls but moves is waited for: every two minutes one line
#   says how much has come, so that crawling can be told from hanging.
# - After the seconds given, the step ends red and says what it waited for
#   and how much of the file it has. The wait is long on purpose (90 minutes):
#   a release makes its tag before this build, so giving up early leaves a
#   tagged version that cannot be built again without a hand.
# - A fetched file with a wrong sum is red and removed. Only the one url.
set -eu
[ $# -ge 3 ] || { sed -n '5s/^# *//p' "$0" >&2; exit 2; }
url=$1 sha=$2 dir=$3 wait=${4:-5400}
kept=$dir/${url##*/} part=$dir/${url##*/}.part
mkdir -p "$dir"
sum() { sha256sum "$1" | cut -d' ' -f1; }
size() { [ -f "$1" ] && wc -c <"$1" | tr -d ' ' || echo 0; }

if [ -f "$kept" ]; then
	got=$(sum "$kept")
	if [ "$got" != "$sha" ]; then
		rm -f "$kept"
		echo "fetch-kept: RED: the kept copy of ${url##*/} has the sum $got, not $sha. It is removed; the next build fetches it again from $url." >&2
		exit 1
	fi
	echo "fetch-kept: ${url##*/} from the kept copy, sum right, nothing fetched" >&2
	echo "$kept"
	exit 0
fi

began=$(date +%s) tries=0
# Its own output goes nowhere: the caller reads this script's output for the
# path and would wait for the watcher's last sleep.
(while sleep "${FETCH_KEPT_SAYS:-120}"; do
	echo "fetch-kept: $(size "$part") bytes of ${url##*/} have come, $(($(date +%s) - began)) s of $wait" >&2
done) >/dev/null &
says=$!
trap 'kill "$says" 2>/dev/null || true' EXIT
while :; do
	left=$((wait - $(date +%s) + began))
	if [ "$left" -le 0 ]; then
		have=$(size "$part")
		if [ "$have" -gt 0 ]; then have="have $have bytes of it after $tries tries. The part is kept; the next build goes on from there."; else have="have nothing of it after $tries tries."; fi
		echo "fetch-kept: RED: waited $wait s for $url and $have" >&2
		exit 1
	fi
	tries=$((tries + 1))
	rc=0
	code=$(curl -fsSL -C - --connect-timeout 20 --speed-limit 1024 --speed-time 30 --max-time "$left" -o "$part" -w '%{http_code}' "$url") || rc=$?
	[ "$rc" != 0 ] || break
	# 416, or curl's 33: the server will not go on from where the part ends. A
	# whole part is taken as it is; any other part starts again from nothing.
	# Every other failure (a broken line, a 503) keeps the part.
	if [ "$code" = 416 ] || [ "$rc" = 33 ]; then
		if [ -f "$part" ] && [ "$(sum "$part")" = "$sha" ]; then break; fi
		rm -f "$part"
	fi
	echo "fetch-kept: try $tries ended with curl's $rc (http $code) at $(size "$part") bytes; again in 5 s, $left s left" >&2
	left=$((wait - $(date +%s) + began))
	[ "$left" -lt 5 ] || left=5
	[ "$left" -le 0 ] || sleep "$left"
done

got=$(sum "$part")
if [ "$got" != "$sha" ]; then
	rm -f "$part"
	echo "fetch-kept: RED: $url gave a file with the sum $got, not $sha. Nothing is kept." >&2
	exit 1
fi
mv "$part" "$kept"
echo "fetch-kept: ${url##*/} fetched in $tries tries, $(($(date +%s) - began)) s, sum right, kept" >&2
echo "$kept"
