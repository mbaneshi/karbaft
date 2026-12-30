#!/usr/bin/env python3
"""The owner's checklist and the sample-text check, asked of one `karb` program
from outside, so that an old and a new build can be compared line by line.
Made-up data only.

    shoprow.py run  <repo> <dir with full, noshop, nobook> <out.json> [v0.18.52's karb]
    shoprow.py diff <old.json> <new.json>

<repo> gives the packs; use the same one for both runs.
"""
import json, os, re, secrets, shutil, socket, sqlite3, subprocess, sys, tempfile, time
import urllib.request, urllib.error, http.cookiejar

UUID = re.compile(r'[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}')
MARK = '(نمونه)'
VARS = 'business_name=کسب‌وکار آزمایشی\ncity=شهر آزمایشی\n'
OUT = {}


def note(label, value):
    assert label not in OUT, label
    OUT[label] = value


def port():
    with socket.socket() as s:
        s.bind(('127.0.0.1', 0))
        return s.getsockname()[1]


class Site:
    def __init__(self, repo, bin_, work, bale=False, sms=False):
        self.repo, self.bin = repo, bin_
        self.dir = tempfile.mkdtemp(dir=work)
        os.makedirs(self.dir + '/data')
        self.port = port()
        self.url = f'http://127.0.0.1:{self.port}'
        self.cfg = self.dir + '/site.toml'
        text = f'data_dir = "{self.dir}/data"\nbind = "127.0.0.1:{self.port}"\nbase_url = "{self.url}/"\n'
        if bale:
            text += '[bale]\ntoken = "made-up"\napi_base = "http://127.0.0.1:9/"\n'
        if sms:  # an SMS provider nobody answers: the alerts and phone steps appear
            open(self.dir + '/smskey', 'w').write('made-up\n')
            os.chmod(self.dir + '/smskey', 0o600)
            text += f'[[sms]]\nprovider = "kavenegar"\nkey_file = "{self.dir}/smskey"\napi_base = "http://127.0.0.1:9/"\n'
        open(self.cfg, 'w').write(text)
        open(self.dir + '/vars', 'w', encoding='utf-8').write(VARS)
        self.pw = secrets.token_hex(16)
        self.p = None
        self.cli('migrate', '--config', self.cfg)
        self.user_added = False

    def cli(self, *a, stdin=None):
        r = subprocess.run([self.bin, *a], input=stdin, capture_output=True, text=True)
        if r.returncode:
            raise RuntimeError(f'{a[:2]}: {r.stderr[-1500:]}')
        return r.stdout

    def apply(self, pack, demo=False):
        a = ['pack', 'apply', '--config', self.cfg, '--pack', f'{self.repo}/packs/{pack}', '--vars', self.dir + '/vars']
        return self.cli(*a, *(['--demo'] if demo else []))

    def unsample(self):
        """A demo site without its sample marker: the records stay system-written."""
        found = [f for f in os.listdir(self.dir + '/data') if 'sample' in f.lower()]
        assert len(found) == 1, found
        os.remove(f'{self.dir}/data/{found[0]}')

    def up(self, bin_=None):
        if not self.user_added:
            self.cli('user', 'add', '--config', self.cfg, '--username', 'probe', stdin=self.pw + '\n')
            self.user_added = True
        self.log = open(self.dir + '/serve.log', 'a')
        self.p = subprocess.Popen([bin_ or self.bin, 'serve', '--config', self.cfg], stdout=self.log, stderr=self.log)
        self.o = urllib.request.build_opener(urllib.request.ProxyHandler({}), urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))
        for _ in range(300):
            if self.p.poll() is not None:
                raise RuntimeError(open(self.dir + '/serve.log').read()[-1500:])
            try:
                self.o.open(self.url + '/v1/auth/methods', timeout=1)
                break
            except Exception:
                time.sleep(0.1)
        st, t = self.req('POST', '/v1/auth/login', {'username': 'probe', 'password': self.pw})
        assert st < 300, (st, t)

    def setting(self, group, **over):
        st, t = self.req('GET', f'/v1/settings/{group}')
        assert st == 200, (group, st, t)
        st, t = self.req('PUT', f'/v1/settings/{group}', {'value': {**t['value'], **over}, 'version': t['version']})
        assert st < 300, (group, st, t)

    def down(self):
        self.p.terminate()
        self.p.wait(30)
        self.log.close()

    def req(self, method, path, body=None, headers=None):
        r = urllib.request.Request(self.url + path, method=method,
                                   data=None if body is None else json.dumps(body).encode(),
                                   headers={'content-type': 'application/json', 'origin': self.url, **(headers or {})})
        try:
            with self.o.open(r, timeout=60) as x:
                st, t = x.status, x.read()
        except urllib.error.HTTPError as e:
            st, t = e.code, e.read()
        self.raw = t.decode(errors='replace')
        try:
            t = json.loads(t)
        except Exception:
            t = t.decode(errors='replace')
        return st, t

    def names(self):
        """Ids of pages and posts, as their slugs: ids differ from run to run."""
        c = sqlite3.connect(self.dir + '/data/karb.db')
        out = {}
        for table in ('site_page', 'site_post'):
            for id_, slug in c.execute(f"select id, json_extract(data,'$.slug') from {table}"):
                out[id_] = f'<{slug}>'
        c.close()
        return out

    def clean(self, value):
        names = self.names()
        text = json.dumps(value, ensure_ascii=False)
        text = UUID.sub(lambda m: names.get(m.group(0), '<id>'), text)
        return json.loads(text.replace(self.dir, '<dir>'))

    def shape(self, answer):
        st, t = answer
        if st >= 300:
            return [st, t.get('code') if isinstance(t, dict) else str(t)[:80]]
        if isinstance(t, dict) and 'steps' in t:
            lines = []
            for s in t['steps']:
                state = 'done' if s['done'] else 'review' if s['review'] else 'open'
                extra = ' skippable' if s.get('skippable') else ''
                places = ''.join(f' [{p["title"]} {p["href"]}]' for p in s.get('places', []))
                lines.append(f'{s["key"]}: {state} -> {s["href"]}{extra}{places}')
                odd = sorted(set(s) - {'key', 'done', 'review', 'href', 'skippable', 'places'})
                if odd:
                    lines.append(f'  other fields: {odd}')
            lines.append(f'{t["done"]} of {t["total"]}')
            return self.clean(lines)
        return self.clean([st, t])

    def stable(self, text):
        """A body as sent, with only what differs between two sites replaced."""
        names = self.names()
        return UUID.sub(lambda m: names.get(m.group(0), '<id>'), text).replace(self.dir, '<dir>').replace(str(self.port), '<port>')

    def checklist(self, label):
        note(label, self.shape(self.req('GET', '/v1/onboarding')))
        note(label + ' | bytes', self.stable(self.raw))

    def check(self, label):
        """The check before delivery, on a copy: an empty pack applied with a
        details file, which changes no switch and prints what is left."""
        d = tempfile.mkdtemp(dir=os.path.dirname(self.dir))
        shutil.copytree(self.dir + '/data', d + '/data')
        pack = d + '/probe'
        os.makedirs(pack)
        base = json.load(open(f'{self.repo}/packs/one-page/pack.json', encoding='utf-8'))
        probe = {k: base[k] for k in ('id', 'version', 'theme')}
        probe['id'] = 'probe'
        probe['pages'] = []
        probe['posts'] = []
        json.dump(probe, open(pack + '/pack.json', 'w'))
        open(d + '/site.toml', 'w').write(open(self.cfg).read().replace(self.dir, d))
        shutil.copy(self.dir + '/vars', d + '/vars')
        if os.path.exists(self.dir + '/smskey'):
            shutil.copy(self.dir + '/smskey', d + '/smskey')
        out = self.cli('pack', 'apply', '--config', d + '/site.toml', '--pack', pack, '--vars', d + '/vars')
        lines = out.split('\n')
        at = lines.index('sample text still on the site:') if 'sample text still on the site:' in lines else len(lines)
        note(label + ' | other output', self.clean([x for x in lines[:at] if x]))
        note(label + ' | sample lines', self.clean([x for x in lines[at + 1:] if x]))
        shutil.rmtree(d)

    def switch(self, module, on):
        return self.req('POST', '/v1/commands/modules.set_enabled', {'module': module, 'enabled': on})

    def both(self, label):
        self.checklist(label + ' | checklist')
        self.check(label)

    def confirm_all(self, label):
        """Keep-as-is on every step in review, one at a time."""
        for n in range(20):
            st, t = self.req('GET', '/v1/onboarding')
            todo = [s['key'] for s in t['steps'] if s['review']]
            if not todo:
                break
            note(f'{label} | confirm {todo[0]}', self.shape(self.req('POST', f'/v1/onboarding/confirm/{todo[0]}')))
        for key in ('name', 'delivery', 'first_product', 'no_such_step'):
            note(f'{label} | confirm again {key}', self.shape(self.req('POST', f'/v1/onboarding/confirm/{key}')))

    def create(self, type_, data):
        st, t = self.req('POST', f'/v1/entities/{type_}', {'data': data})
        assert st < 300, (type_, st, t)
        return t['id']

    def change(self, type_, id_, **over):
        st, t = self.req('GET', f'/v1/entities/{type_}/{id_}')
        assert st == 200, (type_, st, t)
        st, t = self.req('PUT', f'/v1/entities/{type_}/{id_}', {'data': {**t['data'], **over}, 'version': t['version']})
        assert st < 300, (type_, st, t)


def shop_states(site):
    """Every state of the shop's two steps, by the owner's own writes."""
    site.both('states 0 as applied')
    cat = site.create('shop_category', {'name': 'گروه یکم ' + MARK, 'slug': 'g1', 'position': 9, 'attributes': [], 'published': False})
    site.both('states 1 unpublished category')
    prod = site.create('shop_product', {'name': 'کالای یکم ' + MARK, 'slug': 'k1', 'code': 'k1', 'category': cat, 'price_rial': 1000000,
                                        'in_stock': True, 'photos': [], 'description': '', 'attributes': [], 'published': True})
    site.both('states 2 product in unpublished category')
    site.change('shop_category', cat, published=True)
    site.both('states 3 category published')
    site.change('shop_product', prod, published=False, name='کالای یکم')
    site.both('states 4 product unpublished')
    site.change('shop_product', prod, published=True)
    paid = site.create('shop_settings', {'key': 'site', 'on_delivery': True, 'card': False, 'after_note': 'تماس می‌گیریم ' + MARK})
    site.both('states 5 paid, no delivery method')
    way = site.create('shop_delivery_method', {'name': 'تحویل حضوری ' + MARK, 'price_rial': 0, 'position': 1, 'active': True})
    site.both('states 6 paid and delivering')
    site.change('shop_settings', paid, on_delivery=False)
    site.both('states 7 delivering, not paid')
    site.change('shop_delivery_method', way, active=False)
    site.both('states 8 neither')
    site.change('shop_delivery_method', way, active=True)
    note('states 9 switch off', site.shape(site.switch('shop', False)))
    site.both('states 9 shop off')
    note('states 10 switch on', site.shape(site.switch('shop', True)))
    site.both('states 10 shop on again')
    site.confirm_all('states 11')
    site.both('states 12 all kept')
    st, t = site.req('GET', '/v1/entities/page')
    page = next(i for i in t['items'] if i['data']['slug'] == 'privacy')
    site.change('page', page['id'], published=True)
    site.both('states 13 privacy published')
    site.confirm_all('states 14')
    st, t = site.req('GET', '/v1/settings/notify')
    assert st == 200, (st, t)
    st, t = site.req('PUT', '/v1/settings/notify', {'value': {**t['value'], 'bale_chat_id': '1'}, 'version': t['version']})
    assert st < 300, (st, t)
    site.both('states 15 chat linked')


def poison(site):
    """A sample mark in one text of every row of every record table."""
    c = sqlite3.connect(site.dir + '/data/karb.db')
    tables = [r[0] for r in c.execute("select name from sqlite_master where type='table' order by name")]
    marked = {}
    for table in tables:
        cols = [r[1] for r in c.execute(f'pragma table_info("{table}")')]
        if 'data' not in cols or 'id' not in cols or table.startswith('settings'):
            continue
        rows = c.execute(f'select id, data from "{table}" order by rowid').fetchall()
        for n, (id_, data) in enumerate(rows):
            d = json.loads(data)
            if not isinstance(d, dict):
                continue
            key = next((k for k in ('name', 'title', 'question', 'label', 'body', 'note') if isinstance(d.get(k), str)), 'probe_note')
            d[key] = f'{d.get(key, "")} {table} {n} {MARK}'
            c.execute(f'update "{table}" set data=? where id=?', (json.dumps(d, ensure_ascii=False), id_))
            marked[table] = marked.get(table, 0) + 1
    c.commit()
    c.close()
    note('poison | rows marked per table', marked)


def many(site, n=450):
    """More products than one read returns (200), some made in the same instant."""
    c = sqlite3.connect(site.dir + '/data/karb.db')
    cols = [r[1] for r in c.execute('pragma table_info(shop_shop_product)')]
    row = dict(zip(cols, c.execute('select * from shop_shop_product limit 1').fetchone()))
    for i in range(n):
        d = json.loads(row['data'])
        d.update(name=f'کالای انبوه {i:04} {MARK}', slug=f'bulk-{i:04}', code=f'bulk-{i:04}')
        new = {**row, 'id': f'ffffffff-ffff-7fff-bfff-{i:012}', 'data': json.dumps(d, ensure_ascii=False)}
        if 'created_at' in new:
            new['created_at'] = f'2027-06-01T08:00:{(i // 100):02}.000Z'
        names = [k for k in new]
        c.execute(f'insert into shop_shop_product ({",".join(names)}) values ({",".join("?" * len(names))})', [new[k] for k in names])
    c.commit()
    c.close()


def sms_steps(repo, full, work):
    for pack in ('mobile-shop', 'salon'):
        s = Site(repo, full, work, sms=True)
        s.apply(pack)
        s.up()
        s.checklist(f'sms {pack} 0 as applied')
        s.setting('notify', sms_phone='09120000000')
        s.checklist(f'sms {pack} 1 owner mobile set')
        s.cli('user', 'set-phone', 'probe', '09120000001', '--config', s.cfg)
        s.checklist(f'sms {pack} 2 own phone verified')
        s.setting('notify', sms_phone=None)
        for m in ('shop', 'leads'):
            note(f'sms {pack} | switch {m} off', s.shape(s.switch(m, False)))
            s.checklist(f'sms {pack} 3 {m} off')
        s.down()


def upgrade(repo, full, old_release, work):
    """A checklist half done on v0.18.52, then this program, then back."""
    for pack in ('mobile-shop', 'restaurant'):
        s = Site(repo, old_release, work, bale=True)
        s.apply(pack)

        def on(bin_, label, work_=None):
            s.up(bin_)
            s.checklist(f'upgrade {pack} {label} | on start')
            if work_:
                work_()
                s.checklist(f'upgrade {pack} {label} | after the owner')
            s.down()

        ids = {}

        def first():
            for step in ('name', 'sample_text'):
                note(f'upgrade {pack} 1 confirm {step}', s.shape(s.req('POST', f'/v1/onboarding/confirm/{step}')))
            st, t = s.req('GET', '/v1/entities/shop_category?limit=1')
            ids['cat'] = t['items'][0]['id']
            ids['prod'] = s.create('shop_product', {'name': 'کالای خودم', 'slug': 'own', 'code': 'own', 'category': ids['cat'],
                                                    'price_rial': 5000, 'in_stock': True, 'photos': [], 'description': '',
                                                    'attributes': [], 'published': True})
            ids['paid'] = s.create('shop_settings', {'key': 'site', 'on_delivery': True, 'card': False})

        def second():
            ids['way'] = s.create('shop_delivery_method', {'name': 'حضوری', 'price_rial': 0, 'position': 1, 'active': True})
            note(f'upgrade {pack} 2 confirm contact', s.shape(s.req('POST', '/v1/onboarding/confirm/contact')))

        def third():
            s.change('shop_product', ids['prod'], published=False)

        on(old_release, '1 v0.18.52', first)
        on(full, '2 this program', second)
        on(old_release, '3 back to v0.18.52', third)
        on(full, '4 this program again')


def languages(repo, full, work):
    """A site whose own language is fa, en or pt, a shop and a dentist."""
    for lang in ('fa', 'en', 'pt'):
        for pack in ('mobile-shop', 'dental', 'restaurant'):
            s = Site(repo, full, work)
            d = s.dir + '/pack'
            shutil.copytree(f'{repo}/packs/{pack}', d)
            j = json.load(open(d + '/pack.json', encoding='utf-8'))
            j['languages'] = {'base': lang, 'enabled': []}
            json.dump(j, open(d + '/pack.json', 'w', encoding='utf-8'), ensure_ascii=False)
            try:
                s.cli('pack', 'apply', '--config', s.cfg, '--pack', d, '--vars', s.dir + '/vars')
            except RuntimeError as e:
                note(f'language {lang} {pack} | apply', str(e).replace(s.dir, '<dir>')[-300:])
                continue
            s.up()
            s.checklist(f'language {lang} {pack}')
            st, t = s.req('GET', '/v1/settings/languages')
            note(f'language {lang} {pack} | site language', [st, t.get('value') if st == 200 else None])
            for ask in ('fa', 'en', 'pt'):
                st, t = s.req('GET', f'/v1/onboarding?lang={ask}', headers={'accept-language': ask})
                note(f'language {lang} {pack} | asked in {ask}', s.stable(s.raw))
            s.down()


def twice(repo, full, work):
    for pack in ('mobile-shop', 'restaurant', 'dental'):
        for demo in (False, True):
            s = Site(repo, full, work)
            name = f'twice {pack} {"demo" if demo else "client"}'
            for n in (1, 2):
                out = s.apply(pack, demo=demo)
                note(f'{name} | apply {n} output', s.stable(out).split('\n'))
                s.up()
                s.checklist(f'{name} | after apply {n}')
                s.down()
            s.check(name)


def keys(repo, full, work):
    """The public API's description and a key's tool list."""
    for pack in ('mobile-shop', 'restaurant', 'showcase'):
        s = Site(repo, full, work)
        s.apply(pack, demo=pack == 'showcase')
        s.up()
        note(f'keys {pack} | mcp on', s.shape(s.switch('mcp', True)))
        cmd = lambda input_: s.req('POST', '/v1/commands/mcp.key.create', input_)
        st, listed = s.req('GET', '/v1/commands')
        all_names = sorted(c['name'] for c in (listed if isinstance(listed, list) else listed['commands']))
        def revoke(t):
            st, r = s.req('POST', '/v1/commands/mcp.key.revoke', {'id': t['id']})
            assert st == 200, (st, r)

        allowed = []
        for name in all_names:
            st, t = cmd({'label': 'probe', 'api': [name]})
            if st == 200:
                allowed.append(name)
                revoke(t)
        note(f'keys {pack} | commands a plain HTTP key may hold', allowed)

        def seen(label):
            for n in range(0, len(allowed), 50):
                st, t = cmd({'label': 'api', 'api': allowed[n:n + 50], 'unpublished': True})
                assert st == 200, (st, t)
                st, _ = s.req('GET', '/v1/api/openapi.json', headers={'authorization': 'Bearer ' + t['key']})
                note(f'keys {pack} {label} | description {n // 50}', [st, s.stable(s.raw)])
                revoke(t)
            for kind, extra in (('published', {}), ('unpublished', {'unpublished': True})):
                st, t = cmd({'label': kind, **extra})
                assert st == 200, (st, t)
                st, _ = s.req('POST', '/v1/mcp', {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/list'},
                              headers={'authorization': 'Bearer ' + t['key']})
                note(f'keys {pack} {label} | tools {kind}', [st, s.stable(s.raw)])
                revoke(t)
            for path in ('/v1/commands', '/v1/schema', '/v1/modules'):
                st, _ = s.req('GET', path)
                note(f'keys {pack} {label} | signed in {path}', [st, s.stable(s.raw)])

        seen('shop as applied')
        note(f'keys {pack} | shop switched', s.shape(s.switch('shop', False)))
        seen('shop off')
        s.down()


def timed(repo, full, work):
    """The delivery check over a few thousand records, five times."""
    s = Site(repo, full, work)
    s.apply('mobile-shop', demo=True)
    s.unsample()
    many(s, 5000)
    took = []
    for n in range(5):
        start = time.monotonic()
        s.check(f'5000 products, run {n}')
        took.append(time.monotonic() - start)
    print('TIMED seconds', ' '.join(f'{t:.2f}' for t in took), flush=True)


def run(repo, bins, out, old_release=None):
    work = tempfile.mkdtemp(prefix='shoprow-')
    full = f'{bins}/full'
    packs = ('mobile-shop', 'handicrafts', 'restaurant', 'salon', 'dental', 'showcase', 'professional')

    def scenario(name, fn):
        try:
            fn()
            print('ran', name, flush=True)
        except Exception as e:
            note(f'{name} | SCENARIO STOPPED', str(e).replace(work, '<work>')[-600:])
            print('STOPPED', name, str(e)[-600:], flush=True)

    for pack in packs:
        def client(pack=pack):
            s = Site(repo, full, work)
            s.apply(pack)
            s.up()
            s.both(f'{pack} client')
            st, mods = s.req('GET', '/v1/modules')
            on = {m['id'] for m in (mods if isinstance(mods, list) else mods['modules']) if m['enabled']}
            to = 'shop' not in on
            note(f'{pack} client | switch shop {"on" if to else "off"}', s.shape(s.switch('shop', to)))
            s.both(f'{pack} client, shop switched')
            s.switch('shop', not to)
            s.confirm_all(f'{pack} client')
            s.both(f'{pack} client, all kept')
            s.down()

        def samples(pack=pack):
            s = Site(repo, full, work)
            s.apply(pack, demo=True)
            s.up()
            s.both(f'{pack} demo')
            s.down()
            s.unsample()
            s.up()
            s.both(f'{pack} samples only')
            s.confirm_all(f'{pack} samples only')
            s.both(f'{pack} samples, all kept')
            s.down()
        if pack != 'showcase':  # a demonstration: only with --demo
            scenario(f'{pack} client', client)
        scenario(f'{pack} samples', samples)

    def states():
        s = Site(repo, full, work, bale=True)
        s.apply('mobile-shop')
        s.up()
        shop_states(s)
        s.down()

    def own_edit():
        s = Site(repo, full, work)
        s.apply('mobile-shop', demo=True)
        s.unsample()
        s.up()
        st, t = s.req('GET', '/v1/entities/shop_product?limit=1')
        s.change('shop_product', t['items'][0]['id'], price_rial=7000000)
        s.both('owner saved one sample product')
        s.down()

    def poisoned():
        s = Site(repo, full, work)
        s.apply('showcase', demo=True)
        s.unsample()
        poison(s)
        s.up()
        s.both('poison all on')
        for m in ('shop', 'appointments', 'faq', 'knowledge'):
            note(f'poison | switch {m} off', s.shape(s.switch(m, False)))
        s.both('poison switched off')
        s.down()

    def bulk():
        s = Site(repo, full, work)
        s.apply('mobile-shop', demo=True)
        s.unsample()
        many(s)
        s.check('450 more products')

    def cross(variant):
        def go():
            s = Site(repo, full, work)
            s.apply('restaurant', demo=True)
            s.unsample()
            s.up(f'{bins}/{variant}')
            s.checklist(f'full site, opened by {variant} | checklist')
            s.confirm_all(f'full site, opened by {variant}')
            s.down()
            s.bin = f'{bins}/{variant}'
            s.check(f'full site, opened by {variant}')
        return go

    def native(variant):
        def go():
            s = Site(repo, f'{bins}/{variant}', work)
            s.apply('mobile-shop' if variant == 'nobook' else 'salon', demo=True)
            s.unsample()
            s.up()
            s.both(f'{variant} own site')
            s.down()
        return go

    scenario('languages', lambda: languages(repo, full, work))
    scenario('twice', lambda: twice(repo, full, work))
    scenario('keys', lambda: keys(repo, full, work))
    scenario('timed', lambda: timed(repo, full, work))
    scenario('states', states)
    scenario('sms', lambda: sms_steps(repo, full, work))
    if old_release:
        scenario('upgrade', lambda: upgrade(repo, full, old_release, work))
    scenario('owner saved one', own_edit)
    scenario('poison', poisoned)
    scenario('bulk', bulk)
    for v in ('noshop', 'nobook'):
        scenario(f'cross {v}', cross(v))
        scenario(f'own {v}', native(v))
    json.dump(OUT, open(out, 'w', encoding='utf-8'), ensure_ascii=False, indent=1, sort_keys=True)
    shutil.rmtree(work)
    print(len(OUT), 'observations')


def diff(a, b):
    a, b = (json.load(open(x, encoding='utf-8')) for x in (a, b))
    bad = 0
    for k in sorted(set(a) | set(b)):
        x, y = a.get(k), b.get(k)
        if x == y:
            continue
        bad += 1
        print('==', k)
        if isinstance(x, list) and isinstance(y, list):
            sx, sy = [json.dumps(i, ensure_ascii=False) for i in x], [json.dumps(i, ensure_ascii=False) for i in y]
            if sorted(sx) == sorted(sy):
                print('   the same lines in another order')
                continue
            from collections import Counter
            for i, n in (Counter(sx) - Counter(sy)).most_common()[:6]:
                print(f'   - {i} x{n}')
            for i, n in (Counter(sy) - Counter(sx)).most_common()[:6]:
                print(f'   + {i} x{n}')
        else:
            print('   old', str(x)[:300])
            print('   new', str(y)[:300])
    print(f'{len(a)} observations old, {len(b)} new, {bad} differ')
    return bad


if __name__ == '__main__':
    if sys.argv[1] == 'run':
        run(*sys.argv[2:6])
    else:
        sys.exit(1 if diff(*sys.argv[2:4]) else 0)
