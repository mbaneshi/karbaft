set -e
S=/tmp/claude-0/s/935601019784/scratchpad/lb; cd /home/user/karbaft-lb
L="cafe guesthouse gym translator plants"
for s in $L; do rm -rf showcases/showcase-$s; done
python3 -I $S/gen.py showcases
node $S/svg2jpg.js showcases/showcase-{cafe,guesthouse,gym,plants}/media/*.svg
rm -rf $S/new; node $S/shots.js $S/new $(for s in $L; do echo showcases/showcase-$s; done)
