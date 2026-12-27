from karb import *
import datetime
day = lambda n: (datetime.datetime.now(datetime.timezone(datetime.timedelta(hours=3, minutes=30))).date() + datetime.timedelta(n)).isoformat()
s = Site(toml='timezone = "Asia/Tehran"\n').start(); check('the module is there', bool(module(s, 'keyloan')), None); s.api('POST', '/v1/commands/modules.set_enabled', {'module': 'keyloan', 'enabled': True})
def loan(label, due, **k): c, b = s.api('POST', '/v1/entities/key_loan', {'data': {'key_label': label, 'holder': 'رضا نمونه', 'phone': '09120000000', 'due': due, **k}}); return b.get('id') if c in (200, 201) else (c, b)
def get(i): return {} if not isinstance(i, str) else s.api('GET', f'/v1/entities/key_loan/{i}')[1]
def inbox(): return [x for x in s.api('GET', '/v1/inbox')[1]['items'] if x['source'] == 'key_loan']
late, today = loan('انبار', day(-1)), loan('پارکینگ', day(0)); check('saved', isinstance(late, str) and isinstance(today, str), (late, today))
bad = loan('x', '2026-13-40'); check('not a day: refused', isinstance(bad, tuple) and bad[0] == 422, bad); bad = loan('ا' * 81, day(1)); check('a long label: refused', isinstance(bad, tuple) and bad[0] == 422, bad)
b = inbox(); check('the late one waits, today\'s does not', len(b) == 1 and 'انبار' in b[0]['summary'], b); check('approval returns it, no rejection', bool(b) and (b[0]['approve'] or {}).get('command') == 'key_loan.return' and b[0]['reject'] is None, b)
g = get(late); d = dict(g.get('data', {}), returned_at='2026-01-01T00:00:00Z'); isinstance(late, str) and s.api('PUT', f'/v1/entities/key_loan/{late}', {'data': d, 'version': g.get('version')}); check('a person cannot set returned_at', isinstance(late, str) and not get(late).get('data', {}).get('returned_at'), get(late))
made = loan('y', day(9), returned_at='2026-01-01T00:00:00Z'); check('nor when making one', isinstance(made, tuple) and made[0] == 422 or isinstance(made, str) and not get(made)['data'].get('returned_at'), made)
if b:
    c, r = s.run('key_loan.return', b[0]['approve']['input']); check('returned', c == 200 and get(late)['data'].get('returned_at'), r); check('no longer waits', inbox() == [], inbox())
    was = get(late); c, r = s.run('key_loan.return', b[0]['approve']['input']); check('a second time is refused', c in (400, 409, 422) and get(late) == was, (c, r))
x = loan('دفتر', day(-3)); s.run('modules.set_enabled', {'module': 'keyloan', 'enabled': False}); check('module off: nothing waits', inbox() == [], inbox())
log = str(events(s).execute('select * from event_log').fetchall()); check('nothing personal in the log', 'رضا نمونه' not in log and '09120000000' not in log)
e = entity(s, 'key_loan'); check('kept 365 days', '365' in json.dumps(e, ensure_ascii=False) or '365' in open(TREE + '/crates/modules/keyloan/src/lib.rs').read()); s.stop()
s = Site(toml='timezone = "Asia/Tehran"\n'); s.cli('migrate'); open(s.dir + '/p.toml', 'w').write('[[units]]\ncapability = "feature:module:keyloan"\nunit = "30d"\nrial_per_unit = 1000\n')
r = s.cli('wallet', 'prices', 'set', '--file', s.dir + '/p.toml', ok=False); check('it can be sold', r.returncode == 0, r.stderr); s.start()
check('sold and empty: what is missing', ((module(s, 'keyloan') or {}).get('setup') or {}).get('path') == '/e/key_loan', (module(s, 'keyloan') or {}).get('setup'))
s.stop(); s.cli('entitlement', 'grant', '--feature', 'module:keyloan', ok=False); s.start(); s.run('modules.set_enabled', {'module': 'keyloan', 'enabled': True}); i = loan('a', day(5)); check('one loan: nothing missing', isinstance(i, str) and 'setup' not in (module(s, 'keyloan') or {'setup': 1}), i); s.stop()
for t in ('کلیدهای امانت', 'دیر شده', 'هیچ کلیدی بیرون نیست.'): check(f'the screen says {t}', built(t))
check('the screen is at /keyloan', os.path.isdir(TREE + '/web/dashboard/src/routes/keyloan')); end()
