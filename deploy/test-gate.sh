#!/usr/bin/env bash
# Checks deploy.sh's release gate without building or contacting any host:
# a site env with leads or shop must exit 3 before H0-3; one with neither must pass the gate.
set -euo pipefail
root=$(CDPATH='' cd -- "$(dirname "$0")/.." && pwd)
env=$root/deploy/gate-test.env
trap 'rm -f "$env"' EXIT
code() { bash "$root/deploy/deploy.sh" bogusmode gate-test >/dev/null 2>&1; echo $?; }

printf 'DEPLOY_HOST=nobody@invalid\nPORT=8081\nFEATURES=leads\n' >"$env"
if [[ -f $root/crates/core/tests/event_privacy.rs ]]; then want=2; else want=3; fi
got=$(code); [[ $got == "$want" ]] || { echo "with leads: want exit $want, got $got" >&2; exit 1; }

# The shop takes purchase requests (names and phones): the same gate applies.
printf 'DEPLOY_HOST=nobody@invalid\nPORT=8081\nFEATURES=shop\n' >"$env"
got=$(code); [[ $got == "$want" ]] || { echo "with shop only: want exit $want, got $got" >&2; exit 1; }

printf 'DEPLOY_HOST=nobody@invalid\nPORT=8081\nFEATURES=\n' >"$env"
got=$(code); [[ $got == 2 ]] || { echo "without leads: want exit 2 (usage, past the gate), got $got" >&2; exit 1; }

printf 'DEPLOY_HOST=nobody@invalid\nPORT=8081\n' >"$env"
if [[ -f $root/crates/core/tests/event_privacy.rs ]]; then want=2; else want=3; fi
got=$(code); [[ $got == "$want" ]] || { echo "FEATURES unset (default = leads): want exit $want, got $got" >&2; exit 1; }
echo "deploy gate ok"
