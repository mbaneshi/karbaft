#!/bin/bash
# measure.sh LABEL PKG-ARGS... : cold, ours-only, one changed line; then list + run
. "$(dirname "$0")/fewer-test-programs-env.sh"
L=$1; shift; O=$S/out/$L; mkdir -p $O
t(){ local n=$1; shift; /usr/bin/env python3 - "$n" "$O/times.tsv" "$@" <<'P'
import sys,time,subprocess,resource
n,f,*c=sys.argv[1:]
t=time.time(); r=subprocess.run(c,stdout=open(f.replace("times.tsv",n+".log"),"w"),stderr=subprocess.STDOUT).returncode
u=resource.getrusage(resource.RUSAGE_CHILDREN)
line=f"{n}\t{time.time()-t:.1f}\twall\t{u.ru_utime+u.ru_stime:.1f}\tcpu\texit {r}"
print(line,flush=True); open(f,"a").write(line+"\n")
P
}
touch_line(){ echo "// measured $(date +%s%N)" >> $1; }
if [ -z "$NOCOLD" ]; then rm -rf $CARGO_TARGET_DIR; t cold cargo test --no-run --locked "$@"; fi
du -sm $CARGO_TARGET_DIR | tee $O/disk.txt
for i in 1 2 3; do bash scripts/ci-trim $CARGO_TARGET_DIR >/dev/null; git ls-files -z crates | xargs -0 touch -c; t ours$i cargo test --no-run --locked "$@"; done
du -sm $CARGO_TARGET_DIR | tee -a $O/disk.txt
for F in $LINES; do for i in 1 2 3; do cp -p $F $S/keep.rs; touch_line $F; t line-$(echo $F|cut -d/ -f2)$i cargo test --no-run --locked "$@"; cp $S/keep.rs $F; done; done
cargo test --no-run --locked "$@" >/dev/null 2>&1
for i in 1 2 3; do t run$i scripts/ci-test "$@" --locked; done
git status --short
