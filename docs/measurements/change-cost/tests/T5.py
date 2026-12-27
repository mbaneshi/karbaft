from karb import *
d = pristine_site(lambda s: s.new('faq_item', {'question': 'س', 'answer': 'ج', 'position': 1, 'published': True}))
s = Site(dir=d).start(admin=False); c, h, _ = s.raw('POST', '/v1/auth/login', {'username': 'admin', 'password': PW}); s.cookie = h['set-cookie'].split(';')[0]
def line(): return next((l for l in s.cli('status', ok=False).stdout.splitlines() if l.split()[:1] == ['unused']), '')
def flag(m): return (module(s, m) or {}).get('unused_at_upgrade')
l = line(); check('status names shop', 'shop' in l, l); check('healthy', 'healthy' in l, l); check('not faq, which has a row', 'faq' not in l.replace(',', ' ').split(), l); check('not site', 'site' not in l.replace(',', ' ').split(), l)
check('modules: shop', flag('shop') is True, flag('shop')); check('modules: nothing on faq', flag('faq') is None, flag('faq')); check('not fleet, which was off', flag('fleet') is None)
s.new('shop_category', {'name': 'ن', 'slug': 'n', 'position': 1, 'attributes': [], 'published': True}); check('a later row does not take it away', flag('shop') is True)
def decide(m, w): return s.cli('modules', 'unused', '--module', m, '--decide', w, ok=False)
before = [(m['id'], m['enabled']) for m in s.api('GET', '/v1/modules')[1]]
check('a module not recorded: fails', decide('faq', 'off').returncode != 0 and [(m['id'], m['enabled']) for m in s.api('GET', '/v1/modules')[1]] == before)
r = decide('shop', 'keep'); check('keep', r.returncode == 0, r.stderr); r = decide('redirects', 'off'); check('off', r.returncode == 0, r.stderr)
s.stop(); s.start(admin=False)
check('kept, decided', module(s, 'shop')['enabled'] and flag('shop') is None and 'shop' not in line(), line()); check('off, decided', module(s, 'redirects')['enabled'] is False and flag('redirects') is None, module(s, 'redirects')['enabled'])
ev = events(s).execute("select count(*) from event_log where entity_type = 'module' and entity_id = 'redirects' and event = 'disabled'").fetchone()[0]; check('trace in the event log', ev == 1, ev)
s.stop(); f = Site().start(); s = f; check('a fresh site has none', line() == '' and not any('unused_at_upgrade' in m for m in s.api('GET', '/v1/modules')[1]), line()); s.stop()
check('the dashboard says it', built('از پیش از به‌روزرسانی چیزی در این بخش ثبت نشده است.')); end()
