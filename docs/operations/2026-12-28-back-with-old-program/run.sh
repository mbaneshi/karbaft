#!/usr/bin/env bash
# usage: RB=folder run.sh NAME: a throwaway host with the tools of the karbaft.ir host
set -euo pipefail
S=${RB:?the folder with bin/ drive/ host/, see the document} n=$1
docker rm -f $n >/dev/null 2>&1 || true
docker run -d --name $n --privileged --network none --cgroupns=private --tmpfs /run --tmpfs /run/lock -v /sys/fs/cgroup:/sys/fs/cgroup:rw karb-host-rehearsal >/dev/null
sleep 8
docker cp $S/bin $n:/opt/bin; docker cp $S/drive $n:/opt/drive; docker cp $S/host/deploy $n:/opt/deploy; docker cp $S/host/ops $n:/opt/ops; docker cp $S/host/packs $n:/opt/packs
docker exec $n bash -c 'set -e; mount --make-rshared / ; mount --make-rshared /run; ip link set lo up; chmod -R a+rX /opt; chown -R root:root /opt
install -m 0755 /opt/deploy/karb-ctl /usr/local/sbin/karb-ctl; install -m 0755 /opt/ops/karbaft-ops /usr/local/sbin/karbaft-ops
mkdir -p /etc/karb /usr/local/lib/karb/units /usr/local/lib/karb/versions /usr/local/lib/karb/hub/versions; chmod 755 /etc/karb
install -m 0644 /opt/deploy/karb.service /usr/local/lib/karb/units/karb@.service
install -m 0644 /opt/deploy/karb-backup@.service /opt/deploy/karb-backup@.timer /usr/local/lib/karb/units/
echo "karbaft karbaft.rehearsal.test 8100" >/etc/karb/instances
chmod 644 /etc/karb/instances; chmod -R go-w /etc/karb /usr/local/lib/karb /usr/local/sbin /etc/systemd/system
useradd -m bm
install -d -m 700 /etc/bale-hub
printf "db_path = \"/var/lib/karb-hub/hub.db\"\nbale_token_file = \"/run/credentials/karb-hub.service/bale_token\"\nbale_api_base = \"http://127.0.0.1:9/\"\n[[sites]]\nid = \"karbaft\"\nbase_url = \"http://127.0.0.1:8100\"\n" >/etc/bale-hub/hub.toml
echo "123456:invented-token-for-a-test" >/etc/bale-hub/bale.token; chmod 600 /etc/bale-hub/*
install -m 0755 /opt/bin/karb-hub-old /usr/local/lib/karb/hub/versions/karb-hub-v0.18.35
ln -s /usr/local/lib/karb/hub/versions/karb-hub-v0.18.35 /usr/local/lib/karb/hub/current
install -m 0644 /opt/deploy/karb-hub.service /etc/systemd/system/karb-hub.service
systemctl daemon-reload; systemctl enable --now karb-hub 2>&1; sleep 3; echo hub: $(systemctl is-active karb-hub)'
