#!/usr/bin/env bash
# Tests deploy/karb-provision in a temporary root, with a stand-in karb-ctl and systemctl. Touches no
# real unit, port, host or DNS. Run: bash deploy/test-provision.sh
# With KARB_BIN=/path/to/karb it also runs the real program for the migrate, pack and serve steps
# (the order that matters: a pack does not apply on a site that already has content).
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
prov=$root/deploy/karb-provision
T=$(mktemp -d)
# shellcheck disable=SC2329 # run by the trap below
cleanup() {
	# Stop any program the stand-in systemctl started (by the pid it wrote), then the folder.
	for f in "$T"/pid-*; do [[ -f $f ]] && kill "$(cat "$f")" 2>/dev/null || true; done
	rm -rf "$T"
}
trap cleanup EXIT

export KARB_ETC=$T/etc/karb KARB_LIB=$T/lib/karb KARB_STATE=$T/var/lib/private REQUIRE_ROOT=0 STUB=$T
export KARB_CTL=$T/bin/karb-ctl SYSTEMCTL=$T/bin/systemctl COUNTRIES_DIR=$root/countries
mkdir -p "$T/bin" "$T/cust" "$T/brand/icons" "$T/pack"
fail=0
ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; fail=1; }
check() { local name=$1; shift; if "$@"; then ok "$name"; else bad "$name"; fi; }

# --- the program: the real one when KARB_BIN is set, else a stand-in that keeps the same rules ---
if [[ -n ${KARB_BIN:-} ]]; then
	cp "$KARB_BIN" "$T/bin/karb"
	REAL=1
else
	REAL=0
	cat >"$T/bin/karb" <<'EOF'
#!/usr/bin/env bash
set -eu
cfg=''; for ((i = 1; i <= $#; i++)); do [[ ${!i} == --config ]] && { j=$((i + 1)); cfg=${!j}; }; done
data=''; [[ -z $cfg ]] || data=$(sed -n 's/^data_dir = "\(.*\)"/\1/p' "$cfg")
# Like the real program (unknown keys are refused): an old program does not start on this key.
if [[ -n $cfg ]] && grep -q '^dashboard_languages' "$cfg" && [[ ${KNOWS_LANGS:-0} != 1 ]]; then
	echo "unknown field dashboard_languages" >&2; exit 1
fi
# Like the real program: the currency key is known only to a newer program, and the FIRST command on
# a new database stores it (rial when the key is missing). STORE_CURRENCY lets a test make it lie.
if [[ -n $cfg ]] && grep -q '^currency' "$cfg" && [[ ${KNOWS_CURRENCY:-0} != 1 ]]; then
	echo "unknown field currency" >&2; exit 1
fi
newdb() { # newdb DIR: make the database with the stored currency, only when it is new
	[[ -f $1/karb.db ]] && return 0
	mkdir -p "$1"
	local code; code=$(sed -n 's/^currency = "\(.*\)"/\1/p' "$cfg"); code=${STORE_CURRENCY:-${code:-IRR}}
	sqlite3 "$1/karb.db" "CREATE TABLE settings (\"group\" TEXT, value TEXT); INSERT INTO settings VALUES ('currency', '{\"code\":\"$code\"}');"
}
case $1 in
--version) echo "karb 0.0.0-test" ;;
migrate) if [[ -n $data ]]; then newdb "$data"; fi; echo "migrations applied in $data" ;;
pack) # a pack does not apply on a site that already has content
	[[ ! -e $data/seeded ]] || { echo "the site already has content" >&2; exit 1; }
	: >"$data/packed"; echo "+ page home" ;;
serve) newdb "$data"; : >"$data/seeded" ;;
esac
EOF
fi
chmod +x "$T/bin/karb"

# --- stand-in karb-ctl and systemctl: they run the program the way the host would ---
cat >"$T/bin/karb-ctl" <<'EOF'
#!/usr/bin/env bash
set -eu
echo "karb-ctl $*" >>"$STUB/log"
site=${2:-}
cfg=$KARB_ETC/$site.toml
# What systemd does: the data folder lives under the state directory.
runcfg() {
	local d=$KARB_STATE/karb/$site port; port=$(sed -n 's/^bind = ".*:\([0-9]*\)"/\1/p' "$cfg")
	sed "s|^data_dir = .*|data_dir = \"$d\"|; s|^bind = .*|bind = \"127.0.0.1:$port\"|" "$cfg" >"$STUB/run-$site.toml"
}
case $1 in
provision)
	# The config must be there, with lane and country, BEFORE the first start.
	grep -q '^lane = "foreign"' "$cfg" && grep -q '^country = "' "$cfg" || { echo "config missing at provision" >&2; exit 1; }
	echo "provision-saw-config $site" >>"$STUB/log"
	mkdir -p "$KARB_LIB/sites" "$KARB_STATE/karb/$site"; ln -s "$3" "$KARB_LIB/sites/$site"
	"$SYSTEMCTL" start "karb@$site.service" ;;
exec) runcfg; shift 3; args=(); for a in "$@"; do [[ $a == "$cfg" ]] && a=$STUB/run-$site.toml; args+=("$a"); done
	"$KARB_LIB/sites/$site" "${args[@]}" ;;
pack-apply) runcfg; "$KARB_LIB/sites/$site" pack apply --config "$STUB/run-$site.toml" --pack "$3" ;;
smoke)
	# One look, no waiting, like karb-ctl smoke: a start that has not finished fails it.
	if [[ ${REAL:-0} == 1 ]]; then
		port=$(sed -n 's/^bind = ".*:\([0-9]*\)"/\1/p' "$cfg")
		[[ $(curl -s -o /dev/null -m 3 -w '%{http_code}' "http://127.0.0.1:$port/readyz") == 200 ]]
	else [[ -f $STUB/ready-$site ]]; fi ;;
esac
EOF
cat >"$T/bin/systemctl" <<'EOF'
#!/usr/bin/env bash
set -eu
echo "systemctl $*" >>"$STUB/log"
unit=${2:-}; s=${unit#karb@}; s=${s%.service}
case $1 in
start) cfg=$KARB_ETC/$s.toml; d=$KARB_STATE/karb/$s
	port=$(sed -n 's/^bind = ".*:\([0-9]*\)"/\1/p' "$cfg")
	sed "s|^data_dir = .*|data_dir = \"$d\"|" "$cfg" >"$STUB/run-$s.toml"
	if [[ ${REAL:-0} == 1 ]]; then
		"$KARB_LIB/sites/$s" serve --config "$STUB/run-$s.toml" >"$STUB/serve-$s.log" 2>&1 &
		echo $! >"$STUB/pid-$s"
	else
		"$KARB_LIB/sites/$s" serve --config "$STUB/run-$s.toml"
		# Like the unit (Type=simple): start returns at once and the site listens a moment later.
		rm -f "$STUB/ready-$s"
		if [[ ! -f $STUB/never-ready ]]; then ( sleep "${START_DELAY:-1}"; : >"$STUB/ready-$s" ) >/dev/null 2>&1 & fi
	fi
	: >"$STUB/running-$s" ;;
stop) [[ ! -f $STUB/pid-$s ]] || { kill "$(cat "$STUB/pid-$s")" 2>/dev/null || true; rm -f "$STUB/pid-$s"; sleep 0.5; }
	rm -f "$STUB/running-$s" ;;
esac
EOF
# A stand-in curl for the script's readiness wait: 200 once the stand-in site is ready.
cat >"$T/bin/curl" <<'EOF'
#!/usr/bin/env bash
port=$(grep -o ':[0-9]*/readyz' <<<"$*" | tr -d ':/readyz')
site=$(awk -v p="$port" '$3 == p { print $1 }' "$KARB_ETC/instances" 2>/dev/null)
if [[ -n $site && -f $STUB/ready-$site ]]; then printf 200; else printf 000; fi
EOF
chmod +x "$T/bin/karb-ctl" "$T/bin/systemctl" "$T/bin/curl"
export REAL READY_TIMEOUT=${READY_TIMEOUT:-40} READY_INTERVAL=0.2
if ((REAL)); then unset CURL; else export CURL=$T/bin/curl; fi

# --- a customer, a brand folder and a starter pack (all invented) ---
printf 'name = "Exemplo"\nlink = "https://example.pt"\n' >"$T/brand/brand.toml"
printf '<svg xmlns="http://www.w3.org/2000/svg"/>' >"$T/brand/favicon.svg"
# A real 192 by 192 PNG, made here: the program checks that an icon is the picture its name says.
python3 - "$T/brand/icons/icon-192.png" <<'PY'
import struct, sys, zlib
def chunk(t, d): return struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
w = h = 192
raw = b''.join(b'\x00' + b'\x00\x69\x6d' * w for _ in range(h))
png = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b'')
open(sys.argv[1], 'wb').write(png)
PY
if ((REAL)); then
	cp -R "$root/showcases/showcase-portuguese/." "$T/pack/"
else
	printf '{"id":"test"}' >"$T/pack/pack.json"
fi
chmod 600 "$T/pack/pack.json"   # the site's own user must still be able to read the installed copy
PORT=18733
cust() { cat >"$T/cust/$1.toml" <<EOF
site = "$1"
host = "$1.example.pt"
port = $2
brand_dir = "$T/brand"
pack_dir = "$T/pack"
EOF
}
cust clinica-exemplo "$PORT"
# The stand-in knows the currency key; a real program from before the money change does not, so for it
# the ordinary runs go on in rial on purpose (--accept-rial), and the refusal is tested below.
if ((REAL)); then ACCEPT=(--accept-rial); else export KNOWS_CURRENCY=1; ACCEPT=(); fi
run() { bash "$prov" --country PT --customer "$T/cust/$1.toml" --binary "$T/bin/karb" ${ACCEPT[@]+"${ACCEPT[@]}"} "${@:2}"; }

# 1 a dry run changes nothing
out=$(run clinica-exemplo --dry-run 2>&1) || bad "the dry run runs"
check "dry run says what it would do" grep -q "would: karb-ctl provision clinica-exemplo" <<<"$out"
check "dry run ends by saying nothing was changed" grep -q "nothing was changed" <<<"$out"
check "dry run creates nothing" test -z "$(find "$T/etc" "$T/lib" "$T/var" -type f 2>/dev/null)"

# 2 the first real run
out=$(run clinica-exemplo 2>&1) || { echo "$out"; bad "the first run succeeds"; }
check "the config has lane, country and timezone from the profile" bash -c "grep -q '^lane = \"foreign\"' '$KARB_ETC/clinica-exemplo.toml' && grep -q '^country = \"PT\"' '$KARB_ETC/clinica-exemplo.toml' && grep -q '^timezone = \"Europe/Lisbon\"' '$KARB_ETC/clinica-exemplo.toml'"
check "the config is private (0600)" bash -c "[[ \$(stat -c %a '$KARB_ETC/clinica-exemplo.toml' 2>/dev/null || stat -f %Lp '$KARB_ETC/clinica-exemplo.toml') == 600 ]]"
check "the config was there before the first start" grep -q "provision-saw-config clinica-exemplo" "$T/log"
check "the site is listed" grep -qx "clinica-exemplo clinica-exemplo.example.pt $PORT" "$KARB_ETC/instances"
check "the first data folder was set aside, not deleted" bash -c "ls -d '$KARB_STATE'/karb/clinica-exemplo.fresh-* >/dev/null"
check "the brand folder is in the data folder" test -f "$KARB_STATE/karb/clinica-exemplo/brand/brand.toml"
check "the brand icon is in the data folder" test -f "$KARB_STATE/karb/clinica-exemplo/brand/icons/icon-192.png"
if ((REAL)); then
	check "the real pack made a Portuguese home page" bash -c "curl -s http://127.0.0.1:$PORT/ | grep -q 'lang=\"pt\"'"
else
	check "the pack was applied on the empty database" test -f "$KARB_STATE/karb/clinica-exemplo/packed"
fi
check "the web-server block is staged" grep -q "reverse_proxy 127.0.0.1:$PORT" "$KARB_ETC/provision/clinica-exemplo.caddy"
check "the block says noindex" grep -q "noindex" "$KARB_ETC/provision/clinica-exemplo.caddy"
check "it never ran a web server or DNS command" bash -c "! grep -Eqi 'caddy|dig |cloudflare|nsupdate' '$T/log'"
check "it printed the owner command and the DNS reminder" bash -c "grep -q 'create-owner --setup-link' <<<\"\$1\" && grep -q 'A record for clinica-exemplo.example.pt' <<<\"\$1\"" _ "$out"
check "the printed output has no password, key or token word" bash -c "! grep -Eqi 'password *=|secret|token *=|api[_-]?key' <<<\"\$1\"" _ "$out"

# 3 a second run changes nothing
calls=$(grep -c '^karb-ctl provision' "$T/log")
out=$(run clinica-exemplo 2>&1) || { echo "$out"; bad "the second run succeeds"; }
check "the second run says there is nothing to change" grep -q "nothing to change" <<<"$out"
check "the second run provisions nothing again" test "$(grep -c '^karb-ctl provision' "$T/log")" = "$calls"
check "the second run leaves one data folder set aside" test "$(find "$KARB_STATE/karb" -maxdepth 1 -name 'clinica-exemplo.fresh-*' | wc -l | tr -d ' ')" = 1

# 4 refusals
cust other 18734; sed -i.bak 's/^host = .*/host = "clinica-exemplo.example.pt"/;s/^site = .*/site = "clinica-exemplo"/' "$T/cust/other.toml"
sed -i.bak 's/^host = .*/host = "different.example.pt"/' "$T/cust/other.toml"
set +e; run other >/dev/null 2>&1; rc=$?; set -e
check "a listed site with another host is refused (3)" test "$rc" = 3
printf 'lane = "foreign"\ncountry = "ES"\n' >"$KARB_ETC/clash.toml"; cust clash 18735
set +e; run clash >/dev/null 2>&1; rc=$?; set -e
check "a config with another country is refused (3)" test "$rc" = 3
cust badkey 18736; echo 'password = "x"' >>"$T/cust/badkey.toml"
set +e; run badkey >/dev/null 2>&1; rc=$?; set -e
check "an unknown key in the customer file is refused (2)" test "$rc" = 2
cust nobrand 18737; sed -i.bak "s|^brand_dir = .*|brand_dir = \"$T/cust\"|" "$T/cust/nobrand.toml"
set +e; run nobrand >/dev/null 2>&1; rc=$?; set -e
check "a brand folder without brand.toml is refused (2)" test "$rc" = 2
set +e; bash "$prov" --country XX --customer "$T/cust/clinica-exemplo.toml" --binary "$T/bin/karb" >/dev/null 2>&1; rc=$?; set -e
check "a country with no profile is refused (2)" test "$rc" = 2
mkdir -p "$KARB_LIB/sites"; ln -s "$T/bin/karb" "$KARB_LIB/sites/halfway"; cust halfway 18738
set +e; run halfway >/dev/null 2>&1; rc=$?; set -e
check "a site that exists without a finished run is not touched (4)" test "$rc" = 4

# 4a the pack files are readable by the site's user, whatever their mode in the source
pm=$(stat -c %a "$KARB_LIB/packs/clinica-exemplo/pack.json" 2>/dev/null || stat -f %Lp "$KARB_LIB/packs/clinica-exemplo/pack.json")
check "a 0600 pack file is readable by others once installed (mode $pm)" bash -c "[[ '$pm' =~ [4-7]\$ ]]"

# 4b the currency: fixed by the first command on a new database, so the script asks the program first
# (the profile says EUR). Four cases, then a lie caught.
cur_in() { sed -n 's/^currency = "\(.*\)"/\1/p' "$1"; }
db_cur() { sqlite3 -readonly "$KARB_STATE/karb/$1/karb.db" "SELECT value FROM settings WHERE \"group\"='currency'" 2>/dev/null | sed -n 's/.*"code":"\([A-Z]*\)".*/\1/p'; }
if ((!REAL)); then
	check "a: a program that accepts EUR gets the key in the config" test "$(cur_in "$KARB_ETC/clinica-exemplo.toml")" = EUR
	check "a: and the site stored EUR (read back)" test "$(db_cur clinica-exemplo)" = EUR
	check "a: the output says so" grep -q "knows currency EUR" <<<"$out"
	check "a: and that it was read back" grep -q "currency read back from the database: EUR" <<<"$out"
fi
cust cur-b 18750
set +e; out=$(KNOWS_CURRENCY=0 bash "$prov" --country PT --customer "$T/cust/cur-b.toml" --binary "$T/bin/karb" 2>&1); rc=$?; set -e
check "b: a program that cannot make EUR stops before anything is made (6)" test "$rc" = 6
check "b: with the plain sentence" grep -q "this program cannot make a EUR site, and a site made now would stay rial" <<<"$out"
check "b: nothing was written for it" bash -c "[[ ! -e '$KARB_ETC/cur-b.toml' ]] && ! grep -q '^cur-b ' '$KARB_ETC/instances'"
cust cur-c 18751
set +e; out=$(KNOWS_CURRENCY=0 bash "$prov" --country PT --customer "$T/cust/cur-c.toml" --binary "$T/bin/karb" --accept-rial 2>&1); rc=$?; set -e
check "c: with --accept-rial it goes on (0)" test "$rc" = 0
check "c: it says the site stays rial for ever" grep -q "count in rial for ever" <<<"$out"
check "c: no currency key is written" bash -c "! grep -q '^currency' '$KARB_ETC/cur-c.toml'"
if ((!REAL)); then check "c: the site stored rial (read back)" test "$(db_cur cur-c)" = IRR; fi
# d: a rial profile never gets the key, even from a program that knows it
mkdir -p "$T/countries/PT"
sed 's/^currency = .*/currency = "IRR"/' "$root/countries/PT/profile.toml" >"$T/countries/PT/profile.toml"
cust cur-d 18752
out=$(KNOWS_CURRENCY=1 bash "$prov" --country PT --countries-dir "$T/countries" --customer "$T/cust/cur-d.toml" --binary "$T/bin/karb" 2>&1) || { echo "$out"; bad "d: a rial profile is made"; }
check "d: a rial profile never gets the currency key" bash -c "! grep -q '^currency' '$KARB_ETC/cur-d.toml'"
if ((!REAL)); then check "d: and the site stored rial (read back)" test "$(db_cur cur-d)" = IRR; fi
# e: if the site stored something else than the profile says, that is an error (7)
if ((!REAL)); then
	cust cur-e 18753
	set +e; out=$(KNOWS_CURRENCY=1 STORE_CURRENCY=IRR bash "$prov" --country PT --customer "$T/cust/cur-e.toml" --binary "$T/bin/karb" 2>&1); rc=$?; set -e
	check "e: a difference between the stored currency and the profile is an error (7)" test "$rc" = 7
	check "e: and it says the site must be made again" grep -q "make the site again" <<<"$out"
	check "e: and no done mark was written" test ! -f "$KARB_ETC/provision/cur-e.done"
fi

# 4c the start returns at once and the site is ready a moment later: the script waits for it
# (the stand-in waits one second; smoke looks once, like karb-ctl smoke)
check "a slow first start is waited for: the first run finished and wrote its done mark" test -f "$KARB_ETC/provision/clinica-exemplo.done"
if ((!REAL)); then
	cust slow 18744
	touch "$T/never-ready"
	set +e; out=$(READY_TIMEOUT=5 READY_INTERVAL=0.1 run slow 2>&1); rc=$?; set -e
	rm -f "$T/never-ready"
	check "a site that never becomes ready stops the run (5)" test "$rc" = 5
	check "and says so" grep -q "did not become ready" <<<"$out"
	check "and writes no done mark" test ! -f "$KARB_ETC/provision/slow.done"
fi

# 4d paths with quotes, spaces and command text are only ever arguments, never code
brand_odd="$T/o'brien; touch $T/pwned-brand"
pack_odd="$T/pa ck \$(touch $T/pwned-pack)"
mkdir -p "$brand_odd" "$pack_odd"
cp -R "$T/brand/." "$brand_odd/"; cp -R "$T/pack/." "$pack_odd/"
cat >"$T/cust/quotes.toml" <<EOF
site = "quotes"
host = "quotes.example.pt"
port = 18742
brand_dir = "$brand_odd"
pack_dir = "$pack_odd"
EOF
out=$(run quotes 2>&1) || { echo "$out"; bad "a site with odd paths is made"; }
check "the brand folder with an apostrophe in its path was placed" test -f "$KARB_STATE/karb/quotes/brand/brand.toml"
check "no command hidden in a path ran" bash -c "[[ ! -e '$T/pwned-brand' && ! -e '$T/pwned-pack' ]]"
printf 'site = "ctl"\nhost = "ctl.example.pt"\nport = 18747\nbrand_dir = "%s/bad\001path"\n' "$T" >"$T/cust/ctl.toml"
set +e; run ctl >/dev/null 2>&1; rc=$?; set -e
check "a path with a control character is refused (2)" test "$rc" = 2

# 4e the port: free on the host, and in karb-ctl's range
python3 -c 'import socket,time; s=socket.socket(); s.bind(("127.0.0.1",18745)); s.listen(); time.sleep(40)' &
LISTENER=$!
sleep 0.7
cust busy 18745
set +e; run busy >/dev/null 2>&1; rc=$?; set -e
kill "$LISTENER" 2>/dev/null || true
check "a port something already listens on is refused (3)" test "$rc" = 3
check "and nothing was written for it" bash -c "[[ ! -e '$KARB_ETC/busy.toml' ]]"
for p in 80 70000; do
	cust badport "$p"
	set +e; run badport >/dev/null 2>&1; rc=$?; set -e
	check "port $p is refused (2)" test "$rc" = 2
done

# 4f the site name: 26 characters at most (the unit's user is karb-<site>)
long27=$(printf 'a%.0s' $(seq 1 27)); long26=$(printf 'a%.0s' $(seq 1 26))
cust "$long27" 18748
set +e; run "$long27" >/dev/null 2>&1; rc=$?; set -e
check "a 27-character site name is refused (2)" test "$rc" = 2
cust "$long26" 18749
out=$(run "$long26" 2>&1) || { echo "$out"; bad "a 26-character site name is made"; }
check "a 26-character site name is accepted" test -f "$KARB_ETC/$long26.toml"

# 5 the dashboard languages key is written only when the program knows it
probe=$(mktemp -d)
printf 'data_dir = "%s/d"\nbind = "127.0.0.1:0"\nbase_url = "http://probe.invalid/"\ndashboard_languages = ["pt", "en"]\n' "$probe" >"$probe/c.toml"
if "$T/bin/karb" migrate --config "$probe/c.toml" >/dev/null 2>&1; then knows=1; else knows=0; fi
rm -rf "$probe"
cust langs-a 18740
out=$(run langs-a 2>&1) || { echo "$out"; bad "a site on a program is made"; }
if ((knows)); then
	check "this program knows the key: it is written" grep -q '^dashboard_languages = \["pt", "en"\]' "$KARB_ETC/langs-a.toml"
else
	check "this program does not know the key: it is not written" bash -c "! grep -q dashboard_languages '$KARB_ETC/langs-a.toml'"
	check "the output says why" grep -q "does not know dashboard_languages yet" <<<"$out"
fi
if ((!REAL)); then
	cust langs-b 18741
	out=$(KNOWS_LANGS=1 run langs-b 2>&1) || { echo "$out"; bad "a site on a newer program is made"; }
	check "a program that knows the key gets it in the config" grep -q '^dashboard_languages = \["pt", "en"\]' "$KARB_ETC/langs-b.toml"
	check "and it says so" grep -q "knows dashboard_languages" <<<"$out"
	check "the config of a site on an old program starts (no unknown key in it)" bash -c "! grep -q dashboard_languages '$KARB_ETC/langs-a.toml'"
fi

# 5 no real secret ever appears in what the repository holds
check "the profile holds no key, password or company detail (outside comments)" bash -c "! grep -v '^[[:space:]]*#' '$root/countries/PT/profile.toml' | grep -Eqi 'password|secret|token|nipc *= *\"[0-9]|@'"

if ((REAL)); then echo "(the real program was used for migrate, pack and serve)"; else echo "(stand-in program; set KARB_BIN to use the real one)"; fi
exit "$fail"
