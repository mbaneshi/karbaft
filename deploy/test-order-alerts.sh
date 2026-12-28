#!/usr/bin/env bash
# An order names the owner's mobile. Is the owner of the finished site told there about requests?
# The real karb-order, karb-job-runner and karb; only karb-ctl's host work (systemd, proxy) is stood in for.
# It asks for the result alone, so the order, the runner or karb may be what sets it.
# Run: KARB_BIN=<built karb> bash deploy/test-order-alerts.sh        (as any user, invented data)
# shellcheck disable=SC2016 # the stand-ins expand their own variables
set -euo pipefail
umask 022
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
karb=$(realpath "${KARB_BIN:?set KARB_BIN to a built karb}")
T=$(cd "$(mktemp -d)" && pwd -P)
trap 'rm -rf "$T"' EXIT
R=$T/root A=$T/root/var/lib/karb-agent mobile=09120000007
mkdir -p "$R/usr/local/sbin" "$R/etc/karb" "$A/jobs" "$A/results" "$A/state" "$R/var/lib/private/karb" "$R/srv/versions" "$R/srv/releases" "$R/traefik"
chmod 0755 "$A"; chmod 0770 "$A/jobs" "$A/results"
cp -R "$root/packs" "$R/srv/packs"
install -m 0755 "$karb" "$R/srv/versions/karb-v0.0.0"
ln -s ../versions/karb-v0.0.0 "$R/srv/releases/new-sites"
: >"$R/etc/karb/instances"; echo www >"$R/etc/karb/reserved-sites"; echo stand-in >"$T/sms.key"
printf 'root:x:0:0::/root:/bin/sh\nkarb-agent:x:%s:%s::/:/usr/sbin/nologin\n' "$(id -u)" "$(id -g)" >"$R/etc/passwd"
printf '%s\n' PAUSED_URL=http://127.0.0.1:18999 PROVISION_ZONE=demo.test PROVISION_PORT_MIN=18700 PROVISION_PORT_MAX=18799 \
	PROVISION_MAX_SITES=20 PROVISION_MIN_FREE_MB=1 PROVISION_MAX_JOBS_PER_HOUR=50 PROVISION_MAX_JOBS_PER_DAY=100 \
	SPOOL_MAX_FILES=8 PACKS_DIR=/srv/packs RELEASES_DIR=/srv/releases >"$R/etc/karb/ctl.env"

# The runner with its two install constants changed, as test-job-runner.sh does.
sed -e "1s|.*|#!$BASH -p|" -e "s|^readonly R=''\$|readonly R='$R'|" -e "s|^readonly OPS_UID=0\$|readonly OPS_UID=$(id -u)|" \
	"$root/deploy/karb-job-runner" >"$R/usr/local/sbin/karb-job-runner"

# karb-ctl: the site's own commands reach the real karb; the host's do nothing. /etc/karb is this folder's.
cat >"$R/usr/local/sbin/karb-ctl" <<E2
#!$BASH
set -u
cfg=$R/etc/karb/\${2:-}.toml
case \$1 in
provision)
	printf 'data_dir = "%s"\nbind = "127.0.0.1:0"\nbase_url = "https://%s.demo.test/"\n[[sms]]\nprovider = "kavenegar"\nkey_file = "%s"\napi_base = "http://127.0.0.1:9/"\n' "$R/var/lib/private/karb/\$2" "\$2" "$T/sms.key" >"\$cfg"
	exec "$karb" migrate --config "\$cfg" ;;
pack-apply) exec "$karb" pack apply --config "\$cfg" --pack "\$3" --vars "\$4" ;;
exec) site=\$2; shift 3; exec "$karb" "\${@//\/etc\/karb\/\$site.toml/\$cfg}" ;;
esac
E2
chmod 0755 "$R"/usr/local/sbin/*
printf '#!/bin/sh\ncat >%s/sent\n' "$T" >"$T/sender"; chmod 700 "$T/sender"
cat >"$T/order.json" <<J
{"order": 1, "site": "alertsite", "trade": "salon", "features": ["appointments", "leads", "faq"],
 "business": {"business_name": "سالن آزمایشی", "city": "شهر نمونه", "mobile": "$mobile"}}
J
KARB_ETC=$R/etc/karb KARB_AGENT_BASE=$A KARB_RUNNER=$R/usr/local/sbin/karb-job-runner \
	python3 "$root/deploy/karb-order" "$T/order.json" --send "$T/sender" >"$T/out" 2>&1 || { cat "$T/out" >&2; echo "FAIL: the order itself" >&2; exit 2; }
grep -q "$mobile" "$T/sent" || { echo "FAIL: the setup link did not go to the mobile" >&2; exit 2; }
told=$(python3 - "$R/var/lib/private/karb/alertsite/karb.db" <<'P'
import json, sqlite3, sys
row = sqlite3.connect(f"file:{sys.argv[1]}?mode=ro", uri=True).execute("select value from settings where \"group\" = 'notify'").fetchone()
print((json.loads(row[0]) if row else {}).get("sms_phone") or "nobody")
P
)
[[ $told == "$mobile" ]] || { echo "FAIL: the order named $mobile; requests are told to: $told"; exit 1; }
echo "ok   requests are told to the order's mobile"
