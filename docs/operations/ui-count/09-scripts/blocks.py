#!/usr/bin/env python3
"""Site blocks: the fields their description (props struct) declares against
the fields their template reads. Usage: blocks.py <repo root>"""
import re,sys,os
root=sys.argv[1]
def structs(path):
    src=re.sub(r'(?m)^\s*//.*$','',open(path,encoding='utf-8').read()); out={}
    src=re.sub(r'struct\s+(\w+)\s*\{\s*\}',r'struct \1 {\n}',src)
    for m in re.finditer(r'struct\s+(\w+)\s*\{(.*?)\n\}',src,flags=re.S):
        f={}
        for fm in re.finditer(r'(?:#\[serde\(([^\]]*)\)\]\s*)?(?:#\[[^\]]*\]\s*)*(?:pub(?:\([a-z]+\))?\s+)?(\w+):\s*([^,\n]+(?:<[^\n]*>)?),',m.group(2)):
            name=fm.group(2); ren=re.search(r'rename\s*=\s*"([^"]+)"',fm.group(1) or '')
            f[ren.group(1) if ren else name]=fm.group(3).strip()
        out[m.group(1)]=f
    return out
S={}
for p in ['crates/modules/blocks/src/props.rs','crates/modules/blocks/src/layout_props.rs']:
    S.update(structs(os.path.join(root,p)))
defs=[]
for p in ['crates/modules/blocks/src/lib.rs','crates/modules/blocks/src/layout.rs']:
    src=open(os.path.join(root,p),encoding='utf-8').read()
    for m in re.finditer(r'type_:\s*"(\w+)"(.*?)schema:\s*schema_of::<(\w+)>\(\)(.*?)(?=type_:\s*"|\Z)',src,flags=re.S):
        defs.append((m.group(1),m.group(3),sorted(set(re.findall(r'"(blocks/[\w/]+\.html)"',m.group(4))))))
    for m in re.finditer(r'def\(\s*"(\w+)",(.*?)schema_of::<(\w+)>\(\),(.*?)(?=\n        def\(|\Z)',src,flags=re.S):
        defs.append((m.group(1),m.group(3),sorted(set(re.findall(r'"(blocks/[\w/]+\.html)"',m.group(4))))))
print('blocks',len(defs))
def reads(tpl):
    src=open(tpl,encoding='utf-8').read(); src=re.sub(r'\{#.*?#\}','',src,flags=re.S)
    src=re.sub(r'\[\s*"(\w+)"\s*\]',r'.\1',src)
    roots={'block.props'}|{a for a in re.findall(r'set\s+(\w+)\s*=\s*block\.props\b(?!\.)',src)}
    top=set(); items={}
    for r in roots:
        top|=set(re.findall(r'(?<![\w.])%s\.(\w+)'%re.escape(r),src))
    for var,r,field in re.findall(r'for\s+(\w+)\s+in\s+([\w.]+)\.(\w+)',src):
        if r in roots:
            items.setdefault(field,set()).update(re.findall(r'(?<![\w.])%s\.(\w+)'%var,src))
    return top,items
for typ,st,tpls in defs:
    desc=S.get(st,{}); top=set(); items={}
    for t in tpls:
        p=os.path.join(root,'themes/default',t)
        if not os.path.exists(p): print(typ,'| template missing',t); continue
        a,b=reads(p); top|=a
        for k,v in b.items(): items.setdefault(k,set()).update(v)
    import subprocess
    def in_rust(f):
        r=subprocess.run(['git','-C',root,'grep','-l','-E',r'(\.%s\b|"%s")'%(f,f),'--','crates/modules/blocks/src','crates/core/src/site','crates/server/src/render.rs','crates/server/src/public.rs','themes/default'],capture_output=True,text=True).stdout.split()
        r=[x for x in r if not x.endswith('props.rs') and 'fixtures' not in x]
        return ' (read in Rust: %s)'%os.path.basename(r[0]) if r else ' (read nowhere found)'
    unread=[f+in_rust(f) for f in desc if f not in top]
    undesc=[f for f in top if f not in desc]
    notes=[]
    for field,used in items.items():
        ty=desc.get(field,''); im=re.search(r'Vec<(\w+)>',ty)
        if im and im.group(1) in S:
            idesc=S[im.group(1)]
            a=[f for f in used if f not in idesc and f not in('loop',)]; b=[f for f in idesc if f not in used]
            if a: notes.append(f'{field}[]: template reads {", ".join(sorted(a))}, not described')
            if b: notes.append(f'{field}[]: described {", ".join(sorted(b))}, template does not read')
    if unread or undesc or notes:
        print(f"{typ} ({st}; {', '.join(tpls) or 'no template named'}) | {', '.join(sorted(undesc)) or '-'} | {', '.join(sorted(unread)) or '-'} | {'; '.join(notes) or '-'}")
