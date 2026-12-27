from karb import *
s = Site().start(); s.on('appointments', 'mcp')
loc = s.new('location', {'name': 'مرکزی', 'timezone': 'Asia/Tehran', 'phone': '02188880000', 'address': 'خیابان نمونه'})['id']
sv = s.new('service', {'name': 'معاینه', 'duration_min': 30, 'location': loc, 'active': True})['id']; pr = s.new('provider', {'name': 'دکتر نمونه', 'title': 'عمومی', 'location': loc, 'active': True})['id']
ps = s.new('provider_service', {'provider': pr, 'service': sv, 'duration_override_min': 45})['id']
def key(**k): c, b = s.run('mcp.key.create', {'label': 'x', **k}); assert c == 200, b; return b['key']
low = key()
def tool(k, name, **a):
    c, _, t = s.raw('POST', '/v1/mcp', {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call', 'params': {'name': name, 'arguments': a}}, {'authorization': 'Bearer ' + k})
    return json.loads(t).get('result') or {'isError': True, 'raw': t}
def items(type_, k=low): r = tool(k, type_ + '__find'); return None if r.get('isError') else r['structuredContent']['items']
def read(type_, id, k=low): return tool(k, type_ + '__read', id=id)
v = items('service'); check('the service is listed, four fields at most', bool(v) and len(v) == 1 and v[0]['data'].get('name') == 'معاینه' and set(v[0]['data']) <= {'name', 'description', 'duration_min', 'price_text'}, v)
p = items('provider'); check('the doctor is listed', bool(p) and len(p) == 1, p); check('name and title only', bool(p) and p[0]['data'] == {'name': 'دکتر نمونه', 'title': 'عمومی'}, p)
q = items('provider_service'); check('the pairing is listed', bool(q) and len(q) == 1, q); check('its three fields', bool(q) and q[0]['data'] == {'provider': pr, 'service': sv, 'duration_override_min': 45}, q)
check('by id', not read('provider_service', ps).get('isError') and not read('provider', pr).get('isError'))
def switch(type_, id, on):
    b = s.api('GET', f'/v1/entities/{type_}/{id}')[1]; d = dict(b['data'], active=on); c, r = s.api('PUT', f'/v1/entities/{type_}/{id}', {'data': d, 'version': b['version']}); assert c == 200, r
missing = read('provider_service', '0' * 8 + '-0000-7000-8000-' + '0' * 12)
for t, i in (('provider', pr), ('service', sv)):
    switch(t, i, False); check(f'{t} off: pairing gone from the list', items('provider_service') == [], items('provider_service'))
    r = read('provider_service', ps); check(f'{t} off: by id like one that does not exist', r.get('isError') and r.get('content') == missing.get('content'), (r, missing))
    if t == 'provider': check('and the doctor is gone', items('provider') == [], items('provider'))
    switch(t, i, True); check(f'{t} on again: back', len(items('provider_service') or []) == 1)
for t in ('location', 'availability_rule', 'booking', 'resource_pool'): check(f'{t} stays closed', not items(t), items(t))
switch('provider', pr, False)
check('a person still sees it', len(s.api('GET', '/v1/entities/provider_service')[1]['items']) == 1)
s.stop(); end()
