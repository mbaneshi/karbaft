import json, re, html, urllib.request, subprocess, tempfile, time, sys
from pathlib import Path
exec(open('orders.py').read().split('results = []')[0].replace("Path(__file__).resolve().parent", "Path('.').resolve()"))
ports = {l.split()[0]: l.split()[2] for l in open('etc/instances') if l.strip()}
opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
def get(port, path):
    try:
        with opener.open(f"http://127.0.0.1:{port}{urllib.request.quote(path)}", timeout=15) as r: return r.status, r.read().decode()
    except urllib.error.HTTPError as e: return e.code, ''
def parts(h):
    f = lambda rx: ' '.join(re.findall(rx, h, re.S))
    return {'title': f(r'<title>(.*?)</title>'), 'header': f(r'<nav class="site-nav.*?</nav>'), 'footer': f(r'<footer.*?</footer>'),
            'description': f(r'<meta (?:name|property)="(?:og:)?description"[^>]*>'), 'og': f(r'<meta property="og:[^>]*>'), 'data': f(r'<script type="application/ld\+json">(.*?)</script>')}
# the unordered sample, served on a spare port
sample = {}
for t in SITES:
    d = Path(tempfile.mkdtemp()); c = d/'c.toml'
    c.write_text(f'data_dir = "{d}/d"\nbind = "127.0.0.1:18990"\nbase_url = "https://sample.test/"\n')
    b = str(R/'target/debug/karb')
    subprocess.run([b, 'pack', 'apply', '--config', str(c), '--pack', str(R/f'showcases/showcase-{t}')], check=True, capture_output=True)
    p = subprocess.Popen([b, 'serve', '--config', str(c)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for _ in range(50):
        try: sample[t] = get(18990, '/')[1]; break
        except OSError: time.sleep(.2)
    p.kill(); p.wait()
DEFAULT = {'cafe': ['چهارسو', 'شهر نمونه', 'خیابان نمونه', '0900-000-0000'], 'guesthouse': ['Blue Door', 'the old town', 'Sample Lane', '+98 900 000 0000'],
           'gym': ['آهن‌سرا', 'شهر نمونه', 'خیابان نمونه', '0900-000-0000'], 'plants': ['گلخانهٔ برگ', 'شهر نمونه', 'بلوار نمونه', '0900-000-0000'],
           'translator': ['البيان', 'المدينة النموذجية', 'شارع النموذج', '0900-000-0000']}
SAMPLEWORDS = r'[^<>"]*(?:نمونه|ساختگی|[Ss]ample|invented|تجريبي|نسج الخيال)[^<>"]*'
table = []
for t, (lang, det, name, long_, short) in SITES.items():
    for kind, n in (('main', name), ('long', long_), ('short', short)):
        port = ports[f"{t[:8]}-{kind}"]
        paths = ['/']
        if t == 'plants':
            _, pr = get(port, '/products'); paths += ['/products'] + sorted(set(re.findall(r'href="(/products/[a-z0-9-]+)"', pr)))
        pages = {p: get(port, p) for p in paths}
        allh = html.unescape(' '.join(b for _, b in pages.values()))
        visible = re.sub(r'<(script|style|svg)\b(?![^>]*ld\+json).*?</\1>', ' ', allh, flags=re.S)
        fails = []
        bad = [p for p, (c, _) in pages.items() if c != 200]
        if bad: fails.append(f'not 200: {bad}')
        if '{{' in visible: fails.append('{{ left')
        d = DEFAULT[t]
        keys = d if kind != 'short' else [d[0], d[3]]
        left = [w for w in keys if w in visible]
        if left: fails.append('default left: ' + ', '.join(left))
        a, o = parts(html.unescape(sample[t])), parts(html.unescape(pages['/'][1]))
        missing = [k for k in a if d[0] in a[k] and n not in o[k]]
        if missing: fails.append('name missing from ' + ', '.join(missing))
        dname = d[0]
        if html.unescape(sample[t]).count(dname) > html.unescape(pages['/'][1]).count(n): fails.append(f'name count {html.unescape(pages["/"][1]).count(n)} < {html.unescape(sample[t]).count(dname)}')
        empty = re.findall(r'<(li|p|address|h[1-6]|dd|dt|button|bdi)\b[^>]*>\s*</\1>', visible)
        if empty: fails.append(f'empty {sorted(set(empty))}')
        dead = re.findall(r'href="(?:#|tel:|mailto:|)"', visible)
        ids = set(re.findall(r'\bid="([^"]+)"', visible))
        anchors = [x for x in re.findall(r'href="/?#([^"]+)"', visible) if x not in ids]
        if dead or anchors: fails.append(f'dead links {dead} {anchors}')
        words = sorted(set(w.strip() for w in re.findall('>(' + SAMPLEWORDS + ')<', visible)))
        phone_shown = det['phone'] in visible
        table.append((f'{t} {kind}', len(pages), 'none' if not fails else '; '.join(fails), words, phone_shown, sorted(k for k, v in a.items() if d[0] in v)))
for row in table: print(row[0], '| pages', row[1], '| failed:', row[2], '| phone shown', row[4], '| name regions', row[5])
print('--- sample wording still served on ordered sites (main orders)')
for row in table:
    if row[0].endswith('main'): print(row[0], row[3])

print('--- ordered details seen on the served pages (main orders)')
fa = str.maketrans('0123456789', '۰۱۲۳۴۵۶۷۸۹')
for t, (lang, det, name, long_, short) in SITES.items():
    paths = ['/']
    h = html.unescape(get(ports[f"{t[:8]}-main"], '/')[1])
    v = re.sub(r'<(script|style|svg)\b.*?</\1>', ' ', h, flags=re.S)
    print(t, {k: (x in v or x.translate(fa) in v) for k, x in det.items()}, 'ld+json' in h, 'og:' in h)
