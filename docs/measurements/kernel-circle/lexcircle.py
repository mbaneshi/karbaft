# Independent check: a real little Rust lexer instead of regexes, reads a tree straight from git.
import subprocess,sys,re,collections
repo=subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True,check=True).stdout.strip()
def git(*a): return subprocess.run(['git','-C',repo,*a],capture_output=True,text=True,check=True).stdout
def lex(t):
    """Return tokens (text,line); comments and the insides of strings are gone."""
    i=0;n=len(t);line=1;out=[]
    while i<n:
        c=t[i]
        if c=='\n': line+=1;i+=1;continue
        if c.isspace(): i+=1;continue
        if t.startswith('//',i):
            j=t.find('\n',i); i=n if j<0 else j; continue
        if t.startswith('/*',i):
            d=1;i+=2
            while i<n and d:
                if t.startswith('/*',i): d+=1;i+=2
                elif t.startswith('*/',i): d-=1;i+=2
                else:
                    if t[i]=='\n': line+=1
                    i+=1
            continue
        m=re.compile(r'(?:b|c)?r(#*)"').match(t,i)
        if m and (i==0 or not (t[i-1].isalnum() or t[i-1]=='_')):
            end='"'+m.group(1); j=t.index(end,m.end()); line+=t.count('\n',i,j); i=j+len(end); out.append(('"S"',line)); continue
        if c=='"' or (c in 'bc' and t.startswith('"',i+1)):
            i+=1 if c=='"' else 2
            while t[i]!='"':
                if t[i]=='\\':
                    if t[i+1]=='\n': line+=1
                    i+=2; continue
                if t[i]=='\n': line+=1
                i+=1
            i+=1; out.append(('"S"',line)); continue
        if c=="'":
            m=re.compile(r"'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^\\'])'").match(t,i)
            if m: i=m.end(); out.append(("'c'",line)); continue
            i+=1; out.append(("'",line)); continue
        m=re.compile(r'\w+').match(t,i)
        if m: out.append((m.group(),line)); i=m.end(); continue
        if t.startswith('::',i): out.append(('::',line)); i+=2; continue
        out.append((c,line)); i+=1
    return out
def drop_tests(tk):
    """Drop every item under #[cfg(test)], wherever it stands."""
    out=[];i=0;n=len(tk)
    while i<n:
        if [x[0] for x in tk[i:i+7]]==['#','[','cfg','(','test',')',']']:
            i+=7
            while i<n and tk[i][0]=='#':            # further attributes
                d=0;i+=1
                while True:
                    d+=(tk[i][0]=='[')-(tk[i][0]==']'); i+=1
                    if d==0: break
            d=0
            while i<n:
                x=tk[i][0]; d+=(x in '{([' and len(x)==1)-(x in '})]' and len(x)==1); i+=1
                if d==0 and x in(';','}',','): break
            continue
        out.append(tk[i]);i+=1
    return out
def heads(tk,i):
    """tk[i] is '{': the first word of each part, with its position after the brace."""
    d=0;res=[];want=True
    while True:
        x=tk[i][0]
        if x=='{': d+=1
        elif x=='}':
            d-=1
            if d==0: return res
        elif d==1:
            if x==',': want=True
            elif want and re.match(r'\w',x): res.append((x,tk[i][1])); want=False
        i+=1
def measure(rev,sub='crates/core/src'):
    names=[f for f in git('ls-tree','-r','--name-only',rev,sub).split('\n') if f.endswith('.rs')]
    p=subprocess.run(['git','-C',repo,'cat-file','--batch'],input=''.join(f'{rev}:{f}\n' for f in names).encode(),capture_output=True,check=True).stdout
    lines=collections.Counter();toks={};k=0
    for f in names:
        e=p.index(b'\n',k); size=int(p[k:e].split()[2]); txt=p[e+1:e+1+size].decode(); k=e+1+size+1
        rel=f[len(sub)+1:].split('/'); area=rel[0].removesuffix('.rs'); lines[area]+=txt.count('\n'); toks['/'.join(rel)]=(area,rel,drop_tests(lex(txt)))
    lib=toks.pop('lib.rs')[2]; re_ex={}
    i=0
    while i<len(lib):
        if lib[i][0]=='use':
            j=i+1
            while lib[j][0] in('crate','self','::'): j+=1
            a=lib[j][0]; j+=1
            while lib[j][0]!=';':
                if re.match(r'\w',lib[j][0]): re_ex.setdefault(lib[j][0],a)
                j+=1
            i=j
        i+=1
    lines.pop('lib',None); edges=collections.defaultdict(list)
    for f,(area,rel,tk) in toks.items():
        depth0=0 if (len(rel)==1 or rel[-1]=='mod.rs' and len(rel)==2) else (len(rel)-1 if rel[-1]!='mod.rs' else len(rel)-2)
        i=0;n=len(tk)
        while i<n:
            x=tk[i][0]; prev=tk[i-1][0] if i else ''
            if x in('crate','super') and prev!='::' and i+1<n and tk[i+1][0]=='::':
                j=i; ups=0
                if x=='super':
                    while tk[j][0]=='super' and tk[j+1][0]=='::': ups+=1; j+=2
                    if ups!=depth0+1: i=j; continue
                else: j=i+2
                got=heads(tk,j) if tk[j][0]=='{' else [tk[j]]
                for w,l in got:
                    t=w if w in lines else re_ex.get(w)
                    if t in lines and t!=area: edges[(area,t)].append(f'{f}:{l}')
                i=j; continue
            i+=1
    return lines,edges
def circles(lines,edges):
    fw=collections.defaultdict(set);bw=collections.defaultdict(set)
    for a,b in edges: fw[a].add(b);bw[b].add(a)
    def reach(g,s):
        seen={s};st=[s]
        while st:
            for y in g[st.pop()]:
                if y not in seen: seen.add(y);st.append(y)
        return seen
    left=set(lines);res=[]
    while left:
        m=min(left);c=reach(fw,m)&reach(bw,m)&set(lines);left-=c
        if len(c)>1: res.append((sum(lines[x] for x in c),sorted(c)))
    return sorted(res,reverse=True),fw,reach
if __name__=='__main__':
    for rev in sys.argv[1:]:
        lines,edges=measure(rev); cs,fw,reach=circles(lines,edges); tot=sum(lines.values())
        top={'module','site','view'}
        free=[a for a in lines if not (reach(fw,a)&top)]
        print(f'{rev[:34]:34} total {tot}  in circles {sum(c[0] for c in cs)}  edges {len(edges)}  free of module/site/view: {sum(lines[a] for a in free)} in {len(free)} areas')
        for s,c in cs: print(f'    {s}: {len(c)} areas: {" ".join(c)}')
