from karb import *
import re
s = Site().start()
def page(slug, blocks): return s.api('POST', '/v1/entities/page', {'data': {'slug': slug, 'title': 't', 'published': True, 'doc': {'sections': [{'blocks': blocks}]}}})
kid = [{'id': 'k', 'type': 'paragraph', 'props': {'text': 'کارت ملی همراه داشته باشید'}}]
def c_(id='c', **k): return {'id': id, 'type': 'callout', 'props': {'label': 'پیش از مراجعه <b>بخوانید</b>'}, 'children': kid, **k}
base = page('plain', kid); check('(the harness page is saved)', base[0] in (200, 201), base)
r = page('info', [c_()]); check('saved, variant left out', r[0] in (200, 201), r); r = page('warn', [c_(variant='warning')]); check('saved, warning', r[0] in (200, 201), r)
a, b, p = (s.raw('GET', '/' + x)[2] for x in ('info', 'warn', 'plain'))
def el(h): m = re.search(r'<(\w+)[^>]*class="callout[" ][^>]*>', h); return m.group(0) if m else ''
check('role', 'role="note"' in el(a), el(a)); check('info is the default', 'data-variant="info"' in el(a), el(a)); check('warning', 'data-variant="warning"' in el(b), el(b))
check('named', 'aria-label' in el(a), el(a)); check('markup is shown, not run', '<b>بخوانید</b>' not in a and '&lt;b&gt;' in a)
i = a.find(el(a)) if el(a) else -1; body = a[i:]
check('label before the children', i >= 0 and 0 <= body.find('بخوانید', len(el(a))) < body.find('کارت ملی'), i)
check('label is no heading', not re.search(r'<h\d[^>]*>[^<]*پیش از مراجعه', a))
def css(h): return ''.join(re.findall(r'<style.*?</style>', h, re.S)) + ''.join(s.raw('GET', u)[2] for u in re.findall(r'<link[^>]+href="(/[^"]+\.css[^"]*)"', h))
check('styles where it is used', '.callout' in css(a)); check('none elsewhere', '.callout' not in css(p))
check('no script for it', a.count('<script') == p.count('<script'), (a.count('<script'), p.count('<script')))
for n, x in {'no label': c_(props={}), 'a long label': c_(props={'label': 'ا' * 81}), 'an unknown property': c_(props={'label': 'x', 'colour': 'red'}), 'an unknown variant': c_(variant='danger')}.items():
    r = page('bad-' + str(abs(hash(n)))[:6], [x]); check(n + ' is refused', r[0] == 422, r)
cat = s.cli('contract', 'export', ok=False).stdout if False else json.dumps([s.api('GET', u)[1] for u in ('/v1/blocks', '/v1/catalogue', '/v1/site/blocks', '/v1/schema')], ensure_ascii=False)
check('in the catalogue', 'یادداشت برجسته' in cat or built('یادداشت برجسته'))
s.stop(); end()
