# the morning brief by use: old against new, and one data folder handed between two programs
import json, os, sqlite3, subprocess, sys, time, shutil, collections, re, threading, datetime, zoneinfo
import sites as h

PROG = {'old': os.environ['OLD_KARB'], 'new': os.environ['NEW_KARB']}
THIRD = os.environ['THIRD_KARB']          # v0.18.58
REC = {'old': 18391, 'new': 18392}; PORT = {'old': 18381, 'new': 18382}; AI = 18386
sent = {'old': [], 'new': []}; mode = {'old': 'ok', 'new': 'ok'}
out = {'old': [], 'new': []}

def rec(side):
    class H(h.Base):
        def do_POST(self):
            n = int(self.headers.get('content-length') or 0); body = self.rfile.read(n).decode()
            sent[side].append({'path': self.path, 'body': body})
            if mode[side] == 'fail': return self.answer(500, {'ok': False})
            if mode[side] == 'slow': time.sleep(6)
            if '/sms/' in self.path or '/verify/' in self.path:
                return self.answer(200, {'return': {'status': 200, 'message': 'ok'}, 'entries': [{'messageid': len(sent[side])}]})
            self.answer(200, {'ok': True, 'result': {'message_id': len(sent[side])}})
    return H
def ai(side):
    class H(h.Base):
        def do_POST(self):
            q = json.loads(self.rfile.read(int(self.headers['content-length'])))
            msg = {'role': 'assistant', 'content': 'پاسخ'}
            if q['messages'][-1]['role'] == 'user':
                args = {'data': {'slug': 'made-up', 'title': 'made up', 'published': False, 'doc': {'sections': []}}}
                msg = {'role': 'assistant', 'content': None, 'tool_calls': [{'id': 't', 'type': 'function', 'function': {'name': 'page__create', 'arguments': json.dumps(args)}}]}
            self.answer(200, {'model': 'fake', 'choices': [{'message': msg}], 'usage': {'prompt_tokens': 1, 'completion_tokens': 1}})
    return H

def zone_at(hour):
    """A fixed zone in which the local hour is `hour` now."""
    utc = datetime.datetime.now(datetime.UTC).hour
    off = (hour - utc + 12) % 24 - 12
    return 'Etc/UTC' if off == 0 else f'Etc/GMT{-off:+d}'

def now_local(tz): return datetime.datetime.now(zoneinfo.ZoneInfo(tz))

class Site(h.Site):
    def __init__(self, side, name, channels='bale sms', tz='Asia/Tehran', prog=None):
        self.side = side; self.tz = tz; self.base = f'http://127.0.0.1:{PORT[side]}'; self.d = f'{h.S}/sites/{name}-{side}'
        shutil.rmtree(self.d, ignore_errors=True); os.makedirs(self.d + '/data')
        self.cfg = f'{self.d}/site.toml'; self.channels = channels; self.prog = prog or PROG[side]; self.p = None
        self.write()
        self.run('migrate', check=True)
        self.run('user', 'create-owner', '--setup-link', 'owner', check=True)
        self.run('user', 'set-password', '--username', 'owner', input='made-up-pass-1405\n', check=True)
        self.start()
    def write(self):
        c = (f'data_dir = "{self.d}/data"\nbind = "127.0.0.1:{PORT[self.side]}"\nbase_url = "http://by-use.localhost/"\ntrust_proxy = true\ntimezone = "{self.tz}"\n'
             f'\n[[ai]]\nid = "fake"\napi_base = "http://127.0.0.1:{AI}/v1"\nmodel = "fake"\nlocal = true\n')
        if 'bale' in self.channels: c += f'\n[bale]\ntoken = "made:token"\napi_base = "http://127.0.0.1:{REC[self.side]}/"\n'
        if 'sms' in self.channels:
            open(self.d + '/sms.key', 'w').write('madeupkey\n'); os.chmod(self.d + '/sms.key', 0o600)
            c += f'\n[[sms]]\nprovider = "kavenegar"\nkey_file = "{self.d}/sms.key"\napi_base = "http://127.0.0.1:{REC[self.side]}/"\n'
        open(self.cfg, 'w').write(c)
    env = {k: v for k, v in os.environ.items() if 'proxy' not in k.lower()}
    def run(self, *a, **k): return subprocess.run([self.prog, *a, '--config', self.cfg], env=self.env, capture_output=True, text=True, **k)
    def start(self, prog=None):
        self.prog = prog or self.prog
        self.log = open(self.d + '/serve.log', 'a')
        self.p = subprocess.Popen([self.prog, 'serve', '--config', self.cfg], env=self.env, stdout=self.log, stderr=self.log)
        for _ in range(120):
            if self.p.poll() is not None: break
            try:
                if self.call('GET', '/healthz', anon=True)[0] == 200: break
            except OSError: pass
            time.sleep(.25)
        if self.p.poll() is not None:
            self.p = None; return 'did not start: ' + re.sub(r'\x1b\[[0-9;]*m', '', open(self.d + '/serve.log').read())[-300:]
        self.cookie = self.login('owner'); return 'started'
    def login(self, who):
        s, _, hd = self.raw('POST', '/v1/auth/login', {'username': who, 'password': 'made-up-pass-1405'}, {})
        assert s in (200, 204), (who, s)
        return hd['set-cookie'].split(';')[0]
    def stop(self, kill=False):
        if self.p:
            (self.p.kill if kill else self.p.terminate)(); self.p.wait(30); self.p = None
    def db(self, sql, *a):
        c = sqlite3.connect(self.d + '/data/karb.db', timeout=20)
        try:
            r = c.execute(sql, a).fetchall(); c.commit(); return r
        finally: c.close()
    def job(self, word):
        """Makes the job due now and waits until it has finished again."""
        row = self.db("select name, last_finished_at from job_state where name like ?", f'%{word}')
        if not row: return 'no such job'
        name, before = row[0]
        self.db("update job_state set next_due_at = '2000-01-01T00:00:00.000000Z' where name = ?", name)
        for _ in range(240):
            time.sleep(.25)
            after, outcome = self.db('select last_finished_at, last_outcome from job_state where name = ?', name)[0]
            if after != before: return outcome
        return 'the job did not run'
    def settings(self, group, **value):
        s, got, _ = self.call('GET', f'/v1/settings/{group}')
        return self.call('PUT', f'/v1/settings/{group}', {'version': got['version'], 'value': {**got['value'], **value}})[:2]

def note(site, label, value):
    out[site.side].append((label, value if isinstance(value, str) else json.dumps(value, ensure_ascii=False, sort_keys=True)))

def tick(site, label):
    """One round: the brief job, then the outbox's, and what left."""
    before = len(sent[site.side])
    note(site, label + ' brief job', site.job('brief.send'))
    note(site, label + ' outbox job', site.job('outbox.send'))
    note(site, label + ' messages', [(re.sub(r'madeupkey|made:token', 'KEY', m['path']), m['body']) for m in sent[site.side][before:]])
    note(site, label + ' brief events', site.db("select entity_id, event, json_extract(after,'$.date'), json_extract(after,'$.lines'), json_extract(after,'$.inbox') from event_log where entity_type='brief' order by rowid"))
    note(site, label + ' outbox', site.db('select channel, status, attempts from outbox order by rowid'))

def home(site, label): note(site, label + ' home', site.call('GET', '/v1/brief')[:2])

def lively(site):
    day = now_local(site.tz).date().isoformat()
    note(site, 'make task', site.cmd('work_task.create', {'data': {'title': 'کار ساختگی', 'due': day}})[0].__str__())
    r = site.call('POST', '/v1/agent/chat', {'text': 'بساز'}); note(site, 'make proposal', [r[0], bool(r[1].get('changeset_id'))])

def on(site, **more):
    site.settings('notify', **({'bale_chat_id': '777'} if 'bale' in site.channels else {}), **({'sms_phone': '09120000000'} if 'sms' in site.channels else {}))
    note(site, 'brief on', site.settings('brief', enabled=True, **{'hour': now_local(site.tz).hour, 'quiet_line': False, **more}))

def scenario(side):
    def site(name, **k): return Site(side, name, **k)
    # 1: the ordinary morning
    s = site('main'); lively(s)
    s.settings('notify', bale_chat_id='777', sms_phone='09120000000')
    tick(s, 'off'); home(s, 'off')
    on(s); home(s, 'due')
    tick(s, 'first'); tick(s, 'second run'); home(s, 'after it left')
    s.stop(); note(s, 'restart', s.start()); tick(s, 'after restart')
    h_ = now_local(s.tz).hour
    for other in ((h_ - 1) % 24, (h_ - 2) % 24, (h_ + 1) % 24, h_):
        note(s, f'hour {other - h_:+d}', s.settings('brief', hour=other)); tick(s, f'hour {other - h_:+d}')
    note(s, 'off then on', s.settings('brief', enabled=False)); home(s, 'switched off'); tick(s, 'switched off'); s.settings('brief', enabled=True); tick(s, 'on again')
    # who may change and read
    for role in ('writer', 'reader-made-up'):
        r = s.run('user', 'add', '--username', 'u-' + role.split('-')[0], '--role', role.split('-')[0], input='made-up-pass-1405\n')
        note(s, f'add {role}', str(r.returncode))
        if r.returncode: continue
        c = {'cookie': s.login('u-' + role.split('-')[0])}
        note(s, role + ' get settings', s.call('GET', '/v1/settings/brief', anon=True, headers=c)[:2])
        cur = s.call('GET', '/v1/settings/brief')[1]
        note(s, role + ' put settings', s.call('PUT', '/v1/settings/brief', {'version': cur['version'], 'value': {**cur['value'], 'hour': 3}}, anon=True, headers=c)[:2])
        note(s, role + ' home', s.call('GET', '/v1/brief', anon=True, headers=c)[:2])
    note(s, 'anon home', s.call('GET', '/v1/brief', anon=True)[:2])
    note(s, 'bad hour', s.settings('brief', hour=24))
    s.stop()
    # outside the window
    s = site('later'); lively(s); on(s, hour=(now_local(s.tz).hour + 2) % 24); tick(s, 'not yet'); note(s, 'x', s.settings('brief', hour=(now_local(s.tz).hour - 3) % 24)); tick(s, 'window gone'); home(s, 'window gone'); s.stop()
    # quiet mornings
    for name, channels, quiet in (('quiet', 'bale sms', False), ('quietline', 'bale sms', True), ('quietsms', 'sms', True)):
        s = site(name, channels=channels); on(s, quiet_line=quiet); tick(s, name); tick(s, name + ' again'); lively(s); tick(s, name + ' then something waits'); home(s, name); s.stop()
    # which channel, and none
    for name, channels in (('smsonly', 'sms'), ('baleonly', 'bale'), ('none', '')):
        s = site(name, channels=channels); lively(s)
        s.settings('notify', sms_phone='09120000000', **({'bale_chat_id': '777'} if 'bale' in channels else {})); s.settings('brief', enabled=True, hour=now_local(s.tz).hour)
        home(s, name); tick(s, name); tick(s, name + ' again')
        if name == 'none':
            s.stop(); s.channels = 'sms'; s.write(); s.start(); tick(s, 'provider added'); home(s, 'provider added')
        s.stop()
    # the channel fails, then works
    s = site('fails'); lively(s); on(s); mode[side] = 'fail'; tick(s, 'channel down'); tick(s, 'channel down again'); mode[side] = 'ok'
    s.db("update outbox set next_at = '2000-01-01T00:00:00.000000Z' where status='pending'")
    tick(s, 'channel back'); s.stop()
    # killed while the message is on its way
    s = site('killed'); lively(s); on(s); mode[side] = 'slow'; before = len(sent[side])
    note(s, 'brief job', s.job('brief.send'))
    s.db("update job_state set next_due_at='2000-01-01T00:00:00.000000Z' where name like '%outbox.send'")
    for _ in range(200):
        if len(sent[side]) > before: break
        time.sleep(.1)
    s.stop(kill=True); mode[side] = 'ok'; s.start(); tick(s, 'after kill'); note(s, 'messages in all', str(len(sent[side]) - before))
    s.db("update outbox set next_at = '2000-01-01T00:00:00.000000Z' where status='pending'"); tick(s, 'after kill, its wait over'); note(s, 'messages in all, later', str(len(sent[side]) - before)); s.stop()
    # across midnight: local hour 0, the window opened yesterday
    s = site('night', tz=zone_at(0)); lively(s); on(s, hour=0); tick(s, 'midnight'); s.settings('brief', hour=23); tick(s, 'then hour 23'); s.settings('brief', hour=22); tick(s, 'then hour 22'); s.stop()
    s = site('night2', tz=zone_at(0)); lively(s); on(s, hour=23); tick(s, 'late window'); s.settings('brief', hour=0); tick(s, 'then hour 0'); s.stop()

def handover(side):
    """One data folder, two programs: whichever sends first, the other must not send again."""
    for label, first, second in (('v58 then this', THIRD, PROG[side]), ('this then v58', PROG[side], THIRD)):
        s = Site(side, label.replace(' ', '-'), prog=first); lively(s); on(s)
        tick(s, label + ' first'); s.stop(); note(s, label + ' second program', s.start(second))
        if s.p:
            tick(s, label + ' second'); home(s, label + ' second'); s.stop()
            note(s, label + ' back', s.start(first))
            if s.p: tick(s, label + ' back'); s.stop()

def wipe(t):
    t = re.sub(r'[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}', 'ID', t)
    t = re.sub(r'\d{4}-\d\d-\d\d[T ]\d\d:\d\d:\d\d(\.\d+)?(Z|\+\d\d:\d\d)?', 'TIME', t)
    return t

h.serve(AI, ai('old'))
for s in REC: h.serve(REC[s], rec(s))
try:
    ts = [threading.Thread(target=lambda s=s: (scenario(s), handover(s))) for s in ('old', 'new')]
    for t in ts: t.start()
    for t in ts: t.join()
finally:
    subprocess.run(['pkill', '-f', f'{h.S}/sites/'])
    json.dump({'out': out}, open(h.S + '/result.json', 'w'), ensure_ascii=False)
a, b = out['old'], out['new']
diff = [(x, y) for x, y in zip(a, b) if wipe(x[0] + x[1]) != wipe(y[0] + y[1])]
print('steps', len(a), len(b), 'different', len(diff))
for x, y in diff[:20]: print('--', x[0], wipe(x[1])[:300], '\n   new', y[0], wipe(y[1])[:300])
