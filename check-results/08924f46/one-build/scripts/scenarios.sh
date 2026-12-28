#!/usr/bin/env bash
# scenarios.sh <A|B|C|D>: run the carried programs with parts of this machine
# hidden (a private mount namespace; nothing outside it changes).
#   A  only the programs: no source tree, no target folder, no toolchain
#   B  A plus the source tree at the same absolute path
#   C  B plus karb and karb-hub back at the path they were built at
#   D  source tree at ANOTHER path, binaries as in C
set -euo pipefail
[ "${IN_NS:-}" = 1 ] || IN_NS=1 exec unshare -m --propagation private bash "$0" "$@"
s=$1
w=${W:-/root/one-build}; export W=$w
tree=${TREE:-/root/karb-share/tree} target=${TARGET:-/root/karb-share/one-build-target}
hide() { [ ! -d "$1" ] || mount -t tmpfs none "$1"; }
hide "$target"; hide /root/karb-share/target; hide /root/.cargo; hide /root/.rustup
src=$tree
case $s in
A) hide "$tree"; rm -rf "$w/empty"; src=$w/empty
   python3 -c 'import json,os;[os.makedirs(os.environ["W"]+"/empty/"+p[0],exist_ok=True) for p in json.load(open(os.environ["W"]+"/programs.json"))["tests"]]' ;;
B) ;;
C) ;;
D) hide "$tree"; src=$w/elsewhere ;;
*) echo "no scenario $s"; exit 2 ;;
esac
case $s in C | D) mkdir -p "$target/debug"; cp "$w/second/debug/karb" "$w/second/debug/karb-hub" "$w/second/debug/karb-agent" "$target/debug/" ;; esac
command -v cargo >/dev/null && ls /root/.cargo/bin 2>/dev/null | grep -q cargo && { echo "cargo still here"; exit 1; }
python3 -I "$(dirname "$(realpath "$0")")/run-carried.py" "$w/programs.json" "$w/second" "$src" "$w/out/$s"
