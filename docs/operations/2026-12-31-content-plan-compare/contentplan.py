#!/usr/bin/env python3
"""The week plan and the once-only channel send, asked of one `karb` program from
outside, so that an old and a new build can be compared. Made-up data only. The
messenger is a fake server on 127.0.0.1; its "token" is the word `fake`.

    contentplan.py run  <repo> <dir with full, nocontent> <out.json> [scenario ...]
    contentplan.py diff <old.json> <new.json>

Needs libfaketime for the scenarios that set the clock.
"""
import json, os, random, shutil, signal, sqlite3, subprocess, sys, tempfile, threading, time, traceback
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from shoprow import Site, UUID, note, OUT

for k in list(os.environ):
    if k.lower() in ('http_proxy', 'https_proxy', 'all_proxy'):
        del os.environ[k]

FAKETIME = '/usr/lib/x86_64-linux-gnu/faketime/libfaketimeMT.so.1'
NOW = '2027-01-15 09:00:00'
FOUR = ['content.plan.add', 'content.plan.move', 'content.plan.cancel', 'content.plan.week']


class Messenger:
    def __init__(self):
        self.mode = 'ok'
        self.calls = []
        self.release = threading.Event()
        fake = self

        class H(BaseHTTPRequestHandler):
            def log_message(self, *a):
                pass

            def answer(self, code, body):
                raw = body if isinstance(body, bytes) else json.dumps(body).encode()
                try:
                    self.send_response(code)
                    self.send_header('content-type', 'application/json')
                    self.send_header('content-length', str(len(raw)))
                    self.end_headers()
                    self.wfile.write(raw)
                except OSError:
                    pass

            def do_GET(self):
                self.answer(200, {'ok': True, 'result': []})

            def do_POST(self):
                body = json.loads(self.rfile.read(int(self.headers['content-length'])))
                if not self.path.endswith('/sendMessage'):
                    return self.answer(200, {'ok': True, 'result': []})
                mode = fake.mode
                fake.calls.append(body.get('text', ''))
                ok = {'ok': True, 'result': {'message_id': len(fake.calls)}}
                if mode == 'hold':
                    fake.release.wait(60)
                elif mode == 'late':
                    time.sleep(8)
                elif mode == 'never':
                    time.sleep(14)
                if mode == 'chat':
                    return self.answer(200, {'ok': False, 'error_code': 400, 'description': 'Bad Request: chat not found'})
                if mode == 'other400':
                    return self.answer(400, {'ok': False, 'error_code': 400, 'description': 'Bad Request: no'})
                if mode in ('401', '403', '429', '500'):
                    return self.answer(int(mode), {'ok': False, 'error_code': int(mode), 'description': 'no'})
                if mode == 'garbage':
                    return self.answer(200, b'<html>')
                if mode == 'noid':
                    return self.answer(200, {'ok': True, 'result': {}})
                if mode == 'cut':
                    self.close_connection = True
                    return
                self.answer(200, ok)

        self.server = ThreadingHTTPServer(('127.0.0.1', 0), H)
        self.server.daemon_threads = True
        self.url = f'http://127.0.0.1:{self.server.server_address[1]}/'
        threading.Thread(target=self.server.serve_forever, daemon=True).start()


class S(Site):
    def __init__(self, repo, bin_, work, zone=None, clock=None, bale=True, pack='one-page', content=True):
        self.clock = None
        self.env = None
        super().__init__(repo, bin_, work)
        text = open(self.cfg).read()
        if zone:
            text = f'timezone = "{zone}"\n' + text
        self.fake = Messenger()
        if bale:
            text += f'[bale]\ntoken = "fake"\napi_base = "{self.fake.url}"\n'
        open(self.cfg, 'w').write(text)
        self.apply(pack)
        self.clock = clock
        if content:
            self.up()
            st, t = self.switch('content', True)
            assert st == 200, (st, t)
            self.down()

    def stable(self, text):
        import re
        return re.sub(r'T\d\d:\d\d:\d\d(\.\d+)?(Z|\+00:00)', 'T<time>', super().stable(text))

    def up(self, bin_=None):
        if not self.clock:
            return super().up(bin_)
        keep = dict(os.environ)
        os.environ.update(LD_PRELOAD=FAKETIME, FAKETIME='@' + self.clock, FAKETIME_DONT_FAKE_MONOTONIC='1', TZ='UTC')
        try:
            super().up(bin_)
        finally:
            os.environ.clear()
            os.environ.update(keep)

    def kill(self):
        self.p.send_signal(signal.SIGKILL)
        self.p.wait(30)
        self.log.close()

    def cmd(self, name, body, **kw):
        return self.req('POST', f'/v1/commands/{name}', body, **kw)

    def said(self, name, body, **kw):
        """Status and body as sent, ids replaced."""
        st, _ = self.cmd(name, body, **kw)
        return [st, self.stable(self.raw)]

    def post(self, slug, published=True, title=None):
        return self.create('post', {'slug': slug, 'title': title or f'نوشتهٔ {slug}', 'body': f'متن {slug}', 'published': published})

    def channel(self):
        self.create('channel_profile', {'channel': 'bale', 'handle': '777', 'voice': '', 'enabled': True})

    def send(self, post, **kw):
        st, t = self.cmd('content.post.send', {'post_id': post, 'post_version': 1, **kw})
        assert st == 200, (st, t)
        return t

    def state(self, post):
        st, t = self.cmd('content.publication.list', {'post_id': post})
        if st != 200:
            return f'{st} {t.get("code")}'
        rows = [i for i in t['items'] if i['channel'] == 'bale']
        return rows[0].get('state', rows[0].get('status')) if rows else None

    def week_states(self):
        st, t = self.cmd('content.plan.week', {})
        if st != 200:
            return f'{st} {t.get("code")}'
        return sorted(f'{i["title"]} {i["channel"]} {i["state"]}' for d in t['days'] for i in d['items'])

    def events(self):
        c = sqlite3.connect(self.dir + '/data/karb.db')
        rows = c.execute("select event, command, actor_kind, before, after, changed from event_log "
                         "where entity_type in ('content_plan','content_publication') order by seq").fetchall()
        c.close()
        return [self.stable(json.dumps(r, ensure_ascii=False)) for r in rows]

    def db(self, sql, *args):
        c = sqlite3.connect(self.dir + '/data/karb.db', timeout=20)
        rows = c.execute(sql, args).fetchall()
        c.commit()
        c.close()
        return rows

    def wait_calls(self, n, limit=20):
        for _ in range(limit * 20):
            if len(self.fake.calls) >= n:
                return True
            time.sleep(0.05)
        return False


def plan_script(s, label, today, yesterday, tomorrow):
    pub, a, b = s.post('pub'), s.post('a', False), s.post('b', False)

    def step(name, command, body):
        note(f'{label} | {name}', s.said(command, body))

    add = lambda post, channel, day: {'post_id': post, 'channel': channel, 'day': day}
    step('week empty, no channel', 'content.plan.week', {})
    step('add published to site', 'content.plan.add', add(pub, 'site', today))
    step('add yesterday', 'content.plan.add', add(a, 'site', yesterday))
    for bad in ('2027-13-01', 'abc', '', '2027-02-30', '1405/10/25'):
        step(f'add bad date {bad!r}', 'content.plan.add', add(a, 'site', bad))
    step('add today', 'content.plan.add', add(a, 'site', today))
    step('add twice', 'content.plan.add', add(a, 'site', tomorrow))
    step('add same post other channel', 'content.plan.add', add(a, 'bale', tomorrow))
    step('add unknown post', 'content.plan.add', add('nope', 'site', today))
    step('add unknown channel', 'content.plan.add', add(b, 'sms', today))
    step('add without day', 'content.plan.add', {'post_id': b, 'channel': 'site'})
    step('add extra field', 'content.plan.add', {**add(b, 'site', today), 'x': 1})
    step('add published to bale', 'content.plan.add', add(pub, 'bale', today))
    ids = {r[1] + ' ' + r[2]: r[0] for r in s.db('select id, (select json_extract(data,\'$.slug\') from site_post p where p.id=post_id), channel from content_plan')}
    step('move to yesterday', 'content.plan.move', {'id': ids['a site'], 'day': yesterday})
    step('move bad date', 'content.plan.move', {'id': ids['a site'], 'day': 'x'})
    step('move unknown', 'content.plan.move', {'id': 'nope', 'day': today})
    step('move to tomorrow', 'content.plan.move', {'id': ids['a site'], 'day': tomorrow})
    step('move to the same day', 'content.plan.move', {'id': ids['a site'], 'day': tomorrow})
    step('cancel unknown', 'content.plan.cancel', {'id': 'nope'})
    step('cancel', 'content.plan.cancel', {'id': ids['a bale']})
    step('cancel again', 'content.plan.cancel', {'id': ids['a bale']})
    s.channel()
    for day in (None, today, yesterday, '2027-01-09', '2027-03-20', '9999-12-31', '0001-01-01', 'bad'):
        step(f'week of {day}', 'content.plan.week', {} if day is None else {'day': day})
    # past rows, a send of every ending, seen by the week
    for n, (slug, status) in enumerate([('p1', None), ('p2', 'sent'), ('p3', 'refused'), ('p4', 'unclear'), ('p5', 'sending'), ('p6', 'queued')]):
        post = s.post(slug, status != 'sent' and status is not None)
        s.db('insert into content_plan (id, post_id, channel, day, created_by, created_at) values (?,?,?,?,?,?)',
             f'00000000-0000-7000-8000-{n:012d}', post, 'bale', yesterday if n % 2 else today, 'x', '2027-01-01T00:00:00.000Z')
        if status:
            s.db("insert into content_publication (id, post_id, channel, handle, text, sent_by, sent_at, status, claimed_at) "
                 "values (?,?,'bale','777','t','x','2027-01-01T00:00:00.000Z',?,?)",
                 f'10000000-0000-7000-8000-{n:012d}', post, status, '2099-01-01T00:00:00Z')
    step('week with every state', 'content.plan.week', {})
    note(f'{label} | events', s.events())


def zones(repo, full, work):
    """Each zone, seconds before its midnight and seconds after."""
    for zone, utc_midnight in (('Europe/Lisbon', '2027-01-15 00:00:00'), ('Pacific/Kiritimati', '2027-01-15 10:00:00'),
                               ('Pacific/Pago_Pago', '2027-01-15 11:00:00'), ('Asia/Kathmandu', '2027-01-15 18:15:00'),
                               ('Asia/Tehran', '2027-01-15 20:30:00')):
        t = time.mktime(time.strptime(utc_midnight, '%Y-%m-%d %H:%M:%S')) - time.timezone
        at = lambda d: time.strftime('%Y-%m-%d %H:%M:%S', time.gmtime(t + d))
        for side, offset in (('before', -40), ('after', 1)):
            s = S(repo, full, work, zone=zone, clock=at(offset))
            s.up()
            # the local date right after that midnight
            local = subprocess.run(['date', '-d', at(1) + ' UTC', '+%F'], env={'TZ': zone}, capture_output=True, text=True).stdout.strip()
            day = lambda d: time.strftime('%Y-%m-%d', time.gmtime(time.mktime(time.strptime(local, '%Y-%m-%d')) - time.timezone + d * 86400))
            today = day(0 if side == 'after' else -1)
            p = s.post('z', False)
            note(f'zone {zone} {side} | week', s.said('content.plan.week', {}))
            for d in (-2, -1, 0, 1):
                note(f'zone {zone} {side} | add day {d}', s.said('content.plan.add', {'post_id': p, 'channel': 'bale', 'day': day(d)}))
            note(f'zone {zone} {side} | today expected', today)
            s.down()


def plans(repo, full, work):
    for lang in ('fa', 'en', 'pt'):
        s = S(repo, full, work, clock=NOW)
        s.up()
        s.setting('languages', base=lang)
        label = f'plan {lang}'
        plan_script(s, label, '2027-01-15', '2027-01-14', '2027-01-16')
        for ask in ('fa', 'en', 'pt'):
            st, _ = s.req('POST', f'/v1/commands/content.plan.week?lang={ask}', {}, headers={'accept-language': ask})
            note(f'{label} | week asked in {ask}', [st, s.stable(s.raw)])
            st, _ = s.req('POST', '/v1/commands/content.plan.add', {'post_id': 'no', 'channel': 'site', 'day': '2027-01-01'}, headers={'accept-language': ask})
            note(f'{label} | refusal asked in {ask}', [st, s.stable(s.raw)])
        s.o.handlers  # signed out: a fresh client
        import urllib.request
        s.o = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        for name in FOUR:
            note(f'{label} | signed out {name}', s.said(name, {}))
        s.down()


def lists(s, label):
    for path in ('/v1/commands', '/v1/schema', '/v1/modules'):
        st, _ = s.req('GET', path)
        note(f'{label} | {path}', [st, s.stable(s.raw)])


def doors(s, label):
    """A key's tool list and public description."""
    st, t = s.switch('mcp', True)
    assert st == 200, t
    st, t = s.cmd('mcp.key.create', {'label': 'tools', 'unpublished': True})
    assert st == 200, t
    st, _ = s.req('POST', '/v1/mcp', {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/list'}, headers={'authorization': 'Bearer ' + t['key']})
    note(f'{label} | tools', [st, s.stable(s.raw)])
    for name in FOUR + ['content.post.send', 'content.publication.claim']:
        note(f'{label} | plain key for {name}', s.said('mcp.key.create', {'label': 'api', 'api': [name]})[0])


FOUR_BODIES = [('content.plan.add', {'post_id': 'x', 'channel': 'site', 'day': '2027-01-20'}),
               ('content.plan.move', {'id': 'x', 'day': '2027-01-20'}),
               ('content.plan.cancel', {'id': 'x'}), ('content.plan.week', {}),
               ('content.post.send', {'post_id': 'x', 'post_version': 1}), ('content.publication.list', {}),
               ('content.publication.claim', {}), ('content.publication.finish', {'id': 'x', 'ending': 'sent'})]


def switched(repo, full, work):
    s = S(repo, full, work, clock=NOW)
    s.up()
    lists(s, 'content on')
    doors(s, 'content on')
    st, t = s.switch('content', False)
    assert st == 200, t
    lists(s, 'content off')
    doors(s, 'content off')
    for name, body in FOUR_BODIES:
        note(f'content off | {name}', s.said(name, body))
    st, t = s.switch('content', True)
    assert st == 200, t
    lists(s, 'content on again')
    for name, body in FOUR_BODIES:
        note(f'content on again | {name}', s.said(name, body))
    s.down()


def ended(repo, full, work):
    s = S(repo, full, work, clock=NOW, content=False)
    s.clock = None
    prices = s.dir + '/prices.toml'
    open(prices, 'w').write('ai_hold_rial = 1000\nmin_charge_rial = 100\nai_markup_percent = 0\nai_models = []\n'
                            '[[units]]\ncapability = "feature:module:content"\nunit = "30d"\nrial_per_unit = 1000\n')
    note('ended | prices', s.cli('wallet', 'prices', 'set', '--config', s.cfg, '--file', prices, '--off-modules', 'sell').replace(s.dir, '<dir>'))
    until = time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime(time.time() + 3600))
    s.cli('entitlement', 'grant', '--config', s.cfg, '--feature', 'module:content', '--until', until)
    s.up()
    st, t = s.switch('content', True)
    note('ended | switch on while paid', [st, t.get('code')])
    s.channel()
    a = s.post('a')
    note('ended | send while paid', s.cmd('content.post.send', {'post_id': a, 'post_version': 1})[0])
    s.wait_calls(1)
    time.sleep(1)
    b = s.post('b')
    s.fake.mode = 'hold'
    c = s.post('c')
    s.send(c)
    s.wait_calls(2)
    s.send(b)
    s.kill()
    s.fake.mode = 'ok'
    s.clock = time.strftime('%Y-%m-%d %H:%M:%S', time.gmtime(time.time() + 7200))
    s.up()
    time.sleep(9)
    note('ended | calls after the end', len(s.fake.calls))
    lists(s, 'ended')
    for name, body in FOUR_BODIES:
        note(f'ended | {name}', s.said(name, body))
    note('ended | switch on after the end', s.said('modules.set_enabled', {'module': 'content', 'enabled': True}))
    note('ended | rows', s.db('select status from content_publication order by post_id'))
    s.down()


def sender(repo, full, work, **kw):
    s = S(repo, full, work, **kw)
    s.up()
    s.channel()
    return s


def one_each(repo, full, work, mode):
    """One send, one way of answering; nothing is tried twice."""
    s = sender(repo, full, work)
    s.fake.mode = mode
    a = s.post('a')
    s.send(a)
    called = s.wait_calls(1)
    time.sleep(2)
    early = s.state(a)
    time.sleep(20)
    note(f'answer {mode} | called, state at 2 s, state at 22 s, calls', [called, early, s.state(a), len(s.fake.calls)])
    s.fake.mode = 'ok'
    again = s.send(a)
    note(f'answer {mode} | asked again without again', again['already'])
    again = s.send(a, again=True)
    time.sleep(8)
    note(f'answer {mode} | asked again with again: already, state, calls', [again['already'], s.state(a), len(s.fake.calls)])
    note(f'answer {mode} | events', s.events())
    s.down()


def two_due(repo, full, work):
    s = sender(repo, full, work)
    a, b = s.post('a'), s.post('b')
    start = time.monotonic()
    s.send(a)
    s.send(b)
    s.wait_calls(2)
    note('two due | both within 8 s', time.monotonic() - start < 8)
    time.sleep(12)
    note('two due | texts in order, states', [s.fake.calls, s.state(a), s.state(b)])
    note('two due | events', s.events())
    s.down()


def killed_after_call(repo, full, work):
    s = sender(repo, full, work)
    s.fake.mode = 'hold'
    a, b = s.post('a'), s.post('b')
    s.send(a)
    assert s.wait_calls(1)
    s.send(b)
    s.kill()
    s.fake.release.set()
    s.fake.mode = 'ok'
    s.up()
    time.sleep(12)
    note('killed between call and finish | at 12 s: a, b, calls', [s.state(a), s.state(b), len(s.fake.calls)])
    time.sleep(120)
    note('killed between call and finish | at 132 s: a, b, calls', [s.state(a), s.state(b), s.fake.calls])
    note('killed between call and finish | events', s.events())
    s.channel_week = None
    s.down()


def killed_before_call(repo, full, work):
    """The claim is written and the program dies before the call: the row as claim leaves it."""
    s = sender(repo, full, work)
    a = s.post('a')
    s.fake.mode = 'hold'
    h = s.post('h')
    s.send(h)
    assert s.wait_calls(1)
    s.send(a)
    s.kill()
    s.fake.release.set()
    s.fake.mode = 'ok'
    s.db("update content_publication set status = 'sending', claimed_at = ? where post_id in (?, ?)",
         time.strftime('%Y-%m-%dT%H:%M:%S+00:00', time.gmtime()), a, h)
    s.up()
    time.sleep(12)
    note('killed between claim and call | at 12 s: state, calls', [s.state(a), len(s.fake.calls)])
    time.sleep(120)
    note('killed between claim and call | at 132 s: state, calls', [s.state(a), len(s.fake.calls)])
    s.down()


def random_kills(repo, full, work):
    s = sender(repo, full, work)
    rnd = random.Random(7)
    seen = {}
    for n in range(30):
        p = s.post(f'r{n:02d}')
        s.send(p)
        time.sleep(rnd.choice([0, 0.001, 0.01, 0.05, rnd.random() * 5.5]))
        s.kill()
        s.up()
        time.sleep(6.5)
        st = s.state(p)
        calls = sum(1 for t in s.fake.calls if f'r{n:02d}' in t)
        seen[(st, calls)] = seen.get((st, calls), 0) + 1
    twice = [t for t in set(s.fake.calls) if s.fake.calls.count(t) > 1]
    print('RANDOM KILLS (state, calls) -> trials:', seen, flush=True)
    note('random kills, 30 | posts called twice', len(twice))
    note('random kills, 30 | sent without a call', sum(v for (st, c), v in seen.items() if st == 'sent' and c == 0))
    s.down()


def off_waiting(repo, full, work):
    s = sender(repo, full, work)
    s.fake.mode = 'hold'
    a, b = s.post('a'), s.post('b')
    s.send(a)
    assert s.wait_calls(1)
    s.send(b)
    st, t = s.switch('content', False)
    assert st == 200, t
    s.fake.mode = 'ok'
    s.fake.release.set()
    time.sleep(12)
    note('off with a send waiting | off: calls, rows', [len(s.fake.calls), s.db('select status from content_publication order by post_id')])
    st, t = s.switch('content', True)
    assert st == 200, t
    time.sleep(12)
    note('off with a send waiting | on again: calls, a, b', [len(s.fake.calls), s.state(a), s.state(b)])
    time.sleep(115)
    note('off with a send waiting | 2 min later: calls, a, b', [len(s.fake.calls), s.state(a), s.state(b)])
    note('off with a send waiting | events', s.events())
    s.down()


def unpublished_waiting(repo, full, work):
    s = sender(repo, full, work)
    s.fake.mode = 'hold'
    a, b = s.post('a'), s.post('b')
    s.send(a)
    assert s.wait_calls(1)
    s.send(b)
    s.change('post', b, published=False)
    s.fake.mode = 'ok'
    s.fake.release.set()
    time.sleep(12)
    note('unpublished while waiting | calls, a, b', [len(s.fake.calls), s.state(a), s.state(b)])
    s.down()


def no_bot(repo, full, work):
    s = S(repo, full, work, bale=False, clock=NOW)
    s.up()
    s.channel()
    a = s.post('a')
    note('no bot | week', s.said('content.plan.week', {}))
    note('no bot | send', s.said('content.post.send', {'post_id': a, 'post_version': 1}))
    s.down()


def sending(repo, full, work):
    jobs = [('two due', two_due), ('killed after call', killed_after_call), ('killed before call', killed_before_call),
            ('random kills', random_kills), ('off waiting', off_waiting), ('unpublished', unpublished_waiting)]
    for mode in ('ok', 'chat', 'other400', '401', '403', '429', '500', 'garbage', 'noid', 'cut', 'late', 'never'):
        jobs.append((f'answer {mode}', lambda r, f, w, m=mode: one_each(r, f, w, m)))
    threads = [threading.Thread(target=guard, args=(n, lambda f=f: f(repo, full, work))) for n, f in jobs]
    for t in threads:
        t.start()
        time.sleep(0.3)
    for t in threads:
        t.join()


def week_of(s, label):
    note(f'{label} | week', s.said('content.plan.week', {}))


def there_and_back(repo, full, work, other):
    """`other` is v0.18.54's program; `full` the one under test."""
    s = S(repo, other, work, clock=NOW)
    plan = lambda p, c, d: s.cmd('content.plan.add', {'post_id': p, 'channel': c, 'day': d})[1]['id']
    s.up()
    s.channel()
    a, b, c = s.post('a', False), s.post('b', False), s.post('c')
    one, two = plan(a, 'bale', '2027-01-15'), plan(b, 'site', '2027-01-16')
    s.fake.mode = 'hold'
    s.send(c)
    s.wait_calls(1)
    d = s.post('d')
    s.send(d)
    s.kill()
    s.fake.mode = 'ok'
    s.bin = full
    s.up()
    time.sleep(9)
    week_of(s, 'switch 1 made by v54, read here')
    note('switch 1 | c, d, calls', [s.state(c), s.state(d), s.fake.calls])
    note('switch 1 | move', s.said('content.plan.move', {'id': one, 'day': '2027-01-18'}))
    note('switch 1 | cancel', s.said('content.plan.cancel', {'id': two}))
    three = plan(b, 'bale', '2027-01-17')
    week_of(s, 'switch 1 after writes')
    s.down()
    s.bin = other
    s.up()
    week_of(s, 'switch 2 back on v54')
    note('switch 2 | move', s.said('content.plan.move', {'id': three, 'day': '2027-01-19'}))
    note('switch 2 | cancel', s.said('content.plan.cancel', {'id': one}))
    week_of(s, 'switch 2 after writes')
    s.down()
    s.bin = full
    s.up()
    week_of(s, 'switch 3 here again')
    note('switch 3 | calls in all', len(s.fake.calls))
    note('switch | events', s.events())
    s.down()


def without(repo, full, work, nocontent):
    fresh = S(repo, nocontent, work, clock=NOW, content=False)
    fresh.up()
    lists(fresh, 'no content, fresh')
    for name, body in FOUR_BODIES:
        note(f'no content, fresh | {name}', fresh.said(name, body))
    fresh.down()
    s = S(repo, full, work, clock=NOW)
    s.up()
    s.channel()
    a = s.post('a', False)
    s.cmd('content.plan.add', {'post_id': a, 'channel': 'bale', 'day': '2027-01-15'})
    s.fake.mode = 'hold'
    c = s.post('c')
    s.send(c)
    s.wait_calls(1)
    d = s.post('d')
    s.send(d)
    s.kill()
    s.fake.mode = 'ok'
    s.bin = nocontent
    s.up()
    time.sleep(9)
    note('no content on its database | calls', len(s.fake.calls))
    lists(s, 'no content on its database')
    for name, body in FOUR_BODIES:
        note(f'no content on its database | {name}', s.said(name, body))
    st, t = s.req('GET', '/v1/onboarding')
    note('no content on its database | checklist', s.shape((st, t)))
    s.down()
    s.bin = full
    s.up()
    time.sleep(9)
    week_of(s, 'content back')
    note('content back | calls, c, d', [len(s.fake.calls), s.state(c), s.state(d)])
    s.down()


def guard(name, fn):
    try:
        fn()
    except Exception as e:
        OUT[f'STOPPED {name}'] = f'{type(e).__name__}: {e}'[-800:]
        print('STOPPED', name, traceback.format_exc()[-1500:], flush=True)
    print('ran', name, flush=True)


def main():
    if sys.argv[1] == 'diff':
        a, b = (json.load(open(f)) for f in sys.argv[2:4])
        differ = [k for k in {**a, **b} if a.get(k) != b.get(k)]
        for k in differ:
            print('==', k, '\n old', json.dumps(a.get(k), ensure_ascii=False)[:400], '\n new', json.dumps(b.get(k), ensure_ascii=False)[:400])
        print(f'{len(a)} observations old, {len(b)} new, {len(differ)} differ')
        sys.exit(1 if differ else 0)
    repo, bins, out = sys.argv[2:5]
    only = sys.argv[5:]
    full, nocontent = bins + '/full', bins + '/nocontent'
    other = os.environ.get('OTHER', full)
    work = tempfile.mkdtemp(prefix='contentplan-')
    scenarios = {
        'plans': lambda: plans(repo, full, work), 'zones': lambda: zones(repo, full, work),
        'switched': lambda: switched(repo, full, work), 'ended': lambda: ended(repo, full, work),
        'nobot': lambda: no_bot(repo, full, work), 'back': lambda: there_and_back(repo, full, work, other),
        'without': lambda: without(repo, full, work, nocontent), 'sending': lambda: sending(repo, full, work),
    }
    for name, fn in scenarios.items():
        if not only or name in only:
            guard(name, fn)
    json.dump(OUT, open(out, 'w'), ensure_ascii=False, indent=0, sort_keys=True)
    shutil.rmtree(work, ignore_errors=True)
    print(len(OUT), 'observations,', sum(k.startswith('STOPPED') for k in OUT), 'stopped')


if __name__ == '__main__':
    main()
