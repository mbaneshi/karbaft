#!/usr/bin/env bash
# The whole measurement for a second tree, after its build: pack, unpack, sum,
# cargo's own run, the four scenarios, the comparison. W, TREE, CARGO_TARGET_DIR set.
set -uo pipefail
s=$(dirname "$(realpath "$0")"); . "$s/env.sh"
export TARGET=$CARGO_TARGET_DIR
python3 -c 'import json,os;d=json.load(open(os.environ["W"]+"/programs.json"));print("\n".join(t[1] for t in d["tests"]+d["bins"]))' >$W/files.txt
now() { date +%s.%N; }
T() { local n=$1; shift; a=$(now); "$@"; rc=$?; echo "$n $(echo "$(now) - $a" | bc) s rc=$rc" | tee -a $W/out/pack.times; }
cd $TARGET
T pack-zstd3long30 sh -c "tar -cf - -T $W/files.txt | zstd -3 -T0 --long=30 -q >$W/tests.tar.zst && sync"
echo "zstd3long30 bytes $(stat -c %s $W/tests.tar.zst)" | tee -a $W/out/pack.times
mkdir -p $W/second
T unpack-zstd3long30 sh -c "zstd -dc --long=30 $W/tests.tar.zst | tar -xf - -C $W/second && sync"
cd $TREE
T sum-make python3 $s/build-sum.py make $TREE $W/second $W/manifest.json
T sum-check python3 $s/build-sum.py check $TREE $W/second $W/manifest.json
T cargo-test sh -c "cargo test --no-fail-fast --workspace --locked --lib --bins --test '*' >$W/out/baseline.log 2>&1"
rm -rf $W/elsewhere; cp -a $TREE $W/elsewhere
for x in A B C D; do bash $s/scenarios.sh $x 2>&1 | tail -3 | sed "s/^/$x: /"; done | tee $W/out/scenarios.txt
python3 $s/compare.py $W/programs.json $W/out/baseline.log $W/out A B C D | tee $W/out/compare.txt
git -C $TREE status --short | head -3
echo DONE
