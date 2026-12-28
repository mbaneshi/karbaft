#!/bin/sh
# 2026-12-28-v0.18.50-start.sh BINARY DIR: migrate a fresh data folder and serve it; says whether the program starts.
B=$1; D=$2; mkdir -p $D/data
P=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
printf 'data_dir = "%s/data"\nbind = "127.0.0.1:%s"\nbase_url = "http://127.0.0.1:%s/"\n' $D $P $P > $D/karb.toml
$B migrate --config $D/karb.toml > $D/migrate.log 2>&1; m=$?
$B serve --config $D/karb.toml > $D/serve.log 2>&1 & p=$!
up=0; i=0
while [ $i -lt 100 ]; do
  kill -0 $p 2>/dev/null || break
  curl -s -o /dev/null -f --noproxy '*' http://127.0.0.1:$P/healthz && { up=1; break; }
  sleep 0.2; i=$((i+1))
done
kill $p 2>/dev/null; wait $p; e=$?
if [ $up = 1 ]; then echo "STARTS (migrate $m)"; else echo "REFUSES (migrate $m, serve exit $e): $(tail -2 $D/serve.log | cut -c1-200)"; fi
