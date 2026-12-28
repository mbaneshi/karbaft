#!/usr/bin/env bash
# Exercises deploy/karb-offsite in a temporary root with a stub curl and a
# throw-away OpenPGP key: every upload decrypts back to the exact backup,
# tokens never reach curl's command line, Telegram only goes through its
# proxy, stale backups and refused uploads fail. Needs gpg, zstd and jq.
# Run: bash deploy/test-offsite.sh
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
off=$root/deploy/karb-offsite
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT

export KARB_ETC=$T/etc BACKUP_ROOT=$T/backups KARB_STATE_DIR=$T/state
export CURL=$T/bin/curl HOSTNAME_SHOWN=testhost STUB=$T
mkdir -p "$T/bin" "$KARB_ETC" "$T/sent" "$BACKUP_ROOT/alpha" "$BACKUP_ROOT/beta"

# Stub curl: logs its argv and the URL it got on stdin (--config -), keeps
# a copy of any uploaded document, answers $STUB/reply (default ok).
cat >"$T/bin/curl" <<'EOF'
#!/usr/bin/env bash
url=$(sed -n 's/^url = "\(.*\)"$/\1/p')
printf '%s\n' "ARGV $*" "URL $url" >>"$STUB/curl.log"
prev=''
for a in "$@"; do
	[[ $prev == -F && $a == document=@* ]] && cp "${a#document=@}" "$STUB/sent/"
	prev=$a
done
if [[ -f $STUB/reply-tg && $url == *telegram* ]]; then cat "$STUB/reply-tg"
elif [[ -f $STUB/reply ]]; then cat "$STUB/reply"; else echo '{"ok":true,"result":{}}'; fi
EOF
chmod 755 "$T/bin/curl"

# A throw-away keypair: the public half is what the host gets.
export GNUPGHOME=$T/operator-gnupg
mkdir -m 700 "$GNUPGHOME"
gpg --batch --quiet --passphrase '' --quick-gen-key 'offsite test <test@example.invalid>' default default never 2>/dev/null
gpg --batch --quiet --armor --export >"$KARB_ETC/offsite.pub.asc"

printf '# site host port\nalpha alpha.example 18081\nbeta beta.example 18082\n' >"$KARB_ETC/instances"
printf 'BALE_BOT_TOKEN=bale-SECRET-123\nBALE_CHAT_ID=-1001\n' >"$KARB_ETC/offsite.env"
head -c 5000 /dev/urandom >"$BACKUP_ROOT/alpha/karb-20261211T033000Z.db"
head -c 3000 /dev/urandom >"$BACKUP_ROOT/beta/karb-20261211T033100Z.db"
head -c 100 /dev/urandom >"$BACKUP_ROOT/alpha/karb-20261210T033000Z.db"
touch -d '30 hours ago' "$BACKUP_ROOT/alpha/karb-20261210T033000Z.db"
# The files archive beside a database copy stays on the host.
head -c 200 /dev/urandom >"$BACKUP_ROOT/alpha/karb-20261211T033000Z.files.tar"

fail() { echo "FAIL: $*" >&2; exit 1; }
ok() { echo "ok - $*"; }

# 1. Every listed site goes to Bale; each copy decrypts to the newest backup.
"$off" >"$T/out" 2>&1 || { cat "$T/out"; fail "plain run"; }
[[ $(grep -c '^URL .*/sendDocument$' "$T/curl.log") == 2 ]] || fail "expected 2 uploads"
grep -q '^URL https://tapi.bale.ai/botbale-SECRET-123/sendDocument$' "$T/curl.log" || fail "Bale URL"
for s in alpha:karb-20261211T033000Z beta:karb-20261211T033100Z; do
	site=${s%%:*} base=${s#*:}
	f=$T/sent/$site-$base.db.zst.gpg
	[[ -f $f ]] || fail "$site: no upload named $(basename "$f")"
	gpg --batch --quiet --decrypt "$f" 2>/dev/null | zstd -q -d -c >"$T/back.db"
	cmp -s "$T/back.db" "$BACKUP_ROOT/$site/$base.db" || fail "$site: decrypted copy differs"
	sum=$(sha256sum <"$T/back.db" | cut -d' ' -f1)
	grep -q "caption=karb backup · testhost · $site · $base.db · db sha256 $sum" "$T/curl.log" || fail "$site: caption"
done
ok "each site's newest backup is uploaded and decrypts to the exact bytes"

[[ $(find "$T/sent" -type f | wc -l) == 2 ]] || fail "more than the two databases were sent"
if grep -q 'files\.tar' "$T/curl.log"; then fail "a files archive was sent"; fi
ok "a files archive is never sent"

grep '^ARGV' "$T/curl.log" | grep -q SECRET && fail "token on curl's command line"
grep '^ARGV' "$T/curl.log" | grep -q -- "--noproxy \*" || fail "Bale not forced direct"
ok "tokens stay off the command line; Bale goes direct"

jq -e '.sites | length == 2 and .[0].site == "alpha"' "$KARB_STATE_DIR/offsite-status.json" >/dev/null || fail "status file"
ok "status file records the run"
[[ $(stat -c %a "$KARB_STATE_DIR/offsite-status.json") == 644 ]] || fail "status file mode $(stat -c %a "$KARB_STATE_DIR/offsite-status.json"), want 644"
[[ $(stat -c %a "$KARB_STATE_DIR") == 755 ]] || fail "state dir mode $(stat -c %a "$KARB_STATE_DIR"), want 755"
ok "status file is 0644 in a 0755 dir (readable by karb-agent) despite umask 077"

# 2. One named site only.
: >"$T/curl.log"
"$off" beta >/dev/null
[[ $(grep -c sendDocument "$T/curl.log") == 1 ]] || fail "single site"
ok "a named site sends only that site"

# 3. A stale backup fails loudly.
mkdir -p "$BACKUP_ROOT/gamma"
head -c 10 /dev/urandom >"$BACKUP_ROOT/gamma/karb-20261201T033000Z.db"
touch -d '40 hours ago' "$BACKUP_ROOT/gamma/karb-20261201T033000Z.db"
if "$off" gamma >"$T/out" 2>&1; then fail "stale backup accepted"; fi
grep -q 'did not run' "$T/out" || fail "stale message"
ok "a backup older than 26 h is refused"

# 4. A refused upload fails.
echo '{"ok":false,"error_code":403,"description":"bot is not a member"}' >"$T/reply"
if "$off" alpha >"$T/out" 2>&1; then fail "refused upload accepted"; fi
grep -q 'not a member' "$T/out" || fail "refusal reason"
rm "$T/reply"
ok "an upload the API refuses fails with its reason"

# 5. Telegram needs its proxy, and is only reached through it.
printf 'TG_BOT_TOKEN=tg-SECRET-9\nTG_CHAT_ID=-2002\n' >>"$KARB_ETC/offsite.env"
if "$off" alpha >"$T/out" 2>&1; then fail "Telegram without proxy accepted"; fi
grep -q 'TG_PROXY is not' "$T/out" || fail "proxy message"
echo 'TG_PROXY=socks5h://127.0.0.1:1080' >>"$KARB_ETC/offsite.env"
: >"$T/curl.log"
"$off" alpha >/dev/null
grep -q '^URL https://api.telegram.org/bottg-SECRET-9/sendDocument$' "$T/curl.log" || fail "Telegram URL"
grep '^ARGV' "$T/curl.log" | grep -q -- '--proxy socks5h://127.0.0.1:1080' || fail "Telegram not proxied"
ok "Telegram mirror requires and uses its proxy"

# 6. --alert posts a line to every target.
: >"$T/curl.log"
"$off" --alert "test failure" >/dev/null
[[ $(grep -c '^URL .*/sendMessage$' "$T/curl.log") == 2 ]] || fail "alert targets"
grep -q 'testhost: test failure' "$T/curl.log" || fail "alert text"
ok "--alert reaches every target"

# 7. The exit code says whether anyone has the line.
echo '{"ok":false,"description":"no"}' >"$T/reply-tg"
rc=0
"$off" --alert "half" >/dev/null 2>&1 || rc=$?
[[ $rc == 2 ]] || fail "one group of two took it: exit $rc, not 2"
echo '{"ok":false,"description":"no"}' >"$T/reply"
rc=0
"$off" --alert "none" >/dev/null 2>&1 || rc=$?
[[ $rc == 1 ]] || fail "no group took it: exit $rc, not 1"
rm "$T/reply" "$T/reply-tg"
ok "--alert exits 2 when only some groups took the line, 1 when none did"

# 8. --check asks each group and posts nothing.
: >"$T/curl.log"
"$off" --check >/dev/null || fail "--check"
[[ $(grep -c '^URL .*/getChat$' "$T/curl.log") == 2 ]] || fail "--check did not ask both groups"
if grep -q '/send' "$T/curl.log"; then fail "--check posted"; fi
ok "--check asks every target and posts nothing"

# 9. A caller can bound the wait and switch the repeat off.
: >"$T/curl.log"
ALERT_MAX_TIME=30 ALERT_RETRY=0 "$off" --alert x >/dev/null
grep '^ARGV' "$T/curl.log" | grep -q -- '-m 30 --retry 0 ' || fail "bounds not passed to curl"
ok "--alert takes a shorter wait and no repeat"

echo "all karb-offsite tests passed"
