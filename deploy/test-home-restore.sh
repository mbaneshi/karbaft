#!/usr/bin/env bash
# There and back with a real `karb`: site A's home repository, built again into
# an empty site of the same name by `karb-ctl home restore`, and the two
# exports compared. Only systemd is stood in for.
# Run: KARB_BIN=<built karb> bash deploy/test-home-restore.sh
# shellcheck disable=SC2016 # stubs expand their own variables
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
ctl=$root/deploy/karb-ctl
karb=${KARB_BIN:?set KARB_BIN to a built karb}
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT

export KARB_RUN=$T SYSTEMCTL=$T/bin/systemctl SYSTEMD_RUN=$T/bin/systemd-run REQUIRE_ROOT=0 STUB=$T
mkdir -p "$T/bin"
printf '#!/bin/sh\nexit 0\n' >"$T/bin/systemctl"
cat >"$T/bin/systemd-run" <<'E'
#!/usr/bin/env bash
creds=$(mktemp -d "$STUB/creds.XXXXXX")
while (($#)); do
	case $1 in
	-p) [[ $2 != LoadCredential=config:* ]] || cp "${2#LoadCredential=config:}" "$creds/config"; shift 2 ;;
	--*) shift ;;
	*) break ;;
	esac
done
CREDENTIALS_DIRECTORY=$creds exec "$@"
E
chmod +x "$T"/bin/*

fail() { echo "FAIL: $*" >&2; exit 1; }

# A host of its own with one provisioned, empty site.
host() {
	export KARB_ETC=$T/$1/etc KARB_LIB=$T/$1/lib KARB_STATE=$T/$1/state
	mkdir -p "$KARB_ETC" "$KARB_LIB/sites" "$KARB_STATE/karb/alpha"
	echo 'alpha alpha.example 18081' >"$KARB_ETC/instances"
	ln -sf "$karb" "$KARB_LIB/sites/alpha"
	printf 'data_dir = "%s"\nbind = "127.0.0.1:0"\nbase_url = "https://alpha.example/"\n' \
		"$KARB_STATE/karb/alpha" >"$KARB_ETC/alpha.toml"
	"$karb" migrate --config "$KARB_ETC/alpha.toml" >/dev/null 2>&1
}
export_to() { "$karb" home export --config "$KARB_ETC/alpha.toml" --dir "$1" >/dev/null 2>&1 || fail "export"; }

host a
"$karb" pack apply --config "$KARB_ETC/alpha.toml" --pack "$root/packs/dental-leads" >/dev/null 2>&1 || fail "pack"
bash "$ctl" home-commit alpha "$KARB_LIB/sites/alpha" "$KARB_ETC/alpha.toml" \
	"$KARB_STATE/karb/alpha" "$KARB_STATE/karb-home/alpha" "$KARB_STATE/karb-home-out/alpha"
git clone -q "$KARB_STATE/karb-home-out/alpha/head.bundle" -b main "$T/clone"
if out=$(bash "$ctl" home restore alpha "$T/clone" 2>&1); then fail "restored over the site itself"; fi
grep -qF 'already has content' <<<"$out" || fail "$out"

host b
out=$(bash "$ctl" home restore alpha "$T/clone" 2>&1) || fail "$out"
export_to "$T/back"
if bash "$ctl" home restore alpha "$T/clone" >/dev/null 2>&1; then fail "restored twice"; fi

# The one difference: HEAD.json is the event log's own position, which is this
# site's history, and MANIFEST.json holds HEAD.json's hash.
differs=$(diff -rq -x .git -x cell.json -x README.md "$T/clone" "$T/back" | sed 's/^Files .* and .*\/back\/\(.*\) differ$/\1/') || true
[[ $differs == $'HEAD.json\nMANIFEST.json' ]] || fail "differs: $differs"
[[ $(diff <(grep -v '"HEAD.json"' "$T/clone/MANIFEST.json") <(grep -v '"HEAD.json"' "$T/back/MANIFEST.json")) == '' ]] ||
	fail "the manifests differ in more than HEAD.json"
# What does not come back: the files of the pictures the pages name.
grep -rqE '/media/[0-9a-f-]+' "$T/back/records" || fail "the pack names no picture"
grep -qF 'picture(s) the pages name are not here' <<<"$out" || fail "the missing pictures are not said"
[[ -z $(find "$T/b/state/karb/alpha" -path '*media*' -type f) ]] || fail "pictures came back: say so in the notes"
echo "there and back: the same files, HEAD.json aside"
