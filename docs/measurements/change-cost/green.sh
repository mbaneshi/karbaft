#!/bin/bash
# The full check of a tree, the same on both sides. Usage: green.sh   (run inside the tree)
# Prints one line per part; logs in ../logs-<tree>/ . Exit 0 only when all are green.
t=$PWD; L=/home/user/logs-$(basename $t); mkdir -p $L; bad=0
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/home/user/target-$(basename $t)}
part() { local n=$1; shift; local s=$(date +%s); if "$@" > $L/$n.log 2>&1; then echo "green $n $(($(date +%s)-s)) s"; else echo "RED   $n $(($(date +%s)-s)) s  see $L/$n.log"; bad=1; fi; }
part fmt cargo fmt --all --check
( cd web/dashboard; part tokens pnpm tokens:check; part styles pnpm lint:styles; part types pnpm check; part dash-tests pnpm test; part build pnpm build; exit $bad ) || bad=1
part clippy cargo clippy --workspace --all-targets --locked --features mcp -- -D warnings
part tests env CI_TEST_PROGRAMS=4 scripts/ci-test --workspace --locked --features mcp,karb-server/charges,karb-server/content
[ $bad = 0 ] && echo ALL GREEN || echo NOT GREEN; exit $bad
