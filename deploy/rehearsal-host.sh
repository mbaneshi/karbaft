#!/usr/bin/env bash
# What a throwaway container needs to behave like a machine, for deploy/rehearsal. Nothing of karb.
set -euo pipefail
mount --make-rshared /
mount --make-rshared /run
ip link set lo up
