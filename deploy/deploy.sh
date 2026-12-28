#!/usr/bin/env bash
# deploy.sh cloud <site>   build + push the image, restart the container on the VM, smoke it
# deploy.sh onprem <site>  build the static binary, ship it with karb-ctl and the units,
#                          then `karb-ctl deploy` on the host: upgrade, smoke, and
#                          roll back to the previous version on failure (H0-13, H0-14)
# Reads DEPLOY_HOST, PORT, IMAGE, ARCH, FEATURES, PRODUCTION from deploy/<site>.env
# (see site.env.example). Production (the default) deploys only a clean tree
# whose HEAD carries a v* tag.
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

# Cargo features of the build. Default: the leads module. The shop is asked for
# by name (`FEATURES=leads,shop`). `FEATURES=` (empty) builds neither: no
# visitor intake of personal data.
# studio: not yet, the founder decides
features=${FEATURES-leads}
[[ $features =~ ^[a-z0-9,_-]*$ ]] || { echo "FEATURES must be a comma list of feature names" >&2; exit 2; }

# Release gate (H0-0, baseline §10): a build that accepts personal data from
# visitors (leads, or the shop's purchase requests) must not reach any server
# until event payloads are privacy-safe (H0-3). H0-3 adds
# crates/core/tests/event_privacy.rs; its presence lifts the gate.
if [[ (,$features, == *,leads,* || ,$features, == *,shop,*) && ! -f $root/crates/core/tests/event_privacy.rs ]]; then
  echo "refusing to deploy: this build accepts personal data from visitors (leads or shop) but event payloads are not yet privacy-safe (H0-3); set FEATURES= to build without them" >&2
  exit 3
fi

# Deploy by tag (H0-14): `version` is the release tag (empty outside
# production); `label` names the immutable version on the host.
release() {
  local dirty
  dirty=$(git -C "$root" status --porcelain)
  version=$(git -C "$root" describe --tags --exact-match --match 'v[0-9]*' HEAD 2>/dev/null || true)
  if [[ ${PRODUCTION:-1} != 0 ]]; then
    if [[ -n $dirty ]]; then
      echo "refusing to deploy: the tree has uncommitted changes (production deploys a tagged commit; PRODUCTION=0 in $envfile for a lab site)" >&2
      exit 4
    fi
    if [[ -z $version ]]; then
      echo "refusing to deploy: HEAD carries no v* tag (production deploys a tagged commit; PRODUCTION=0 in $envfile for a lab site)" >&2
      exit 4
    fi
  elif [[ -n $dirty ]]; then
    version=
  fi
  label=
  if [[ -n $version ]]; then
    label=$version
  elif [[ -z $dirty ]]; then
    label=$(git -C "$root" rev-parse --short=12 HEAD)
  fi
  label=$(tr '[:upper:]' '[:lower:]' <<<"$label")
  # A build without the default features is a different binary.
  if [[ -n $label && $features != leads ]]; then label="$label-f.${features:-min}"; label=${label//,/.}; fi
  # Empty: build.rs falls back to `git describe`.
  export KARB_VERSION=$version
}

case $mode in
cloud)
  : "${IMAGE:?set IMAGE in $envfile}"
  release
  tag="$IMAGE:${label:-$(git -C "$root" rev-parse --short HEAD)-dirty}"
  docker build --platform linux/amd64 --build-arg "FEATURES=$features" --build-arg "KARB_VERSION=$version" --build-arg "KARB_BUILD=$(git -C "$root" rev-parse --short=12 HEAD)" \
    -f "$root/deploy/Dockerfile" -t "$tag" "$root"
  docker push "$tag"
  # Smoke after the switch: readiness, the home page, the audit chain and the
  # version. On failure the previous image is printed for a manual rollback
  # (the database is not restored on this target).
  ssh "$DEPLOY_HOST" bash -s -- "$site" "$tag" "$PORT" "$version" <<'REMOTE'
set -euo pipefail
site=$1 tag=$2 port=$3 version=$4
c=karb-$site
docker pull "$tag"
prev=$(docker inspect -f '{{.Config.Image}}' "$c" 2>/dev/null || true)
docker stop "$c" 2>/dev/null || true
docker container rm "$c" 2>/dev/null || true
docker run -d --name "$c" --restart unless-stopped \
  --read-only --cap-drop ALL --security-opt no-new-privileges --memory 256m \
  -p "127.0.0.1:$port:$port" \
  -v "/etc/karb/$site.toml:/etc/karb/site.toml:ro" \
  -v "/var/lib/karb/$site:/data" \
  "$tag"
fail() { echo "SMOKE FAILED on $site: $*; previous image: ${prev:-none}" >&2; exit 5; }
ok=
for _ in $(seq 60); do
  if docker exec "$c" /karb health --config /etc/karb/site.toml --ready >/dev/null 2>&1; then ok=1; break; fi
  sleep 1
done
[[ -n $ok ]] || fail "not ready after 60 s"
if [[ -n $version ]]; then
  got=$(docker exec "$c" /karb --version)
  [[ $got == "karb ${version#v}" ]] || fail "reports '$got', expected 'karb ${version#v}'"
fi
curl -fsS -o /dev/null -m 10 "http://127.0.0.1:$port/" || fail "home page"
docker exec "$c" /karb audit verify --config /etc/karb/site.toml || fail "audit verify"
echo "smoke ok: $site on $tag"
REMOTE
  ;;
onprem)
  arch=${ARCH:-x86_64}
  target="$arch-unknown-linux-musl"
  release
  (cd "$root/web/dashboard" && pnpm install --frozen-lockfile && pnpm build)
  (cd "$root" && cargo build --release --locked --bin karb --target "$target" --no-default-features --features "$features")
  stage=$(ssh "$DEPLOY_HOST" mktemp -d /tmp/karb-deploy.XXXXXX)
  scp "$root/target/$target/release/karb" "$root/deploy/karb-ctl" \
    "$root/deploy/karb-backup@.service" "$root/deploy/karb-backup@.timer" \
    "$root/deploy/karb-recover@.service" "$DEPLOY_HOST:$stage/"
  # The there-and-back proofs beside the program, when the release has them.
  for proof in "$root/target/$target/release/karb".proof-*; do
    [[ ! -f $proof ]] || scp "$proof" "$DEPLOY_HOST:$stage/"
  done
  # The home units are only staged: `karb-ctl home init` installs them.
  scp "$root/deploy/karb-home-commit@.service" "$root/deploy/karb-home-commit@.timer" \
    "$root/deploy/karb-home-push@.service" "$root/deploy/karb-home-push@.timer" \
    "$root/deploy/karb-home-known-hosts" "$DEPLOY_HOST:$stage/"
  scp "$root/deploy/karb.service" "$DEPLOY_HOST:$stage/karb@.service"
  # karb-ctl deploy: upgrade (rolled back if not ready), then smoke; a
  # failed smoke redeploys the previous version and its database.
  ssh "$DEPLOY_HOST" bash -s -- "$site" "$stage" "$label" "$version" <<'REMOTE'
set -euo pipefail
site=$1 stage=$2 label=$3 version=$4
trap 'rm -rf "$stage"' EXIT
sudo install -m 0755 "$stage/karb-ctl" /usr/local/sbin/karb-ctl
sudo install -d -m 0755 /usr/local/lib/karb/units
sudo install -m 0644 "$stage/karb@.service" "$stage/karb-backup@.service" "$stage/karb-backup@.timer" "$stage/karb-recover@.service" /usr/local/lib/karb/units/
sudo install -m 0644 "$stage"/karb-home-* /usr/local/lib/karb/units/
sudo /usr/local/sbin/karb-ctl deploy "$site" "$stage/karb" "$label" "$version"
REMOTE
  ;;
*) usage ;;
esac
echo "deployed $site ($mode${version:+, $version})"
