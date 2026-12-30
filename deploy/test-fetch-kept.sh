#!/usr/bin/env bash
# The test of deploy/fetch-kept.sh, the step of deploy/Dockerfile that fetches
# zig: a made-up file of 3 MB from a server on this machine that can break
# the line, stand still, or give another file.
#
#   bash deploy/test-fetch-kept.sh            with this machine's sh and curl
#   bash deploy/test-fetch-kept.sh --docker   the same script in
#                                             buildpack-deps:bookworm-curl, the
#                                             curl the build image has
#
# Needs python3 (the server); not run in CI. It never asks ziglang.org.
# shellcheck disable=SC2016,SC2034 # each check is a text that `ok` evals later, so its
# variables are in single quotes on purpose, and `rc` and `out` are read only there.
set -euo pipefail
here=$(CDPATH='' cd -- "$(dirname "$0")" && pwd)
work=$(mktemp -d)
port=$((20000 + RANDOM % 20000))
url=http://127.0.0.1:$port/zig-made-up.tar.xz
failed=0
trap 'kill "${server:-}" 2>/dev/null || true; rm -rf "$work"' EXIT

head -c 3000000 /dev/urandom >"$work/file"
head -c 3000000 /dev/urandom >"$work/other"
sha=$(sha256sum "$work/file" | cut -d' ' -f1)

cat >"$work/server.py" <<'PY'
"""Serves one file with Range. The file `mode` beside it says how: whole, break (the
line is cut after 400 kB of each answer), stall (200 kB, then nothing), other (another
file). Each request is written to `log` as `<first byte asked for>`."""
import http.server, os, socket, sys, time
d, port = sys.argv[1], int(sys.argv[2])
class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def do_GET(self):
        mode = open(os.path.join(d, "mode")).read().strip()
        data = open(os.path.join(d, "other" if mode == "other" else "file"), "rb").read()
        start = 0
        r = self.headers.get("Range")
        if r:
            start = int(r.split("=")[1].split("-")[0])
        with open(os.path.join(d, "log"), "a") as f:
            f.write(f"{start}\n")
        if start >= len(data):
            self.send_response(416); self.send_header("Content-Length", "0"); self.end_headers(); return
        body = data[start:]
        self.send_response(206 if r else 200)
        if r:
            self.send_header("Content-Range", f"bytes {start}-{len(data) - 1}/{len(data)}")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        if mode == "break":
            self.wfile.write(body[:400000]); self.wfile.flush()
            self.close_connection = True; self.connection.shutdown(socket.SHUT_RDWR); return
        if mode == "stall":
            self.wfile.write(body[:200000]); self.wfile.flush(); time.sleep(600); return
        self.wfile.write(body)
http.server.ThreadingHTTPServer(("127.0.0.1", port), H).serve_forever()
PY
echo whole >"$work/mode"
python3 -I "$work/server.py" "$work" "$port" &
server=$!
for _ in $(seq 50); do curl -fs -o /dev/null "$url" 2>/dev/null && break; sleep 0.1; done

# fetch <kept folder> [seconds]: runs the script; its path in $out, its words in $work/err, its exit in $rc.
fetch() {
	rc=0
	if [ "${docker:-}" = 1 ]; then
		out=$(docker run --rm --network host -e FETCH_KEPT_SAYS=10 -v "$here/fetch-kept.sh:/fetch-kept:ro" -v "$1:/kept" buildpack-deps:bookworm-curl \
			sh /fetch-kept "$url" "$sha" /kept "${2:-60}" 2>"$work/err") || rc=$?
		out=${out/#\/kept/$1}
	else
		out=$(FETCH_KEPT_SAYS=10 sh "$here/fetch-kept.sh" "$url" "$sha" "$1" "${2:-60}" 2>"$work/err") || rc=$?
	fi
}
ok() { if eval "$2"; then echo "  ok   $1"; else echo "  FAIL $1"; sed 's/^/       /' "$work/err" | tail -4; failed=1; fi; }
[ "${1:-}" != --docker ] || docker=1

echo "1. without the copy, on a line that breaks off every 400 kB"
k=$work/kept1 && mkdir "$k" && : >"$work/log" && echo break >"$work/mode"
fetch "$k"
ok "exit 0, and the file has the right sum" '[ "$rc" = 0 ] && [ "$(sha256sum "$out" | cut -d" " -f1)" = "$sha" ]'
ok "it went on where it stopped: $(tr '\n' ' ' <"$work/log")" '[ "$(wc -l <"$work/log")" -ge 7 ] && [ "$(sort -n "$work/log" | tail -1)" -ge 2400000 ]'
ok "it says how many tries: $(tail -1 "$work/err")" 'grep -q "fetched in [0-9]* tries" "$work/err"'
ok "no part is left" '[ ! -e "$k/zig-made-up.tar.xz.part" ]'

echo "2. with the copy: the server is asked nothing"
: >"$work/log"
fetch "$k"
ok "exit 0 from the kept copy, sum right" '[ "$rc" = 0 ] && [ "$out" = "$k/zig-made-up.tar.xz" ] && grep -q "from the kept copy, sum right" "$work/err"'
ok "no request was made" '[ ! -s "$work/log" ]'

echo "3. the kept copy spoiled on purpose"
printf x >>"$k/zig-made-up.tar.xz"
fetch "$k"
ok "red: $(tail -1 "$work/err" | cut -c1-110)" '[ "$rc" = 1 ] && grep -q "RED: the kept copy .* has the sum" "$work/err" && [ -z "$out" ]'
ok "the spoiled copy is removed" '[ ! -e "$k/zig-made-up.tar.xz" ]'

echo "4. a line that stands still: red after the stated time, and the next run goes on from the part"
k=$work/kept4 && mkdir "$k" && : >"$work/log" && echo stall >"$work/mode"
fetch "$k" 45
ok "red after 45 s: $(tail -1 "$work/err" | cut -c1-150)" '[ "$rc" = 1 ] && grep -q "RED: waited 45 s for $url and have [1-9][0-9]* bytes of it" "$work/err"'
ok "the part is kept" '[ -s "$k/zig-made-up.tar.xz.part" ]'
ok "meanwhile it said how much had come: $(grep -m1 'have come' "$work/err")" 'grep -q "fetch-kept: [1-9][0-9]* bytes of zig-made-up.tar.xz have come, [0-9]* s of 45" "$work/err"'
: >"$work/log" && echo whole >"$work/mode"
fetch "$k"
ok "the next run begins at the part's end ($(head -1 "$work/log")), not at 0, and ends right" '[ "$rc" = 0 ] && [ "$(head -1 "$work/log")" -gt 0 ] && [ "$(sha256sum "$out" | cut -d" " -f1)" = "$sha" ]'

echo "5. the source gives another file"
k=$work/kept5 && mkdir "$k" && echo other >"$work/mode"
fetch "$k"
ok "red: $(tail -1 "$work/err" | cut -c1-110)" '[ "$rc" = 1 ] && grep -q "RED: .* gave a file with the sum" "$work/err"'
ok "nothing is kept" '[ -z "$(ls "$k")" ]'

echo "6. a fetch that ends at once does not wait for its watcher (which sleeps 10 s here)"
k=$work/kept6 && mkdir "$k" && : >"$work/log" && echo whole >"$work/mode"
took=$(date +%s)
fetch "$k"
took=$(($(date +%s) - took))
ok "it fetched (a request from byte $(head -1 "$work/log")), the sum is right" '[ "$rc" = 0 ] && [ "$(head -1 "$work/log")" = 0 ] && grep -q "fetched in 1 tries" "$work/err"'
ok "and ended in $took s, not after the watcher's sleep" '[ "$took" -le 4 ]'

echo
if [ "$failed" = 0 ]; then echo "test-fetch-kept: ok"; else echo "test-fetch-kept: FAIL"; fi
exit "$failed"
