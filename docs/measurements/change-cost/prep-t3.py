"""T3's starting point: a pack `bakery`, just added. Usage: prep-t3.py <tree>. The same on both sides."""
import json,sys,os,shutil
t=sys.argv[1]; p=json.load(open(f'{t}/packs/professional/pack.json'))
p['id']='bakery'; p.pop('directions',None)
p['brain']['industry']='نانوایی و قنادی'
os.makedirs(f'{t}/packs/bakery'); json.dump(p,open(f'{t}/packs/bakery/pack.json','w'),ensure_ascii=False,indent=2); open(f'{t}/packs/bakery/pack.json','a').write('\n')
for n in ('media','demo.json'):
    s=f'{t}/packs/professional/{n}'
    if os.path.isdir(s): shutil.copytree(s,f'{t}/packs/bakery/{n}')
    elif os.path.exists(s): shutil.copy(s,f'{t}/packs/bakery/{n}')
