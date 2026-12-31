import math,sys
def spline(P,step=2):
    # Catmull-Rom (centripetal-ish), resampled to even steps
    Q=[P[0]]+P+[P[-1]]; out=[]
    for i in range(1,len(Q)-2):
        p0,p1,p2,p3=Q[i-1:i+3]
        for k in range(60):
            t=k/60;t2=t*t;t3=t2*t
            out.append(tuple(.5*((2*b)+(-a+c)*t+(2*a-5*b+4*c-d)*t2+(-a+3*b-3*c+d)*t3) for a,b,c,d in zip(p0,p1,p2,p3)))
    out.append(P[-1]); r=[out[0]];acc=0
    for a,b in zip(out,out[1:]):
        d=math.dist(a,b)
        while acc+d>=step and d>0:
            t=(step-acc)/d; a=(a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t); r.append(a); d=math.dist(a,b); acc=0
        acc+=d
    r.append(P[-1]); return r
def strands(C,amp,wave,n=3,step=2):
    S=[[] for _ in range(n)]; L=len(C)
    for i,(x,y) in enumerate(C):
        a=C[max(0,i-3)];b=C[min(L-1,i+3)];d=math.dist(a,b) or 1
        nx,ny=-(b[1]-a[1])/d,(b[0]-a[0])/d; s=i*step
        for k in range(n):
            o=amp(i/L)*math.sin(s/wave*2*math.pi+2*math.pi*k/n)*(1 if k!=1 else .9)
            S[k].append((x+nx*o,y+ny*o))
    return S
def cross(A,B):
    r=[]
    for i in range(0,len(A)-1):
        ax,ay=A[i]
        for j in range(0,len(B)-1):
            if abs(ax-B[j][0])>7 or abs(ay-B[j][1])>7: continue
            p,q,u,v=A[i],A[i+1],B[j],B[j+1]
            d=(q[0]-p[0])*(v[1]-u[1])-(q[1]-p[1])*(v[0]-u[0])
            if abs(d)<1e-9: continue
            t=((u[0]-p[0])*(v[1]-u[1])-(u[1]-p[1])*(v[0]-u[0]))/d
            w=((u[0]-p[0])*(q[1]-p[1])-(u[1]-p[1])*(q[0]-p[0]))/d
            if 0<=t<1 and 0<=w<1: r.append((i,j))
    return r
def path(P): return "M"+"L".join(f"{x:.1f} {y:.1f}" for x,y in P)
def cut(P,holes,g):
    segs=[];cur=[]
    for i,p in enumerate(P):
        if any(abs(i-h)<=g for h in holes):
            if len(cur)>1: segs.append(cur)
            cur=[]
        else: cur.append(p)
    if len(cur)>1: segs.append(cur)
    return "".join(path(s) for s in segs)
def weave(S,gap):
    holes=[[] for _ in S]; X=[]
    for a in range(len(S)):
        for b in range(a+1,len(S)):
            for i,j in cross(S[a],S[b]): X.append((i,a,b,j))
    last={}
    for i,a,b,j in sorted(X):          # over, under, over: each thread alternates
        up=not last.get(a,b%2==0)
        last[a]=up; last[b]=not up
        (holes[b] if up else holes[a]).append(j if up else i)
    return [cut(s,h,gap) for s,h in zip(S,holes)]
def cloth(x,y,w,h,nx,ny,out):
    V=[];H=[]
    for k in range(nx):
        x0=x+w*(k+.5)/nx
        V.append([(x0+7*math.sin((t/40)*5+k*.5)+ (t/40-.5)*10*math.sin(k), y+h*t/40) for t in range(41)])
    for k in range(ny):
        y0=y+h*(k+.5)/ny
        H.append([(x+w*t/40, y0+8*math.sin((t/40)*5.4+k*.6)) for t in range(41)])
    V=[spline(p) for p in V];H=[spline(p) for p in H]
    hv=[[] for _ in V];hh=[[] for _ in H]
    for a,v in enumerate(V):
        for b,q in enumerate(H):
            for i,j in cross(v,q): (hv[a] if (a+b)%2 else hh[b]).append(i if (a+b)%2 else j)
    c=["t1","t2","t3"]
    for k,(v,g) in enumerate(zip(V,hv)): out.append(f'<path class="{c[k%3]} c" d="{cut(v,g,2)}"/>')
    for k,(v,g) in enumerate(zip(H,hh)): out.append(f'<path class="{c[(k+1)%3]} c" d="{cut(v,g,2)}"/>')
def bell(t,c,w): return math.exp(-((t-c)/w)**2)
def svg(kind):
    out=[]
    if kind=="wide":
        W,H=1280,2330
        out.append('<defs><radialGradient id="g"><stop offset=".45" stop-color="#fff"/><stop offset="1" stop-color="#000"/></radialGradient><linearGradient id="f" x2="0" y2="1"><stop stop-color="#000"/><stop offset="1" stop-color="#fff"/></linearGradient><mask id="n"><rect y="330" width="1280" height="90" fill="url(#f)"/><rect y="420" width="1280" height="1910" fill="#fff"/></mask><mask id="m"><rect x="40" y="60" width="600" height="400" fill="url(#g)"/></mask></defs><g mask="url(#m)">')
        cloth(70,80,540,360,13,9,out); out.append('</g>')
        C=spline([(352,318),(330,400),(240,478),(120,540),(70,620),(110,700),(300,738),(640,700),(980,738),(1165,730),(1216,800),(1130,905),(860,935),(668,1000),(628,1130),(652,1290),(630,1430),(690,1560),(930,1590),(1140,1610),(1212,1720),(1190,1880),(1222,2020),(1212,2150),(1140,2205)])
        n=len(C); amp=lambda t: (17+26*bell(t,0,.07)+20*bell(t,.36,.06)+10*bell(t,.54,.06)+18*bell(t,.70,.05))*min(1,(1-t)*12)
        S=strands(C,amp,330)
    else:
        W,H=360,2571
        out.append('<defs><linearGradient id="g" x2="0" y2="1"><stop offset=".2" stop-color="#fff"/><stop offset="1" stop-color="#000"/></linearGradient><mask id="m"><rect width="360" height="112" fill="url(#g)"/></mask></defs><g mask="url(#m)">')
        cloth(-10,-14,380,120,12,4,out); out.append('</g>')
        P=[(322,60),(338,150),(341,290)]+[(340+(4 if k%2 else -3),290+k*150) for k in range(1,14)]+[(342,2380),(338,2450),(300,2486)]
        C=spline(P); amp=lambda t: 8*min(1,(1-t)*16)
        S=strands(C,amp,300,2)
    out.append('<g mask="url(#n)">' if kind=="wide" else '<g>')
    for k,d in enumerate(weave(S,2)): out.append(f'<path class="t{k+1}" d="{d}"/>')
    out.append('</g>')
    return f'<svg viewBox="0 0 {W} {H}" width="{W}" height="{H}" aria-hidden="true">{"".join(out)}</svg>'
CSS='''@font-face{font-family:V;src:url(Vazirmatn.woff2);font-weight:100 900}*{box-sizing:border-box;margin:0}
body{font:16px/1.9 V;background:var(--b);color:var(--i);position:relative;overflow-x:hidden}
.dark{--b:#111219;--i:#eef0f6;--m:#a7abb8;--k:#1c1f28;--l:#2c303b;--t1:#5fd3b0;--t2:#e9b872;--t3:#7f9cf5}
.light{--b:#fbfbfd;--i:#1b1c26;--m:#555a6b;--k:#fff;--l:#dfe1ea;--t1:#0f8f73;--t2:#c9812a;--t3:#4a5bd4}
svg{position:absolute;inset:0;z-index:0}path{fill:none;stroke-width:2.6;stroke-linecap:round;stroke-linejoin:round}.c{stroke-width:2.2;opacity:.62}
.t1{stroke:var(--t1)}.t2{stroke:var(--t2)}.t3{stroke:var(--t3)}
.a,.card{position:absolute;z-index:1}.card{background:var(--k);border:1px solid var(--l);border-radius:16px;padding:22px 24px}p{color:var(--m)}h1{font-size:52px;line-height:1.5}h2{font-size:27px}h3{font-size:18px}
.btn{background:var(--t1);color:#06231b;border-radius:30px;font-weight:700;display:grid;place-items:center}.light .btn{color:#fff}'''
def card(x,y,w,h,t,p,tag="h3"): return f'<div class="card" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px"><{tag}>{t}</{tag}><p>{p}</p></div>'
def at(right,y,html,w=600): return f'<div class="a" style="right:{right}px;top:{y}px;width:{w}px">{html}</div>'
T=[("میز و قفسه","اندازهٔ اتاق شما را می‌گیریم و همان را می‌سازیم."),("در و پنجره","چوب خشک، یراق خوب و نصب در محل."),("تعمیر","کار قدیمی را دوباره سرِ پا می‌کنیم.")]
G=[("۱. گفت‌وگو","می‌گویید چه می‌خواهید."),("۲. طرح","طرح و اندازه را می‌بینید."),("۳. ساخت","در کارگاه ساخته می‌شود."),("۴. نصب","می‌آوریم و نصب می‌کنیم.")]
Q=("یک قول ساده","تاریخ تحویل را اول کار می‌نویسیم. اگر عقب بیفتیم، خودمان زودتر خبر می‌دهیم.")
def wide():
    h=at(115,122,"<h1>کارگاه نمونه<br>از سفارش تا تحویل</h1><p style='margin-top:14px'>این صفحه ساختگی است و فقط برای دیدنِ تار و پود ساخته شده.</p>",520)
    h+=at(115,515,"<h2>چه می‌سازیم</h2>",300)+"".join(card(x,602,324,220,*t) for x,t in zip((842,478,114),T))
    h+=at(115,1010,"<h2>چهار گام</h2>",300)+"".join(card(x,y,470,hh,*g) for (x,y,hh),g in zip(((696,1098,172),(114,1154,116),(696,1302,172),(114,1358,116)),G))
    h+=card(288,1666,704,164,*Q,"h2")+at(126,2018,"<h2>شروع کنیم؟</h2><p style='margin-top:26px'>یک پیام بدهید؛ برای اندازه‌گیری می‌آییم.</p>",500)
    return h+'<div class="a btn" style="left:950px;top:2176px;width:204px;height:58px">درخواست اندازه‌گیری</div>',2330
def tall():
    h=at(40,120,"<h1 style='font-size:31px'>کارگاه نمونه<br>از سفارش تا تحویل</h1><p style='margin-top:10px'>این صفحه ساختگی است و فقط برای دیدنِ تار و پود ساخته شده.</p>",290)
    h+=at(40,350,"<h2>چه می‌سازیم</h2>",280)+"".join(card(20,y,296,220,*t) for y,t in zip((434,674,914),T))
    h+=at(40,1245,"<h2>چهار گام</h2>",280)+"".join(card(20,1330+136*k,296,116,*g) for k,g in enumerate(G))
    h+=card(20,1966,296,224,*Q,"h2")+at(60,2300,"<h2>شروع کنیم؟</h2><p style='margin-top:26px'>یک پیام بدهید؛ برای اندازه‌گیری می‌آییم.</p>",280)
    return h+'<div class="a btn" style="left:96px;top:2456px;width:204px;height:58px">درخواست اندازه‌گیری</div>',2571
for name,k,th in (("wide-dark","wide","dark"),("wide-light","wide","light"),("phone-light","phone","light")):
    b,H=(wide if k=="wide" else tall)()
    open(name+".html","w").write(f'<!doctype html><html lang="fa" dir="rtl"><meta charset="utf-8"><style>{CSS}</style><body class="{th}" style="height:{H}px">{svg(k)}{b}</body></html>')
