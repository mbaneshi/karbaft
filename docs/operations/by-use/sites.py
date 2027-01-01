# two sites, the same made-up config, the same stand-ins; used by the comparisons
import json, os, subprocess, threading, time, urllib.request, urllib.error, shutil, itertools, re
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
S = os.environ.get('BY_USE_WORK', '/tmp/by-use-sites')
PROG = {'old': os.environ['OLD_KARB'], 'new': os.environ['NEW_KARB']}
PORT = {'old': 18191, 'new': 18192}; REC = {'old': 18291, 'new': 18292}; AI = 18196
asked = {'old': [], 'new': []}; recorded = {'old': [], 'new': []}
def serve(port, handler):
    s = ThreadingHTTPServer(('127.0.0.1', port), handler); threading.Thread(target=s.serve_forever, daemon=True).start(); return s
class Base(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def answer(self, code, obj):
        b = json.dumps(obj).encode(); self.send_response(code); self.send_header('content-type', 'application/json'); self.send_header('content-length', str(len(b))); self.end_headers(); self.wfile.write(b)
def ai(side):
    class H(Base):
        def do_POST(self):
            q = json.loads(self.rfile.read(int(self.headers['content-length']))); asked[side].append(q)
            last = q['messages'][-1]; msg = {'role': 'assistant', 'content': 'پیشنهاد آماده است.'}
            if last['role'] == 'user' and 'بساز' in last['content']:
                slug = 'p' + str(len(q['messages']))
                args = {'data': {'slug': slug, 'title': 'صفحهٔ ' + slug, 'published': False, 'doc': {'sections': []}}}
                msg = {'role': 'assistant', 'content': None, 'tool_calls': [{'id': 't' + slug, 'type': 'function', 'function': {'name': 'page__create', 'arguments': json.dumps(args, ensure_ascii=False)}}]}
            self.answer(200, {'model': 'fake', 'choices': [{'message': msg}], 'usage': {'prompt_tokens': 1, 'completion_tokens': 1}})
    return H
def rec(side):
    class H(Base):
        def go(self):
            n = int(self.headers.get('content-length') or 0); body = self.rfile.read(n).decode() if n else ''
            recorded[side].append({'method': self.command, 'path': self.path, 'headers': sorted(k.lower() for k in self.headers), 'body': body})
            self.answer(404, {'error': 'recording server'})
        do_GET = do_POST = do_PUT = do_DELETE = go
    return H
class Site:
    def __init__(self, side, extra=''):
        self.side = side; self.base = f'http://127.0.0.1:{PORT[side]}'; d = f'{S}/sites/{side}'
        shutil.rmtree(d, ignore_errors=True); os.makedirs(d + '/data')
        cfg = f'{d}/site.toml'
        open(cfg, 'w').write(f'data_dir = "{d}/data"\nbind = "127.0.0.1:{PORT[side]}"\nbase_url = "http://by-use.localhost/"\ntrust_proxy = true\ndashboard_languages = ["fa", "en", "pt"]\n\n[[ai]]\nid = "fake"\napi_base = "http://127.0.0.1:{AI + (side == "new")}/v1"\nmodel = "fake"\nlocal = true\n' + extra.replace('{REC}', str(REC[side])).replace('{D}', d))
        env = {k: v for k, v in os.environ.items() if 'proxy' not in k.lower()}
        run = lambda *a, **k: subprocess.run([PROG[side], *a], env=env, capture_output=True, text=True, **k)
        run('migrate', '--config', cfg, check=True)
        run('user', 'create-owner', '--config', cfg, '--setup-link', 'owner', check=True)
        run('user', 'set-password', '--config', cfg, '--username', 'owner', input='made-up-pass-1405\n', check=True)
        self.log = open(d + '/serve.log', 'w')
        self.p = subprocess.Popen([PROG[side], 'serve', '--config', cfg], env=env, stdout=self.log, stderr=self.log)
        for _ in range(120):
            try:
                if self.call('GET', '/healthz', anon=True)[0] == 200: break
            except OSError: pass
            time.sleep(.25)
        else: raise SystemExit(f'{side} does not answer: ' + open(d + '/serve.log').read()[-2000:])
        self.cookie = None
        s, _, h = self.raw('POST', '/v1/auth/login', {'username': 'owner', 'password': 'made-up-pass-1405'}, {})
        assert s in (200, 204), s
        self.cookie = h['set-cookie'].split(';')[0]
    def raw(self, method, path, body=None, headers=None):
        h = {'host': 'by-use.localhost', **(headers or {})}
        if method != 'GET': h.setdefault('origin', 'http://by-use.localhost')
        if body is not None: h['content-type'] = 'application/json'
        r = urllib.request.Request(self.base + path, method=method, headers=h, data=None if body is None else json.dumps(body).encode())
        op = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect)
        try:
            with op.open(r, timeout=60) as x: return x.status, x.read(), {k.lower(): v for k, v in x.headers.items()}
        except urllib.error.HTTPError as e: return e.code, e.read(), {k.lower(): v for k, v in e.headers.items()}
    def call(self, method, path, body=None, anon=False, headers=None):
        h = dict(headers or {})
        if not anon and getattr(self, 'cookie', None) and 'authorization' not in h: h['cookie'] = self.cookie
        s, b, hd = self.raw(method, path, body, h)
        try: b = json.loads(b)
        except ValueError: b = b.decode('utf-8', 'replace')
        return s, b, hd
    def cmd(self, name, input): return self.call('POST', '/v1/commands/' + name, input)
    def stop(self): self.p.terminate(); self.p.wait(30)
class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *a): return None
ids = {}
def norm(text):
    seen = {}
    def sub(m): return seen.setdefault(m.group(0), f'ID{len(seen)}')
    text = re.sub(r'[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}', sub, text)
    text = re.sub(r'\d{4}-\d\d-\d\d[T ]\d\d:\d\d:\d\d(\.\d+)?(Z|\+\d\d:\d\d)?', 'TIME', text)
    text = re.sub(r'karb_[A-Za-z0-9_\-]{20,}', 'KEY', text)
    text = re.sub(r'\b[0-9a-f]{32,}\b', 'HEX', text)
    return re.sub(r'"(latency_ms)": ?\d+', r'"\1": N', text)
def both(extra=''):
    serve(AI, ai('old')); serve(AI + 1, ai('new'))
    for s in REC: serve(REC[s], rec(s))
    return {s: Site(s, extra) for s in ('old', 'new')}
