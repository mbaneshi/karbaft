import json,os,sys
import os
root=os.environ.get('TREE','/root/karb-share/tree'); tgt=os.environ.get('CARGO_TARGET_DIR','/root/karb-share/one-build-target')
tests=[];bins=[]
for l in open(sys.argv[1]):
    try: m=json.loads(l)
    except ValueError: continue
    if m.get('reason')!='compiler-artifact' or not m.get('executable'): continue
    pkg=os.path.relpath(os.path.dirname(m['manifest_path']),root)
    e=os.path.relpath(m['executable'],tgt)
    t=m['target']
    (tests if m['profile']['test'] else bins).append((pkg,e,t['kind'][0],t['name']))
json.dump({'tests':tests,'bins':bins},open(sys.argv[2],'w'),indent=0)
print(len(tests),'test programs,',len(bins),'plain binaries')
from collections import Counter
print(Counter(t[2] for t in tests)); print(Counter(t[0] for t in tests).most_common()); print(bins)
for k,v in (('tests',tests),('bins',bins)):
    s=[os.path.getsize(os.path.join(tgt,t[1])) for t in v]
    print(k,'bytes',sum(s),'max',max(s),'median',sorted(s)[len(s)//2])
