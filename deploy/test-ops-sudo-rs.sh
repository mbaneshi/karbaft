#!/usr/bin/env bash
# shellcheck disable=SC1091,SC2012,SC2016 # container-only paths; literal commands for su -c
# Evidence for deploy/SUDOERS-PROPOSAL.md: the real karbaft-ops and the
# proposed sudoers files under sudo-rs, in a disposable Ubuntu 26.04
# container (sudo-rs and systemd from apt, as on the host). Needs Docker;
# not run in CI. Touches no host. Run: bash deploy/test-ops-sudo-rs.sh
set -euo pipefail
if [[ ${1:-} != --inside ]]; then
	here=$(CDPATH='' cd -- "$(dirname "$0")" && pwd)
	printf 'FROM ubuntu:26.04\nRUN apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq sudo-rs systemd rsyslog bsdutils util-linux >/dev/null && apt-get clean\n' |
		docker build -q -t karbaft-ops-sudo-rs - >/dev/null
	exec docker run --rm -v "$here:/w:ro" karbaft-ops-sudo-rs bash /w/test-ops-sudo-rs.sh --inside
fi

# --- inside the container ---------------------------------------------------------
# Keep going past a refused command: each prints its own exit code.
set +e +o pipefail
# The proposed files, exactly as in deploy/SUDOERS-PROPOSAL.md.
new91() {
	cat <<'X'
# /etc/sudoers.d/91-bm-ops: what bm may run as root without a password.
# Only the fixed operations of karbaft-ops (deploy/karbaft-ops in the repo;
# deploy/SUDOERS-PROPOSAL.md). Everything else, ground-ctl, karb-ctl and
# journalctl included, needs bm's password.
Defaults!/usr/local/sbin/karbaft-ops env_reset
bm ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-ops
X
}
new80() {
	cat <<'X'
# /etc/sudoers.d/80-backup-pull: the off-host backup pull. "" = no arguments.
backup-pull ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-backup-send ""
X
}
echo "## image: $(. /etc/os-release; echo "$PRETTY_NAME") $(uname -m); $(sudo -V | head -1); systemd $(dpkg-query -W -f '${Version}' systemd); bash $(dpkg-query -W -f '${Version}' bash)"
chmod 0440 /etc/sudoers   # the image ships it 0644; a real host has 0440
rsyslogd 2>/dev/null; sleep 1
useradd -m -s /bin/bash -G sudo bm; echo 'bm:pw-123' | chpasswd
useradd -m -s /bin/sh backup-pull
install -o root -g root -m 0755 /w/karbaft-ops /usr/local/sbin/karbaft-ops
cat >/usr/local/sbin/karb-ctl <<'X'
#!/bin/bash
echo "karb-ctl $*"
if [ "$1" = backup ]; then sleep 3; d=/var/lib/private/karb-backups/$2; mkdir -p "$d"; f=$d/karb-$(date -u +%Y%m%dT%H%M%SZ).db; cp /var/lib/private/karb/$2/karb.db "$f"; echo "$f"; fi
X
printf '#!/bin/sh\necho "ground-ctl $*"\n' >/usr/local/sbin/ground-ctl
printf '#!/bin/sh\necho "backup-send args=[$*]"\n' >/usr/local/sbin/karbaft-backup-send
chmod 0755 /usr/local/sbin/*
# systemd is not PID 1 here: systemctl answers `show` from a stub.
mv /usr/bin/systemctl /usr/bin/systemctl.real
printf '#!/bin/sh\nprintf "ActiveState=active\\nMainPID=1\\nNRestarts=0\\nCPUUsageNSec=2000000000\\nActiveEnterTimestampMonotonic=1000000\\n"\n' >/usr/bin/systemctl; chmod 0755 /usr/bin/systemctl
install -d -m 0755 /etc/karb /usr/local/lib/karb/versions /usr/local/lib/karb/sites /usr/local/lib/karb/hub/versions /etc/systemd/system
printf 'karbaft karbaft.ir 8081\n' >/etc/karb/instances; chmod 0644 /etc/karb/instances
install -m 0600 /dev/null /etc/karb/karbaft.toml; install -d -m 0700 /etc/karb/karbaft.d
cp /w/karb.service /etc/systemd/system/karb@.service; cp /w/karb-backup@.service /w/karb-backup@.timer /w/karb-hub.service /etc/systemd/system/; chmod 0644 /etc/systemd/system/*
install -m 0755 /bin/true /usr/local/lib/karb/versions/karb-v0.12.0-f.min; ln -s /usr/local/lib/karb/versions/karb-v0.12.0-f.min /usr/local/lib/karb/sites/karbaft
install -m 0755 /bin/true /usr/local/lib/karb/hub/versions/karb-hub-v0.12.0; ln -s /usr/local/lib/karb/hub/versions/karb-hub-v0.12.0 /usr/local/lib/karb/hub/current
install -d -m 0700 /var/lib/private; install -d /var/lib/private/karb/karbaft /var/lib/private/karb-backups/karbaft
printf 'SQLite format 3' >/var/lib/private/karb/karbaft/karb.db

as() { local u=$1; shift; echo "\$ ($u) $*"; su -s /bin/bash "$u" -c "$*" </dev/null 2>&1 | sed 's/^/    /' | head -"${LINES_MAX:-4}"; echo "    rc=${PIPESTATUS[0]}"; }
echo "## BEFORE: the grants as they are"
printf 'bm ALL=(root) NOPASSWD: /usr/local/sbin/ground-ctl, /usr/bin/journalctl\n' >/etc/sudoers.d/91-bm-ops
printf 'backup-pull ALL=(root) NOPASSWD: /usr/local/sbin/karbaft-backup-send\n' >/etc/sudoers.d/80-backup-pull
chmod 0440 /etc/sudoers.d/*
as bm 'sudo -n journalctl -n 1 --no-pager'
as bm 'sudo -n /usr/local/sbin/ground-ctl exec karbaft -- wallet topup 1'
as backup-pull 'sudo -n /usr/local/sbin/karbaft-backup-send --any arg'
echo "## AFTER: the proposal"
cp -p /etc/sudoers.d/91-bm-ops /root/91-bm-ops.before-ops1; cp -p /etc/sudoers.d/80-backup-pull /root/80-backup-pull.before-ops1
new91 >/root/91-bm-ops.new; new80 >/root/80-backup-pull.new
visudo -c -f /root/91-bm-ops.new && visudo -c -f /root/80-backup-pull.new || exit 1
install -o root -g root -m 0440 /root/91-bm-ops.new /etc/sudoers.d/91-bm-ops
install -o root -g root -m 0440 /root/80-backup-pull.new /etc/sudoers.d/80-backup-pull
visudo -c
as bm 'sudo -l -n'
as bm 'sudo -n /usr/local/sbin/karbaft-ops status'
as bm 'sudo -n karbaft-ops hub-status'
LINES_MAX=6 as bm 'sudo -n /usr/local/sbin/karbaft-ops metrics'
as bm 'sudo -n /usr/local/sbin/karbaft-ops logs karb 5 warning'
as bm 'sudo -n /usr/local/sbin/karbaft-ops smoke v0.12.0'
as bm 'sudo -n /usr/local/sbin/karbaft-ops site-status'
as bm 'sudo -n /usr/local/sbin/karbaft-ops wallet-show'
as bm 'sudo -n /usr/local/sbin/karbaft-ops audit-verify'
echo "## backup: real flock, real df"
su bm -c 'sudo -n /usr/local/sbin/karbaft-ops backup' </dev/null >/tmp/b1 2>&1 & sleep 1
as bm 'sudo -n /usr/local/sbin/karbaft-ops backup'
wait; sed 's/^/    first: /' /tmp/b1
as bm 'sudo -n /usr/local/sbin/karbaft-ops backup'
ls -l /run/karbaft-ops-backup.lock | sed 's/^/    /'
echo "## refused"
as bm 'sudo -n /usr/local/sbin/karbaft-ops exec karbaft -- wallet topup 1'
as bm 'sudo -n /usr/local/sbin/karbaft-ops logs karb 99999'
as bm 'sudo -n /usr/local/sbin/karbaft-ops smoke "v1;id"'
as bm 'sudo -n SYSTEMCTL=/tmp/x /usr/local/sbin/karbaft-ops status'
as bm 'LD_PRELOAD=/tmp/x.so BASH_ENV=/tmp/e PATH=/tmp:$PATH sudo -n /usr/local/sbin/karbaft-ops status'
as bm 'sudo -n journalctl -n 1 --no-pager'
as bm 'sudo -n /usr/local/sbin/ground-ctl status'
as bm 'sudo -n /usr/local/sbin/karb-ctl status'
as bm 'sudo -n -s'
as backup-pull 'sudo -n /usr/local/sbin/karbaft-backup-send'
as backup-pull 'sudo -n /usr/local/sbin/karbaft-backup-send --any arg'
echo "## install check on a real root"
chmod g+w /usr/local; as bm 'sudo -n /usr/local/sbin/karbaft-ops status'; chmod g-w /usr/local
chown bm /usr/local/lib/karb/versions/karb-v0.12.0-f.min; as bm 'sudo -n /usr/local/sbin/karbaft-ops status'; chown root /usr/local/lib/karb/versions/karb-v0.12.0-f.min
ln -sfn /tmp /usr/local/lib/karb/sites/karbaft; as bm 'sudo -n /usr/local/sbin/karbaft-ops status'; ln -sfn /usr/local/lib/karb/versions/karb-v0.12.0-f.min /usr/local/lib/karb/sites/karbaft
echo "## audit trail (rsyslog)"
grep karbaft-ops /var/log/syslog | tail -6 | sed 's/^/    /'
echo "## credential cache (sudo-rs)"
cat >/home/bm/a.sh <<'X'
printf 'pw-123\n' | sudo -S -v 2>/dev/null && echo "A ($(tty)): authenticated"
sudo -n /usr/local/sbin/ground-ctl reuse-same-tty 2>&1
setsid sudo -n /usr/local/sbin/ground-ctl reuse-from-child-without-tty </dev/null 2>&1
X
printf 'echo "B ($(tty)):"; sudo -n /usr/local/sbin/ground-ctl reuse-from-another-session 2>&1\n' >/home/bm/b.sh
chmod 755 /home/bm/*.sh
su bm -c 'script -qec /home/bm/a.sh /dev/null' </dev/null 2>&1 | tr -d '\r\0' | sed 's/^/    /'
as bm 'sudo -n /usr/local/sbin/ground-ctl reuse-from-ssh-style-no-tty'
su bm -c 'script -qec /home/bm/b.sh /dev/null' </dev/null 2>&1 | tr -d '\r\0' | sed 's/^/    /'
echo "## revert"
install -o root -g root -m 0440 /root/91-bm-ops.before-ops1 /etc/sudoers.d/91-bm-ops
install -o root -g root -m 0440 /root/80-backup-pull.before-ops1 /etc/sudoers.d/80-backup-pull
visudo -c
as bm 'sudo -n /usr/local/sbin/ground-ctl status'
