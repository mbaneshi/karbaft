from sites import *
sites = both(); out = {s: [] for s in sites}
def note(l, s, r): out[s].append((l, r[0], norm(json.dumps(r[1], ensure_ascii=False, sort_keys=True))))
try:
    for s, site in sites.items():
        for label, types in (('all', None), ('faq only', ['faq_item']), ('page only', ['page'])):
            r = site.cmd('mcp.key.create', {'label': label, **({'types': types} if types else {})}); note('key ' + label, s, r)
            h = {'authorization': 'Bearer ' + str(r[1].get('key')), 'accept': 'application/json, text/event-stream'}
            def rpc(i, m, p): return site.call('POST', '/v1/mcp', {'jsonrpc': '2.0', 'id': i, 'method': m, 'params': p}, anon=True, headers=h)
            r = rpc(1, 'tools/list', {}); note('list ' + label, s, r)
            for t in r[1].get('result', {}).get('tools', []):
                args = {'data': {'question': 'پرسش ' + label, 'answer': 'پاسخ', 'position': 1, 'published': False}} if t['name'].startswith('faq') else {'data': {'slug': 'k-' + label.split()[0], 'title': 'x', 'published': False, 'doc': {'sections': []}}}
                note(f'call {t["name"]} {label}', s, rpc(2, 'tools/call', {'name': t['name'], 'arguments': args}))
        note('inbox', s, site.call('GET', '/v1/inbox')); note('changesets', s, site.call('GET', '/v1/changesets'))
        note('types', s, site.call('GET', '/v1/mcp/types'))
finally:
    for x in sites.values(): x.stop()
a, b = out['old'], out['new']
d = [(x, y) for x, y in zip(a, b) if x[1:] != y[1:]]
print('steps', len(a), len(b), 'different', len(d))
for x, y in d: print('--', x[0], x[2][:300], '| new:', y[2][:300])
for l, c, t in b:
    if l.startswith(('call', 'changesets', 'types')): print(l, c, t[:130])
