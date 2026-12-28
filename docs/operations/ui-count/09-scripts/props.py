#!/usr/bin/env python3
"""Compare descriptions with the properties a Svelte component takes.
Usage: props.py <repo root> catalog|views"""
import re, sys, os, json, glob
LIB='web/dashboard/src/lib'
def strip_comments(s):
    s=re.sub(r'/\*.*?\*/','',s,flags=re.S)
    return re.sub(r'(?m)(?<![:\'"`])//.*$','',s)
def match_back(s,end,open_,close):
    d=0;i=end
    while i>=0:
        if s[i]==close: d+=1
        elif s[i]==open_:
            d-=1
            if d==0: return i
        i-=1
    return -1
def match_fwd(s,start,open_,close):
    d=0;i=start
    while i<len(s):
        if s[i]==open_: d+=1
        elif s[i]==close:
            d-=1
            if d==0: return i
        i+=1
    return -1
def split_top(body,seps):
    parts=[];d=0;cur='';q=None
    body=body.replace('=>','=\u21d2')
    for ch in body:
        if q:
            cur+=ch
            if ch==q: q=None
            continue
        if ch in '\'"`': q=ch; cur+=ch; continue
        if ch in '{([<': d+=1
        elif ch in '})]>' : d-=1
        if ch in seps and d==0: parts.append(cur); cur=''
        else: cur+=ch
    parts.append(cur); return [p.strip().replace('=\u21d2','=>') for p in parts if p.strip()]
def members(body):
    out={}
    for p in split_top(body,';\n,'):
        m=re.match(r"^(?:readonly\s+)?['\"]?([A-Za-z_][\w-]*)['\"]?(\?)?\s*:\s*(.+)$",p,flags=re.S)
        if m: out[m.group(1)]=(' '.join(m.group(3).split()), m.group(2) is None)
    return out
def component_props(path):
    """-> (props {name:(type,required)}, defaults {name:src}, rest:bool, typed:bool)"""
    src=strip_comments(open(path,encoding='utf-8').read())
    m=re.search(r'=\s*\$props\(\)',src)
    if not m: return None
    head=src[:m.start()]
    ls=head.rfind('let ')
    decl=head[ls+4:].strip()
    if not decl.startswith('{'): return None
    e=match_fwd(decl,0,'{','}')
    destr=decl[1:e]; ann=decl[e+1:].strip().lstrip(':').strip()
    names={};rest=False
    for p in split_top(destr,','):
        if p.startswith('...'): rest=True; continue
        mm=re.match(r'^([A-Za-z_]\w*)(?:\s*:\s*\w+)?(?:\s*=\s*(.+))?$',p,flags=re.S)
        if mm: names[mm.group(1)]=(mm.group(2) or '').strip() or None
    types={}
    blocks=[]
    if '{' in ann:
        i=ann.index('{'); j=match_fwd(ann,i,'{','}'); blocks.append(ann[i+1:j])
    for ident in re.findall(r'\b([A-Z]\w*)\b',re.sub(r'\{.*\}','',ann,flags=re.S)):
        mm=re.search(r'(?:interface\s+%s\b[^{]*|type\s+%s\s*=\s*[^{;]*)\{'%(ident,ident),src)
        if mm:
            i=mm.end()-1; j=match_fwd(src,i,'{','}'); blocks.append(src[i+1:j])
    for b in blocks: types.update(members(b))
    alias=dict(re.findall(r'(?m)^\s*(?:export\s+)?type\s+(\w+)\s*=\s*([^;{]+);',src))
    def expand(t):
        for _ in range(3):
            t=re.sub(r'\b([A-Z]\w*)\b',lambda m:' '.join(alias[m.group(1)].split()) if m.group(1) in alias else m.group(1),t)
        return t
    types={n:(expand(t),r) for n,(t,r) in types.items()}
    props={n:types.get(n,('?',None)) for n in names}
    for n,t in types.items(): props.setdefault(n,t)
    return props,names,rest,bool(types)
def norm(t): return re.sub(r'\s+','',t).replace('"',"'").strip(';')
def catalog(root):
    rows=[];stats=dict(entries=0,with_props=0,no_component=0)
    for p in sorted(glob.glob(os.path.join(root,LIB,'**/*.catalog.ts'),recursive=True)):
        s=open(p,encoding='utf-8').read(); stats['entries']+=1
        cm=re.search(r'^\s*component:\s*(\w+)',s,flags=re.M)
        if not cm: stats['no_component']+=1; continue
        im=re.search(r"import\s+%s\s+from\s+'([^']+)'"%cm.group(1),s) or re.search(r"import\s*\{[^}]*\b%s\b[^}]*\}\s*from\s+'([^']+)'"%cm.group(1),s)
        if not im: stats['no_component']+=1; continue
        cp=os.path.normpath(os.path.join(os.path.dirname(p),im.group(1)))
        if not cp.endswith('.svelte'): cp=os.path.join(cp,cm.group(1)+'.svelte') if os.path.isdir(cp) else cp+'.svelte'
        if not os.path.exists(cp): stats['no_component']+=1; continue
        got=component_props(cp)
        pm=re.search(r'^\tprops:\s*\[',s,flags=re.M)
        desc={}
        if pm:
            stats['with_props']+=1
            i=pm.end()-1; j=match_fwd(s,i,'[',']')
            for o in re.finditer(r"\{\s*name:\s*'([^']+)',\s*type:\s*(\"[^\"]*\"|'(?:[^'\\]|\\.)*'|`[^`]*`)(.*?)\}",s[i:j],flags=re.S):
                for nm in o.group(1).split(' / '):
                    if '(' in nm: continue
                    desc[nm.strip()]=(o.group(2)[1:-1].replace("\\'","'") if ' / ' not in o.group(1) else None,'required: true' in o.group(3), o.group(3))
        name=os.path.relpath(p,os.path.join(root,LIB)).replace('.catalog.ts','')
        if got is None: rows.append((name,'component has no $props()',', '.join(desc) or '-','-')); continue
        props,defaults,rest,typed=got
        slots=set(re.findall(r"'(\w+)'",(re.search(r'slots:\s*\[(.*?)\]',s,flags=re.S) or [0,''])[1]))
        undesc=[n for n,(t,_) in props.items() if n not in desc and 'Snippet' not in t and n not in slots and n not in('class','children')]
        ghost=[n+(' (may pass through ...rest)' if rest else '') for n in desc if n not in props]
        wrong=[]
        for n,(t,req,tail) in desc.items():
            if n in props:
                ct,creq=props[n]
                if t is not None and ct!='?' and norm(ct)!=norm(t): wrong.append(f'{n}: described `{t}`, component `{ct}`')
                if creq is not None and bool(req)!=bool(creq and defaults.get(n) is None): wrong.append(f'{n}: described {"required" if req else "optional"}, component {"required" if creq and defaults.get(n) is None else "optional"}')
                dm=re.search(r'[Dd]efault\s+`([^`]+)`',tail)
                if dm and defaults.get(n) is not None and dm.group(1).strip("'\"")!=defaults[n].strip("'\""): wrong.append(f'{n}: described default `{dm.group(1)}`, component `{defaults[n]}`')
        if not pm and re.search(r'^\tdefinition:',s,flags=re.M): stats['by_definition']=stats.get('by_definition',0)+1; continue
        if not pm: rows.append((name,', '.join(sorted(props)) if props else '-','(no props list in the entry)','-'))
        elif undesc or ghost or wrong: rows.append((name,', '.join(undesc) or '-',', '.join(ghost) or '-','; '.join(wrong) or '-'))
    print(json.dumps(stats)); print('rows',len(rows))
    for r in rows: print(' | '.join(r))
def views(root):
    reg=open(os.path.join(root,LIB,'view/registry.ts'),encoding='utf-8').read()
    imports={}
    for m in re.finditer(r"import\s+(\w+)\s+from\s+'([^']+)'",reg): imports[m.group(1)]=m.group(2)
    for m in re.finditer(r"import\s*\{([^}]+)\}\s*from\s+'([^']+)'",reg):
        for n in m.group(1).split(','): imports[n.strip()]=m.group(2)+'/'+n.strip()+'.svelte'
    for m in re.finditer(r"'([\w-]+)':\s*\{\s*component:\s*(\w+),\s*takes:\s*'(\w+)'(?:,\s*container:\s*true)?,\s*adapt:\s*(\w+)",reg):
        vt,comp,takes,adapt=m.groups()
        ip=imports[comp]
        ip=os.path.join(root,LIB,'view',ip) if ip.startswith('.') else ip.replace('$lib',os.path.join(root,LIB))
        got=component_props(os.path.normpath(ip))
        d=json.load(open(os.path.join(root,'crates/server/src/views',vt+'.json'),encoding='utf-8'))
        sp=d['schema'].get('properties',{}); req=set(d['schema'].get('required',[]))
        props,defaults,rest,typed=got
        undesc=[n for n,(t,_) in props.items() if n not in sp and 'Snippet' not in t]
        ghost=[n for n in sp if n not in props]
        wrong=[]
        for n,sch in sp.items():
            if n in props:
                ct,creq=props[n]; creq=bool(creq and defaults.get(n) is None)
                if (n in req)!=creq: wrong.append(f'{n}: described {"required" if n in req else "optional"}, component {"required" if creq else "optional"}')
                if 'default' in sch and defaults.get(n) is not None and str(sch['default']).lower()!=defaults[n].strip("'\"").lower(): wrong.append(f'{n}: described default {sch["default"]!r}, component {defaults[n]}')
                if 'default' not in sch and defaults.get(n) is not None: wrong.append(f'{n}: component default {defaults[n]}, none described')
                if 'enum' in sch and ct!='?' and "'" in ct:
                    ce=set(re.findall(r"'([^']+)'",ct))
                    if ce and ce!=set(map(str,sch['enum'])): wrong.append(f'{n}: described choices {sorted(sch["enum"])}, component {sorted(ce)}')
        print(' | '.join([f'{vt} ({comp}, adapter {adapt})',', '.join(undesc) or '-',', '.join(ghost) or '-','; '.join(wrong) or '-']))
(catalog if sys.argv[2]=='catalog' else views)(sys.argv[1])
