#!/usr/bin/env bash
# The proof site's side-by-side page (UI primitives stage 5e, #670), local
# only, never CI. Builds the storefront package with the neutral overlay,
# starts four local `karb serve` processes (today's storefront, the
# storefront from data, houshkar.ir's pack version 1 and version 2), shoots
# every page of proof.json at 360 and 1280 px in light and dark, writes the
# review page and stops the servers it started. Everything it writes is
# under $TMPDIR/karb-proof/; nothing in the repository changes.
#
# Takes the e2e lock (~/.local/share/karbaft-ops/e2e.lock), because it
# starts servers on fixed ports (18501 to 18504). Needs python3 >= 3.11,
# bun, Google Chrome and a built dashboard (web/dashboard/build, embedded).
set -euo pipefail
here=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../.." && pwd)
out="${TMPDIR:-/tmp}/karb-proof"
lock="$HOME/.local/share/karbaft-ops/e2e.lock"
pids=()

until mkdir "$lock" 2>/dev/null; do sleep 20; done
cleanup() {
	for p in "${pids[@]}"; do kill "$p" 2>/dev/null || true; done
	rmdir "$lock" 2>/dev/null || true
}
trap cleanup EXIT

rm -rf "$out" && mkdir -p "$out/sites"
(cd "$root" && cargo build -p karb-server --locked)
karb="${CARGO_TARGET_DIR:-$root/target}/debug/karb"

# Today's storefront: the generic package plus the neutral overlay.
python3 "$root/themes/storefront/tools/build.py" --engine-themes "$root/themes/default" \
	--site "$root/crates/server/tests/fixtures/storefront-overlay" --out "$out/package"

# houshkar's two packs without the footer's trust seal, whose image would load from another host.
for v in 1 2; do
	src="$root/sites/houshkar.ir"; [ "$v" = 2 ] && src="$root/crates/server/tests/fixtures/proof/houshkar"
	mkdir -p "$out/houshkar-v$v"
	python3 - "$src/pack.json" "$out/houshkar-v$v/pack.json" <<'PY'
import json, sys
p = json.load(open(sys.argv[1]))
p["chrome"].pop("footer_enamad_id", None); p["chrome"].pop("footer_enamad_code", None)
json.dump(p, open(sys.argv[2], "w"), ensure_ascii=False)
PY
done

start() { # name port pack-dir [theme-active-dir]
	local dir="$out/sites/$1"
	mkdir -p "$dir/data"
	printf 'data_dir = "%s"\nbind = "127.0.0.1:%s"\nbase_url = "http://127.0.0.1:%s/"\n' "$dir/data" "$2" "$2" > "$dir/site.toml"
	"$karb" migrate --config "$dir/site.toml" > /dev/null
	if [ -n "${4:-}" ]; then mkdir -p "$dir/data/themes" && cp -R "$4" "$dir/data/themes/active"; fi
	"$karb" pack apply --config "$dir/site.toml" --pack "$3" > /dev/null
	"$karb" serve --config "$dir/site.toml" > "$dir/serve.log" 2>&1 &
	pids+=("$!")
	for _ in $(seq 1 100); do curl -fs "http://127.0.0.1:$2/" > /dev/null && return 0; sleep 0.2; done
	echo "server $1 did not start; see $dir/serve.log" >&2
	return 1
}
start storefront-today 18501 "$out/package/pack" "$out/package/active"
start storefront-data 18502 "$root/crates/server/tests/fixtures/proof/storefront"
start houshkar-v1 18503 "$out/houshkar-v1"
start houshkar-v2 18504 "$out/houshkar-v2"
[ -d "$out/sites/storefront-data/data/themes/active" ] && { echo "the data side has a theme package" >&2; exit 1; }

# The tool runs from a copy, so its dependencies never land in the repository.
cp -R "$here" "$out/tool" && rm -rf "$out/tool/node_modules"
(cd "$out/tool" && bun install --silent)
for mode in light dark; do
	(cd "$out/tool" && bun run pixel-check.ts --config proof.json --widths 360,1280 --mode "$mode" \
		--labels today,data --report-only --out "$out/shots")
done
(cd "$out/tool" && bun run side-by-side.ts --dir "$out/shots" --config proof.json)
echo "open $out/shots/index.html"
