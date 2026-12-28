#!/bin/bash
# 2026-12-28-v0.18.50-second-half.sh TREE OUT OLD NEW: the fourteen packs (unchanged, then counted), the set-aside pair
# check, six plants, the sold features with their four plants, and the search files with three. TREE: a checkout of
# this branch. OUT: an empty folder. OLD, NEW: programs built with --features mcp from d9ebe09f4 (v0.18.49) and from
# 713c80d9a (v0.18.50). The hub across the update is not in this script.
T=$(realpath "$1"); R=$(realpath -m "$2"); OLD=$(realpath "$3"); NEW=$(realpath "$4"); REV=d9ebe09f4fd22358cd4c3a9569b05ad1e7c75831
cd "$T" || exit 1
O=$T/docs/operations/2026-12-28-v0.18.50
ELEVEN="dental dental-leads engineering handicrafts law-office mobile-shop one-page professional restaurant salon showcase"
OWN="bilingual-fa-en portuguese-base stage-plans-sample"
mkdir -p $R/unchanged $R/counted
line() { echo "$1 $2 $3 $(grep '^== [0-9]* passed' $4) pair:$(grep -c '^PASS back: the set-aside database with its wal' $4)"; }
kept() { k=$(grep -o 'working folder is kept: [^ ]*' $1 | awk '{print $NF}'); case "$k" in /tmp/there-and-back-*) rm -rf "$k";; esac; }
# an unchanged run has one expected FAIL ("direct start"), so the script keeps its folder: removed only when that is the only one
drop() { if [ "$(grep -c '^FAIL' $1)" = 1 ] && grep -q '^FAIL direct start' $1; then kept $1; else echo "UNEXPECTED $1"; fi; }
for p in $ELEVEN $OWN; do
  python3 $O-run-one.py unchanged $T $R/unchanged $OLD $NEW v0.18.35 $p > $R/unchanged/$p.log 2>&1; line unchanged $p $? $R/unchanged/$p.log; drop $R/unchanged/$p.log
done
for p in $ELEVEN $OWN; do
  python3 $O-run-one.py counted $T $R/counted $OLD $NEW $REV $p > $R/counted/$p.log 2>&1; line counted $p $? $R/counted/$p.log; grep -E '^FAIL|folder is kept' $R/counted/$p.log | cut -c1-300
done
python3 $O-check.py $R/counted; echo check $?
python3 $O-check.py $R/counted $OWN; echo check-own $?
python3 -I $O-pairs.py $R/counted/aside-* $R/unchanged/aside-* > $R/pairs.txt; echo pairs $? ok:$(grep -c 'integrity ok' $R/pairs.txt) of $(wc -l < $R/pairs.txt)
for w in words:salon row-back:salon row-direct:salon english:bilingual-fa-en english:portuguese-base plan:stage-plans-sample; do
  n=${w%:*}; p=${w#*:}
  python3 $O-run-one.py counted $T $R/plant-$n-$p $OLD $NEW $REV $p $n > $R/plant-$n-$p.log 2>&1; echo "== plant $w exit $?"; grep -E '^(FAIL|INFO PLANTED)' $R/plant-$n-$p.log | cut -c1-200
  python3 $O-check.py $R/plant-$n-$p $p > $R/plant-$n-$p.check; echo "check exit $?"; grep -E 'differences after|FINDING' $R/plant-$n-$p.check | head -3 | cut -c1-220
  kept $R/plant-$n-$p.log
done
for w in sold-features:- sold-features:topup sold-features:contract sold-features:row sold-features:back search-files: search-files:base search-files:hidden search-files:back; do
  n=${w%:*}; p=${w#*:}; log=$R/$n-${p:-none}.log
  python3 $O-$n.py $T $R/$n-${p:-none}-out $OLD $NEW $p > $log 2>&1; echo "== $w exit $?"; grep -E '^FAIL|^INFO (checks|PLANTED)|^TOTAL' $log | cut -c1-200
  kept $log
done
echo ALL-DONE
