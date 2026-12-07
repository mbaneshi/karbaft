#!/usr/bin/env bash
# deploy.sh cloud <site>   build + push the image, restart the container on the VM
# deploy.sh onprem <site>  build the static binary, copy it + the unit, restart ground@<site>
# Reads DEPLOY_HOST, PORT, IMAGE, ARCH from deploy/<site>.env (see site.env.example).
set -euo pipefail

usage() { echo "usage: $0 cloud|onprem <site>" >&2; exit 2; }
[[ $# -eq 2 ]] || usage
mode=$1 site=$2
[[ $site =~ ^[a-z0-9][a-z0-9-]*$ ]] || { echo "site must match [a-z0-9-]" >&2; exit 2; }

root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
envfile="$root/deploy/$site.env"
[[ -f $envfile ]] || { echo "missing $envfile (copy deploy/site.env.example)" >&2; exit 1; }
# shellcheck disable=SC1090
source "$envfile"
: "${DEPLOY_HOST:?set DEPLOY_HOST in $envfile}" "${PORT:?set PORT in $envfile}"
[[ $PORT =~ ^[0-9]+$ ]] && ((PORT >= 1 && PORT <= 65535)) || { echo "PORT must be a number 1-65535 (got: $PORT)" >&2; exit 2; }

# Cargo features of the build. Default: everything, including the leads module.
# `FEATURES=` (empty) builds without leads: no visitor intake of personal data.
features=${FEATURES-leads}
[[ $features =~ ^[a-z0-9,_-]*$ ]] || { echo "FEATURES must be a comma list of feature names" >&2; exit 2; }

# Release gate (H0-0, baseline §10): a build that accepts leads must not reach
# any server until event payloads are privacy-safe (H0-3). H0-3 adds
# crates/core/tests/event_privacy.rs; its presence lifts the gate.
if [[ ,$features, == *,leads,* && ! -f $root/crates/core/tests/event_privacy.rs ]]; then
  echo "refusing to deploy: this build accepts leads but event payloads are not yet privacy-safe (H0-3); set FEATURES= to build without leads" >&2
  exit 3
fi

case $mode in
cloud)
  : "${IMAGE:?set IMAGE in $envfile}"
  tag="$IMAGE:$(git -C "$root" rev-parse --short HEAD)"
  docker build --platform linux/amd64 --build-arg "FEATURES=$features" -f "$root/deploy/Dockerfile" -t "$tag" "$root"
  docker push "$tag"
  ssh "$DEPLOY_HOST" bash -s -- "$site" "$tag" "$PORT" <<'REMOTE'
set -euo pipefail
site=$1 tag=$2 port=$3
docker pull "$tag"
docker stop "ground-$site" 2>/dev/null || true
docker container rm "ground-$site" 2>/dev/null || true
docker run -d --name "ground-$site" --restart unless-stopped \
  --read-only --cap-drop ALL --security-opt no-new-privileges --memory 256m \
  -p "127.0.0.1:$port:$port" \
  -v "/etc/ground/$site.toml:/etc/ground/site.toml:ro" \
  -v "/var/lib/ground/$site:/data" \
  "$tag"
REMOTE
  ;;
onprem)
  arch=${ARCH:-x86_64}
  target="$arch-unknown-linux-musl"
  (cd "$root/web/dashboard" && pnpm install --frozen-lockfile && pnpm build)
  (cd "$root" && cargo build --release --locked --bin ground --target "$target" --no-default-features --features "$features")
  scp "$root/target/$target/release/ground" "$DEPLOY_HOST:/tmp/ground"
  scp "$root/deploy/ground.service" "$DEPLOY_HOST:/tmp/ground@.service"
  scp "$root/deploy/ground-backup@.service" "$root/deploy/ground-backup@.timer" "$DEPLOY_HOST:/tmp/"
  ssh "$DEPLOY_HOST" bash -s -- "$site" <<'REMOTE'
set -euo pipefail
site=$1
sudo install -m 0755 /tmp/ground /usr/local/bin/ground
sudo install -m 0644 /tmp/ground@.service /etc/systemd/system/ground@.service
sudo install -m 0644 /tmp/ground-backup@.service /tmp/ground-backup@.timer /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable "ground@$site"
sudo systemctl restart "ground@$site"
sudo systemctl enable --now "ground-backup@$site.timer"
REMOTE
  ;;
*) usage ;;
esac
echo "deployed $site ($mode)"
