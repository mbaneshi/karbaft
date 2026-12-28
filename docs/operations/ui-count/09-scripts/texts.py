#!/usr/bin/env python3
"""Count person-read texts written in code. Usage: texts.py <root> <place>... [--list]
A text = one string literal (Rust) or one text run / attribute value (HTML template)
that holds letters of a human language. Comments and test code are left out."""
import re, sys, os, json
AR = re.compile(r'[\u0600-\u06FF]')
FA_ONLY = re.compile(r'[پچژگکی‌]')
AR_ONLY = re.compile(r'[ةيكىأإؤئ]')
PT = re.compile(r'[ãõçáéíóúâêôàÃÕÇÁÉÍÓÚÂÊÔÀ]')
def lang(s):
    if AR.search(s):
        if FA_ONLY.search(s): return 'fa'
        if AR_ONLY.search(s): return 'ar'
        return 'fa?'  # Arabic script, no letter that tells Persian from Arabic
    if PT.search(s): return 'pt'
    return None
def english(s):
    # prose: starts with a capital, two or more words, no code marks
    if not re.match(r'[A-Z][a-z]', s): return False
    if re.search(r'[{}<>=_;:/\\]|\b(SELECT|INSERT|UPDATE|DELETE|CREATE|WHERE|FROM)\b', s): return False
    return len(re.findall(r'[A-Za-z]{2,}', s)) >= 2
def strip_rust(src):
    out=[];i=0;n=len(src);lits=[];line=1
    while i<n:
        c=src[i]
        if src.startswith('//',i):
            j=src.find('\n',i); j=n if j<0 else j; i=j; continue
        if src.startswith('/*',i):
            j=src.find('*/',i+2); j=n if j<0 else j+2; line+=src.count('\n',i,j); i=j; continue
        m=re.match(r'b?r(#*)"',src[i:i+12])
        if m and (i==0 or not (src[i-1].isalnum() or src[i-1]=='_')):
            h=m.group(1); st=i+len(m.group(0)); j=src.find('"'+h,st); j=n if j<0 else j
            lits.append((line,src[st:j])); line+=src.count('\n',i,j); i=j+1+len(h); continue
        if c=='"':
            j=i+1
            while j<n and src[j]!='"':
                j+=2 if src[j]=='\\' else 1
            lits.append((line,src[i+1:j])); line+=src.count('\n',i,j); i=j+1; continue
        if c=="'":
            m=re.match(r"'(\\.[^']*|[^'\\])'",src[i:i+12])
            if m: i+=len(m.group(0)); continue
        if c=='\n': line+=1
        i+=1
    return lits
def cut_tests(src):
    # drop from the first `#[cfg(test)]` that opens a module to the end of file
    m=re.search(r'#\[cfg\(test\)\]\s*(pub\s+)?mod\s', src)
    return src[:m.start()] if m else src
def html_texts(src):
    src=re.sub(r'\{#.*?#\}','',src,flags=re.S); src2=re.sub(r'<!--.*?-->',lambda m:'\n'*m.group(0).count('\n'),src,flags=re.S)
    src2=re.sub(r'<(script|style)\b.*?</\1>',lambda m:'\n'*m.group(0).count('\n'),src2,flags=re.S)
    res=[]
    for m in re.finditer(r'(?:aria-label|title|alt|placeholder|content|value)="([^"]*)"|>([^<>]+)<|^([^<>\n]+)$',src2,flags=re.M):
        s=next(g for g in m.groups() if g is not None)
        s=re.sub(r'\{\{.*?\}\}|\{%.*?%\}','',s,flags=re.S).strip()
        if s: res.append((src2.count('\n',0,m.start())+1,s))
    return res
def is_test(path):
    p=path.replace('\\','/')
    return '/tests/' in p or p.endswith('_test.rs') or p.endswith('/tests.rs') or '/fixtures/' in p or '/testkit' in p

def unesc(t):
    t=re.sub(r'\\u\{([0-9a-fA-F]+)\}',lambda m:chr(int(m.group(1),16)),t)
    t=re.sub(r'\\\n\s*','',t)
    return t.replace('\\n','\n').replace('\\"','"').replace("\\'","'").replace('\\\\','\\')
def load_names(root,code):
    import glob
    keys=set()
    for p in glob.glob(os.path.join(root,f'web/dashboard/src/lib/messages/{code}/server-names.json'))+glob.glob(os.path.join(root,f'web/dashboard/src/routes/*/names/{code}.json')):
        keys|=set(json.load(open(p,encoding='utf-8')).keys())
    return keys
KEY=re.compile(r'^[a-z][a-z0-9_.\-]{1,40}$')
def read(root,place):
    out=[]
    for dp,_,fs in os.walk(os.path.join(root,place)):
        for f in sorted(fs):
            p=os.path.join(dp,f); rel=os.path.relpath(p,root)
            if is_test(rel): continue
            if f.endswith('.rs'): its=[(ln,unesc(x)) for ln,x in strip_rust(cut_tests(open(p,encoding='utf-8').read()))]
            elif f.endswith('.html'): its=html_texts(open(p,encoding='utf-8').read())
            else: continue
            out.append((rel,its))
    return out
def main():
    root=sys.argv[1]; places=[a for a in sys.argv[2:] if not a.startswith('--')]; show='--list' in sys.argv
    en_names=load_names(root,'en'); pt_names=load_names(root,'pt')
    print('dictionary keys: en',len(en_names),'pt',len(pt_names))
    print('place | persian | arabic | english | portuguese | persian only | en twin | pt twin | example (persian only)')
    for place in places:
        files=read(root,place)
        ptkeys=set()
        for rel,its in files:
            if sum(1 for _,x in its if lang(x)=='pt')>=5: ptkeys|={x for _,x in its if KEY.match(x)}
        c=dict(fa=0,ar=0,en=0,pt=0,only=0,ten=0,tpt=0); ex=None
        for rel,its in files:
            L=[(ln,x,lang(x) or ('en' if english(x) else None)) for ln,x in its]
            for i,(ln,x,l) in enumerate(L):
                if l is None: continue
                if l in('fa','fa?'):
                    c['fa']+=1
                    near=[t for t in L[i+1:i+4] if t[0]-ln<=8]
                    key=next((t[1] for t in reversed(L[max(0,i-3):i]) if KEY.match(t[1]) and ln-t[0]<=8),None)
                    te= x in en_names or any(t[2]=='en' for t in near)
                    tp= x in pt_names or any(t[2]=='pt' for t in near) or (key in ptkeys if key else False)
                    c['ten']+=te; c['tpt']+=tp
                    if not te and not tp:
                        c['only']+=1; ex=ex or f'{rel}:{ln}'
                        if show: print(f'ONLY\t{rel}:{ln}\t{x[:60]!r}')
                else: c[l]+=1
        print(f"{place} | {c['fa']} | {c['ar']} | {c['en']} | {c['pt']} | {c['only']} | {c['ten']} | {c['tpt']} | {ex}")
main()
