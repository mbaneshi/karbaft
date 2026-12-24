#!/bin/sh
# Runs the reader's test under the limits a site's unit has (MemoryHigh=64M,
# MemoryMax=96M, no swap), in a container that may write its own cgroups:
#
#   docker run --rm --security-opt writable-cgroups=true -v "$PWD":/src:ro \
#     -e CARGO_TARGET_DIR=/tmp/target -w /src rust:1.99-bookworm \
#     sh crates/docs/tests/unit-limits.sh
set -eu
cargo test -p karb-docs --test sandbox --no-run

root=/sys/fs/cgroup
mkdir "$root/outside" "$root/unit"
# A group with children holds no process of its own.
for pid in $(cat "$root/cgroup.procs"); do
    echo "$pid" >"$root/outside/cgroup.procs" 2>/dev/null || true
done
echo +memory >"$root/cgroup.subtree_control"
echo 64M >"$root/unit/memory.high"
echo 96M >"$root/unit/memory.max"
echo 0 >"$root/unit/memory.swap.max"

binary=$(find "${CARGO_TARGET_DIR:-target}/debug/deps" -maxdepth 1 -type f -perm -u+x -name 'sandbox-*' | head -1)
status=0
KARB_UNIT_LIMITS=1 sh -c 'echo $$ >'"$root"'/unit/cgroup.procs && exec "$0"' "$binary" || status=$?
grep -E '^(high|max|oom_kill) ' "$root/unit/memory.events"
exit "$status"
