from karb import *
s = Site().start(); s.on('leads', 'faq')
def lead(): b = s.new('lead', {'name': 'سارا نمونه', 'phone': '09120000000', 'message': 'آیا شنبه باز هستید؟', 'page': 'home'}); return b['id']
def get(i): return s.api('GET', f'/v1/entities/lead/{i}')[1]
def faqs(): return s.api('GET', '/v1/entities/faq_item')[1]['items']
def go(i, v, **k): return s.run('lead.to_faq', {'lead': i, 'lead_version': v, 'question': 'شنبه‌ها باز هستید؟', 'answer': 'بله، ۹ تا ۱۳.', 'publish': True, **k})
i = lead(); v = get(i)['version']; c, b = go(i, v); check('it runs', c == 200, b)
f = faqs(); check('one question, published', len(f) == 1 and f[0]['data']['published'] is True and f[0]['data']['question'] == 'شنبه‌ها باز هستید؟', f); check('the lead is contacted', get(i)['data']['status'] == 'contacted')
check('the answer', c == 200 and b == {'faq_item': f[0]['id'] if f else None, 'lead_version': get(i)['version']}, b)
hist = [t for (t,) in events(s).execute('select event from event_log')]; check('both histories', 'faq_item.created' in hist and 'lead.updated' in hist, sorted(set(hist)))
i = lead(); v = get(i)['version']; n = len(faqs())
def same(name, r, code=None): check(name, r[0] in ((code,) if code else (400, 403, 404, 409, 422)) and len(faqs()) == n and get(i)['data']['status'] == 'new' and get(i)['version'] == v, r)
same('an old version is refused, nothing changes', go(i, v + 7), 409); same('a long question is refused, nothing changes', go(i, v, question='ا' * 301), 422); r = go(i, v, question='ا' * 301)[1]; check('and names the field', 'question' in json.dumps(r.get('errors', {})) , r)
same('an unknown lead', go('0' * 8 + '-0000-7000-8000-' + '0' * 12, 1))
for m in ('faq', 'leads'):
    s.run('modules.set_enabled', {'module': m, 'enabled': False}); r = go(i, v); s.on(m); same(f'{m} off', r); check(f'{m} off: refused as an off module is', 'disabled' in str(r[1].get('code')), r[1])
c, b = go(i, v, publish=False); check('unpublished', c == 200 and any(x['data']['published'] is False for x in faqs()), b)
log = str(events(s).execute('select * from event_log').fetchall()); check('nothing personal in the log', not any(x in log for x in ('سارا نمونه', '09120000000', 'آیا شنبه')))
s.stop(); end()
