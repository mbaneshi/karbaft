# the agent's row by use: chat in the dashboard and from a chat app, old against new
import json, os, re, sqlite3, subprocess, sys, threading, time, urllib.request, collections, shutil
import sites as h

def ai(side):
    class H(h.Base):
        def do_POST(self):
            q = json.loads(self.rfile.read(int(self.headers['content-length'])))
            h.asked[side].append(q)
            users = [m for m in q['messages'] if m['role'] == 'user']
            last = q['messages'][-1]
            text = json.dumps(users[-1]['content'], ensure_ascii=False) if users else ''
            if 'خطا' in text: return self.answer(500, {'error': 'made-up failure'})
            if 'قطع' in text:
                self.close_connection = True; return
            if 'آهسته' in text: time.sleep(3)
            msg = {'role': 'assistant', 'content': 'پاسخ ساختگی'}
            if last['role'] == 'user' and 'بساز' in text:
                slug = 'p' + str(len(q['messages'])) + ('s' if 'آهسته' in text else 'f')
                args = {'data': {'slug': slug, 'title': slug, 'published': False, 'doc': {'sections': []}}}
                msg = {'role': 'assistant', 'content': None, 'tool_calls': [{'id': 't1', 'type': 'function', 'function': {'name': 'page__create', 'arguments': json.dumps(args)}}]}
            self.answer(200, {'model': 'fake', 'choices': [{'message': msg}], 'usage': {'prompt_tokens': 1, 'completion_tokens': 1, 'total_tokens': 2}})
    return H
h.ai = ai
out = {'old': [], 'new': []}
def note(s, label, r): out[s].append((label, r[0], r[1] if isinstance(r[1], str) else json.dumps(r[1], ensure_ascii=False, sort_keys=True)))

PRICES = '\n[wallet.prices]\nai_hold_rial = 50000\nmin_charge_rial = 40000\n[[wallet.prices.ai_models]]\nmodel = "*"\nprompt_per_1k_rial = 20000000\ncompletion_per_1k_rial = 20000000\n'

def topup(s, rial, ref):
    d = f'{h.S}/sites/{s}'
    r = subprocess.run([h.PROG[s], 'wallet', 'topup', '--config', d + '/site.toml', '--ref', ref, str(rial)], capture_output=True, text=True)
    out[s].append(('topup', r.returncode, r.stderr[-300:] if r.returncode else ''))

class Doors:
    def __init__(self, s, site):
        self.s, self.site = s, site
        self.token = None
    def link(self):
        c = self.site.call('POST', '/v1/bot/link-codes', {}); note(self.s, 'link code', (c[0], 'code'))
        r = self.site.call('POST', '/v1/bot/links/redeem', {'code': c[1]['code'], 'external_ref': 'made-up-chat'}, anon=True); note(self.s, 'redeem', (r[0], ''))
        self.token = r[1]['token']
    def bot(self, text, ref, conv=None):
        body = {'text': text, 'turn_ref': ref, **({'conversation_id': conv} if conv else {})}
        return self.site.call('POST', '/v1/bot/chat', body, anon=True, headers={'authorization': 'Bearer ' + self.token})[:2]
    def dash(self, text, ref=None, conv=None, **more):
        body = {'text': text, **({'turn_ref': ref} if ref else {}), **({'conversation_id': conv} if conv else {}), **more}
        return self.site.call('POST', '/v1/agent/chat', body)[:2]
    def door(self, d): return self.bot if d == 'bot' else self.dash

def conv(r): return r[1].get('conversation_id') if isinstance(r[1], dict) else None

def both_at_once(f, g, gap=0.0):
    res = [None, None]
    def run(i, fn): res[i] = fn()
    a = threading.Thread(target=run, args=(0, f)); b = threading.Thread(target=run, args=(1, g))
    a.start(); time.sleep(gap); b.start(); a.join(); b.join()
    return res

def reader(s, site):
    d = f'{h.S}/sites/{s}'
    db = sqlite3.connect(d + '/data/karb.db', timeout=10)
    db.execute('INSERT INTO roles (id, name, perms) VALUES (\'r-reader\', \'reader\', \'["agent:chat","storage:read"]\')'); db.commit(); db.close()
    r = subprocess.run([h.PROG[s], 'user', 'add', '--config', d + '/site.toml', '--username', 'reader', '--role', 'reader'], input='made-up-pass-1405\n', capture_output=True, text=True)
    out[s].append(('add reader', r.returncode, r.stderr[-200:] if r.returncode else ''))
    st, _, hd = site.raw('POST', '/v1/auth/login', {'username': 'reader', 'password': 'made-up-pass-1405'}, {})
    note(s, 'reader login', (st, '')); site.reader = hd.get('set-cookie', '').split(';')[0]

def round_(D, tag):
    s, site = D.s, D.site
    n = lambda label, r: note(s, f'{tag} {label}', r)
    calls = lambda: len(h.asked[s])
    count = lambda label, before: n(label + ' model calls', (calls() - before, ''))
    for d in ('dash', 'bot'):
        f = D.door(d)
        b = calls(); r = f('سلام', f'{tag}:{d}:1'); n(f'{d} hello', r); c = conv(r); count(f'{d} hello', b)
        b = calls(); n(f'{d} same message again', f('سلام', f'{tag}:{d}:1', c)); count(f'{d} again', b)
        b = calls(); n(f'{d} same ref no conversation', f('سلام', f'{tag}:{d}:1')); count(f'{d} again2', b)
        b = calls(); r2 = both_at_once(lambda: f('آهسته', f'{tag}:{d}:2', c), lambda: f('آهسته', f'{tag}:{d}:2', c), 0.6); n(f'{d} twice at once first', r2[0]); n(f'{d} twice at once second', r2[1]); count(f'{d} twice', b)
        b = calls(); r2 = both_at_once(lambda: f('آهسته یک', f'{tag}:{d}:3', c), lambda: f('دو', f'{tag}:{d}:4', c), 0.6); n(f'{d} two in one conversation first', r2[0]); n(f'{d} second', r2[1]); count(f'{d} two', b)
        b = calls(); n(f'{d} proposal', f('یک صفحه بساز', f'{tag}:{d}:5', c)); count(f'{d} proposal', b)
        b = calls(); n(f'{d} provider fails', f('خطا', f'{tag}:{d}:6', c)); n(f'{d} provider fails, same ref again', f('خطا', f'{tag}:{d}:6', c)); count(f'{d} fails', b)
        b = calls(); n(f'{d} provider hangs up', f('قطع', f'{tag}:{d}:7', c)); n(f'{d} after that', f('سلام', f'{tag}:{d}:8', c)); count(f'{d} hangup', b)
        # agents stopped in the middle of a turn
        b = calls()
        def stop(): time.sleep(1.2); return site.cmd('engine.pause_agents', {'on': True})[:2]
        r2 = both_at_once(lambda: f('آهسته بساز', f'{tag}:{d}:9', c), stop); n(f'{d} stopped mid-turn', r2[0]); n(f'{d} pause', r2[1]); count(f'{d} midturn', b)
        b = calls()
        n(f'{d} new while stopped', f('سلام', f'{tag}:{d}:10', c))
        n(f'{d} answered ref while stopped', f('سلام', f'{tag}:{d}:1', c))
        n(f'{d} stopped turn ref again', f('آهسته بساز', f'{tag}:{d}:9', c))
        count(f'{d} stopped', b)
        n(f'{d} resume', site.cmd('engine.pause_agents', {'on': False})[:2])
        b = calls(); n(f'{d} refused ref after resume', f('سلام', f'{tag}:{d}:10', c)); count(f'{d} resumed', b)
        if c:
            n(f'{d} history', site.call('GET', f'/v1/agent/conversations/{c}')[:2])
    n('list', site.call('GET', '/v1/agent/conversations')[:2])

def put_body(got, **v):
    if 'value' in got: return {**{k: got[k] for k in got if k == 'version'}, 'value': {**got['value'], **v}}
    return {**got, **v}

import zlib, struct
def chunk(t, d): return struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
PNG = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', 32, 32, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress((b'\x00' + b'\x80' * 96) * 32)) + chunk(b'IEND', b'')

def upload(D, name, chat, data=b'made-up document text'):
    r = urllib.request.Request(D.site.base + f'/v1/storage/small?filename={name}' + ('&subject=chat' if chat else ''), method='POST', data=data,
        headers={'host': 'by-use.localhost', 'origin': 'http://by-use.localhost', 'content-type': 'image/png' if name.endswith('.png') else 'application/octet-stream', 'cookie': D.site.cookie})
    with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(r, timeout=30) as x: return json.loads(x.read())['id']

def files(D, tag):
    n = lambda label, r: note(D.s, f'{tag} {label}', r)
    mine = upload(D, 'mine.txt', True); site_file = upload(D, 'site.txt', False)
    png = None
    b = len(h.asked[D.s])
    for label, more in [('chat file', {'document': mine}), ('site file', {'document': site_file}), ('no such file', {'document': '00000000-0000-0000-0000-000000000000'}),
                        ('one picture', {'attachments': [site_file]}), ('three pictures', {'attachments': ['a', 'b', 'c']}), ('page context missing', {'context': {'type': 'page', 'id': 'none'}})]:
        n(label, D.dash('بخوان', None, None, **more))
    n('file model calls', (len(h.asked[D.s]) - b, ''))
    pg = D.site.cmd('page.create', {'data': {'slug': f'ctx-{tag.replace("+", "-")}', 'title': 'صفحهٔ آزمون', 'published': False, 'doc': {'sections': []}}}); n('make page', pg[:2])
    b = len(h.asked[D.s]); r = D.dash('این صفحه', None, None, context={'type': 'page', 'id': pg[1].get('id')}); n('page context', r); n('page context model calls', (len(h.asked[D.s]) - b, ''))
    if conv(r): n('page context history', D.site.call('GET', f'/v1/agent/conversations/{conv(r)}')[:2])
    pic = upload(D, 'p.png', False, PNG)
    cur = D.site.call('GET', '/v1/settings/ai'); n('ai get', cur[:2])
    val = cur[1].get('value', cur[1]) if isinstance(cur[1], dict) else {}
    for on in (True, False):
        n(f'pictures {on}', D.site.call('PUT', '/v1/settings/ai', put_body(D.site.call('GET', '/v1/settings/ai')[1], mode='online', pictures=on))[:2])
        b = len(h.asked[D.s]); n(f'picture turn {on}', D.dash('عکس', None, None, attachments=[pic])); n(f'picture model calls {on}', (len(h.asked[D.s]) - b, ''))
    other = D.site.reader
    mine2 = upload(D, 'own.txt', True)
    for label, more in [('reader chat file of owner', {'document': mine2}), ('reader site file', {'document': site_file})]:
        b = len(h.asked[D.s]); n(label, D.site.call('POST', '/v1/agent/chat', {'text': 'بخوان', **more}, anon=True, headers={'cookie': other})[:2]); n(label + ' model calls', (len(h.asked[D.s]) - b, ''))
    b = len(h.asked[D.s]); r = D.dash('بخوان', f'{tag.replace("+", "-")}:doc', None, document=mine); n('document turn', r); n('document turn again', D.dash('بخوان', f'{tag.replace("+", "-")}:doc', conv(r), document=mine)); n('doc model calls', (len(h.asked[D.s]) - b, ''))
    if conv(r): n('document history', D.site.call('GET', f'/v1/agent/conversations/{conv(r)}')[:2])

def tables(s):
    db = sqlite3.connect(f'file:{h.S}/sites/{s}/data/karb.db?mode=ro', uri=True)
    got = {}
    for (t,) in db.execute("select name from sqlite_master where type='table' order by 1").fetchall():
        if re.search('_(data|idx|docsize|config|content)$', t) or t == 'sqlite_sequence' or 'fts' in t: continue
        got[t] = [json.dumps([x if not isinstance(x, bytes) else 'BLOB' for x in row], ensure_ascii=False, default=str) for row in db.execute(f'select * from "{t}"')]
    return got

def wipe(t):
    t = re.sub(r'[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}', 'ID', t)
    t = re.sub(r'\d{4}-\d\d-\d\d[T ]\d\d:\d\d:\d\d(\.\d+)?(Z|\+\d\d:\d\d)?', 'TIME', t)
    t = re.sub(r'\$argon2[^"\\]+', 'HASH', t)
    t = re.sub(r'\b[0-9a-f]{12,}\b', 'HEX', t)
    t = re.sub(r'karb_[A-Za-z0-9_\-]{16,}|[A-Za-z0-9_\-]{40,}', 'KEY', t)
    t = re.sub(r'"code": "[A-Z0-9]+-\d+"', '"code": "CODE"', t)
    return re.sub(r'"(latency_ms|duration_ms)\\?": ?\d+', r'"\1": N', t)

servers = False
def pair(extra):
    global servers
    if not servers:
        h.serve(h.AI, h.ai('old')); h.serve(h.AI + 1, h.ai('new')); servers = True
    return {s: h.Site(s, extra) for s in ('old', 'new')}

dumps = collections.defaultdict(dict)
def finish(phase, sites):
    for s, site in sites.items():
        for p in ('/v1/changesets', '/v1/inbox'):
            note(s, f'{phase} owner {p}', site.call('GET', p)[:2])
        site.stop()
        dumps[phase][s] = tables(s)
        log = open(f'{h.S}/sites/{s}/serve.log').read()
        log = re.sub(r'\x1b\[[0-9;]*m', '', log)
        dumps[phase][s]['(server log)'] = [l for l in log.split('\n') if re.search(r'WARN|ERROR|panic', l)]

def phase_main():
    sites = pair(PRICES)
    try:
        for s, site in sites.items():
            D = Doors(s, site); D.link()
            reader(s, site)
            note(s, 'bot without a wallet', D.bot('سلام', 'w:1'))
            topup(s, 100_000_000, 'seed')
            round_(D, 'kernel')
            files(D, 'kernel')
            note(s, 'engine on', site.cmd('engine.assistant.set', {'on': True})[:2])
            round_(D, 'engine')
            files(D, 'engine')
            note(s, 'documents on', site.cmd('engine.documents.set', {'on': True})[:2])
            files(D, 'engine+documents')
            r = D.bot('سلام', 'sw:1'); note(s, 'engine turn before switch off', r)
            note(s, 'engine off', site.cmd('engine.assistant.set', {'on': False})[:2])
            b = len(h.asked[s])
            note(s, 'engine turn replayed with engine off', D.bot('سلام', 'sw:1', conv(r)))
            r2 = D.dash('سلام', 'sw:2'); note(s, 'engine off dash', r2)
            note(s, 'switch model calls', (len(h.asked[s]) - b, ''))
            for mode in ('off', 'local_only', 'online'):
                note(s, f'ai {mode}', site.call('PUT', '/v1/settings/ai', put_body(site.call('GET', '/v1/settings/ai')[1], mode=mode, pictures=False))[:2])
                b = len(h.asked[s])
                note(s, f'ai {mode} dash', D.dash('سلام', f'ai:{mode}:d')); note(s, f'ai {mode} bot', D.bot('سلام', f'ai:{mode}:b'))
                note(s, f'ai {mode} model calls', (len(h.asked[s]) - b, ''))
    finally:
        finish('main', sites)

def phase_budget():
    sites = pair(PRICES)
    try:
        for s, site in sites.items():
            D = Doors(s, site); D.link(); topup(s, 130_000, 'small')
            for engine in (False, True):
                site.cmd('engine.assistant.set', {'on': engine})
                b = len(h.asked[s])
                for i in range(4):
                    note(s, f'budget engine={engine} dash {i}', D.dash('سلام', f'b{int(engine)}:d{i}'))
                    note(s, f'budget engine={engine} bot {i}', D.bot('سلام', f'b{int(engine)}:b{i}'))
                note(s, f'budget engine={engine} old ref again', D.bot('سلام', f'b{int(engine)}:b0'))
                note(s, f'budget engine={engine} model calls', (len(h.asked[s]) - b, ''))
                if not engine: topup(s, 100_000, 'again')
    finally:
        finish('budget', sites)

phase_main(); phase_budget()
json.dump({'out': out, 'dumps': dumps, 'asked': h.asked}, open(h.S + '/result.json', 'w'), ensure_ascii=False)
a, b = out['old'], out['new']
diff = [(x, y) for x, y in zip(a, b) if (x[0], x[1], wipe(x[2])) != (y[0], y[1], wipe(y[2]))]
print('steps', len(a), len(b), 'different', len(diff))
for x, y in diff[:25]: print('--', x[0], x[1], wipe(x[2])[:200], '\n   new', y[1], wipe(y[2])[:200])
for ph, d in dumps.items():
    for t in sorted(set(d['old']) | set(d['new'])):
        x = collections.Counter(wipe(r) for r in d['old'].get(t, [])); y = collections.Counter(wipe(r) for r in d['new'].get(t, []))
        if x != y: print('== table', ph, t, len(d['old'].get(t, [])), len(d['new'].get(t, [])), '| old only:', list((x - y))[:2].__str__()[:300], '| new only:', list((y - x))[:2].__str__()[:300])
    print(ph, 'tables', len(d['old']), 'rows', sum(map(len, d['old'].values())), sum(map(len, d['new'].values())))
x = sorted(wipe(json.dumps(q, ensure_ascii=False, sort_keys=True)) for q in h.asked['old']); y = sorted(wipe(json.dumps(q, ensure_ascii=False, sort_keys=True)) for q in h.asked['new'])
print('model requests', len(x), len(y), 'same' if x == y else 'DIFFER')
