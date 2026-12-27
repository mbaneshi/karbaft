"""Black-box harness of the acceptance tests: a site served by a built `karb`, spoken to over HTTP.
Same file for both sides. KARB = the program under test, PRISTINE = that side's untouched program."""
import json, os, socket, subprocess, tempfile, time, urllib.request, urllib.error
KARB = os.environ.get('KARB'); PRISTINE = os.environ.get('PRISTINE'); TREE = os.environ.get('TREE')
PW = 'measure-' + str(os.getpid()) + '-pass'

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *a, **k): return None

class Site:
    def __init__(self, karb=None, dir=None, toml=''):
        self.karb = karb or KARB; self.dir = dir or tempfile.mkdtemp(dir='/dev/shm'); self.p = None; self.cookie = None
        s = socket.socket(); s.bind(('127.0.0.1', 0)); self.port = s.getsockname()[1]; s.close()
        self.cfg = self.dir + '/site.toml'
        open(self.cfg, 'w').write(f'data_dir = "{self.dir}/data"\nbind = "127.0.0.1:{self.port}"\nbase_url = "http://127.0.0.1:{self.port}/"\n{toml}')
        os.makedirs(self.dir + '/data', exist_ok=True)
    def cli(self, *a, ok=True, stdin=None):
        r = subprocess.run([self.karb, *a, '--config', self.cfg], capture_output=True, text=True, input=stdin)
        if ok and r.returncode: raise SystemExit(f'FAIL: karb {a}: {r.stdout[-400:]} {r.stderr[-800:]}')
        return r
    def start(self, admin=True):
        self.cli('migrate')
        self.p = subprocess.Popen([self.karb, 'serve', '--config', self.cfg], stdout=open(self.dir + '/log', 'a'), stderr=subprocess.STDOUT)
        for _ in range(200):
            if self.p.poll() is not None: raise SystemExit('FAIL: the program stopped: ' + open(self.dir + '/log').read()[-800:])
            try: urllib.request.urlopen(f'http://127.0.0.1:{self.port}/healthz'); break
            except urllib.error.HTTPError: break
            except OSError: time.sleep(.1)
        if admin: self.login()
        return self
    def login(self):
        self.cli('user', 'add', '--username', 'admin', '--role', 'admin', ok=False, stdin=PW + '\n')
        c, h, b = self.raw('POST', '/v1/auth/login', {'username': 'admin', 'password': PW})
        assert c == 204, ('login', c, b); self.cookie = h['set-cookie'].split(';')[0]
    def stop(self):
        if self.p: self.p.terminate(); self.p.wait(); self.p = None
    def raw(self, method, path, body=None, headers=None):
        h = {'content-type': 'application/json', **(headers or {})}
        if self.cookie and 'authorization' not in h: h['cookie'] = self.cookie
        r = urllib.request.Request(f'http://127.0.0.1:{self.port}{path}', method=method, headers=h, data=None if body is None else json.dumps(body).encode())
        try: x = urllib.request.build_opener(NoRedirect).open(r)
        except urllib.error.HTTPError as e: x = e
        t = x.read().decode('utf8', 'replace')
        return x.status, {k.lower(): v for k, v in x.headers.items()}, t
    def api(self, method, path, body=None):
        c, _, t = self.raw(method, path, body)
        try: return c, json.loads(t)
        except ValueError: return c, t
    def new(self, type_, data):
        c, b = self.api('POST', f'/v1/entities/{type_}', {'data': data}); assert c in (200, 201), (type_, c, b); return b
    def run(self, name, body): return self.api('POST', f'/v1/commands/{name}', body)
    def on(self, *modules):
        for m in modules:
            c, b = self.run('modules.set_enabled', {'module': m, 'enabled': True}); assert c == 200, (m, c, b)

FAILED = []
def check(name, ok, seen=''):
    print(('ok    ' if ok else 'FAIL  ') + name + ('' if ok else f'   <- {str(seen)[:300]}')); ok or FAILED.append(name)
def end():
    print('PASSED' if not FAILED else f'NOT FINISHED: {len(FAILED)} failed'); raise SystemExit(bool(FAILED))
def pristine_site(fill=None):
    """A site made and used by the side's untouched program; returns its folder."""
    s = Site(karb=PRISTINE).start()
    if fill: fill(s)
    s.stop(); return s.dir
def built(text):
    """Whether the dashboard built from TREE holds this text (green.sh builds it)."""
    for d, _, fs in os.walk(TREE + '/web/dashboard/build'):
        for f in fs:
            if f.endswith(('.js', '.html', '.json')) and text in open(os.path.join(d, f), encoding='utf8', errors='replace').read(): return True
    return False
def module(s, id):
    return next((m for m in s.api('GET', '/v1/modules')[1] if m['id'] == id), None)
def entity(s, type_):
    return next((e for m in s.api('GET', '/v1/modules')[1] for e in m['entities'] if e['type'] == type_), None)
def events(s):
    import sqlite3
    db = [os.path.join(s.dir, 'data', f) for f in os.listdir(s.dir + '/data') if f.endswith('.db')][0]
    c = sqlite3.connect(f'file:{db}?mode=ro', uri=True); return c
