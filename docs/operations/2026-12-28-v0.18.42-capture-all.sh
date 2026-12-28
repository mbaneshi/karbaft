#!/bin/sh
# 2026-12-28-v0.18.42-capture-all.sh TREE OUT OLD NEW OLD_REV: capture.py for every pack; OUT/<pack>.log is that run's log.
here=$(dirname "$0")
mkdir -p "$2"
for p in dental dental-leads engineering handicrafts law-office mobile-shop one-page professional restaurant salon showcase; do
  python3 "$here/2026-12-28-v0.18.42-capture.py" "$1" "$2" "$3" "$4" "$5" "$p" > "$2/$p.log" 2>&1
  echo "$p $? $(tail -1 "$2/$p.log")"
done
