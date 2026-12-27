#!/usr/bin/env bash
# Prepares a fresh throwaway machine for deploy/rehearsal: karb-ctl, the job runner and its layout.
set -euo pipefail
mount --make-rshared /
mount --make-rshared /run
ip link set lo up
cd /opt/karb
mkdir -p /etc/karb /usr/local/lib/karb/units /usr/local/lib/karb/versions
chmod 0755 /etc/karb
install -m 0755 deploy/karb-ctl deploy/karb-job-runner /usr/local/sbin/
install -m 0644 deploy/karb.service /usr/local/lib/karb/units/karb@.service
install -m 0644 deploy/karb-backup@.service deploy/karb-backup@.timer deploy/karb-recover@.service deploy/karb-home* /usr/local/lib/karb/units/
useradd -r -U -s /usr/sbin/nologin karb-agent
A=/var/lib/karb-agent S=/usr/local/share/karb
install -d -m 0755 $A $S $S/releases $S/versions $S/packs
install -d -m 0770 -g karb-agent $A/jobs $A/results
install -m 0755 /opt/karb-old $S/versions/karb-old
ln -s ../versions/karb-old $S/releases/new-sites
cp -R packs/. $S/packs/
chmod -R u=rwX,go=rX $S /opt/karb
: >/etc/karb/instances
cat >/etc/karb/ctl.env <<X
PAUSED_URL=http://127.0.0.1:18999
PROVISION_ZONE=rehearsal.test
PROVISION_PORT_MIN=8100
PROVISION_PORT_MAX=8199
PROVISION_MAX_SITES=5
PROVISION_MIN_FREE_MB=100
PROVISION_MAX_JOBS_PER_HOUR=20
PROVISION_MAX_JOBS_PER_DAY=40
SPOOL_MAX_FILES=8
PACKS_DIR=$S/packs
RELEASES_DIR=$S/releases
X
chmod 0644 /etc/karb/instances /etc/karb/ctl.env
