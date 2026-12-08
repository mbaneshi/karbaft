#!/usr/bin/env bash
# deploy.sh cloud <site>   build + push the image, restart the container on the VM
# deploy.sh onprem <site>  build the static binary, ship it with ground-ctl and the units,
#                          then `ground-ctl upgrade <site>` on the host (H0-13)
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
if [[ ! $PORT =~ ^[0-9]+$ ]] || ((PORT < 1 || PORT > 65535)); then echo "PORT must be a number 1-65535 (got: $PORT)" >&2; exit 2; fi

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
  # The version label: the tag on a clean tagged tree, the commit on a clean
  # tree, else empty (ground-ctl then names the version by its content hash).
  label=
  if [[ -z $(git -C "$root" status --porcelain) ]]; then
    label=$(git -C "$root" describe --tags --exact-match 2>/dev/null || git -C "$root" rev-parse --short=12 HEAD)
    label=$(tr '[:upper:]' '[:lower:]' <<<"$label")
    # A build without the default features is a different binary.
    [[ $features == leads ]] || label="$label-f.${features//,/.}"
  fi
  stage=$(ssh "$DEPLOY_HOST" mktemp -d /tmp/ground-deploy.XXXXXX)
  scp "$root/target/$target/release/ground" "$root/deploy/ground-ctl" \
    "$root/deploy/ground-backup@.service" "$root/deploy/ground-backup@.timer" "$DEPLOY_HOST:$stage/"
  scp "$root/deploy/ground.service" "$DEPLOY_HOST:$stage/ground@.service"
  # ground-ctl keeps the previous binary and database if the new one is not ready.
  ssh "$DEPLOY_HOST" bash -s -- "$site" "$stage" "$label" <<'REMOTE'
set -euo pipefail
site=$1 stage=$2 label=$3
trap 'rm -rf "$stage"' EXIT
sudo install -m 0755 "$stage/ground-ctl" /usr/local/sbin/ground-ctl
sudo install -d -m 0755 /usr/local/lib/ground/units
sudo install -m 0644 "$stage/ground@.service" "$stage/ground-backup@.service" "$stage/ground-backup@.timer" /usr/local/lib/ground/units/
sudo /usr/local/sbin/ground-ctl upgrade "$site" "$stage/ground" ${label:+"$label"}
REMOTE
  ;;
*) usage ;;
esac
echo "deployed $site ($mode)"
