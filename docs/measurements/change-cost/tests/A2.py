from karb import *
import glob
def fill(s):
    c = s.new('shop_category', {'name': 'نوشیدنی', 'slug': 'drinks', 'position': 1, 'attributes': [], 'published': True})['id']
    s.new('shop_product', {'name': 'چای نمونه', 'slug': 'tea', 'category': c, 'price_rial': 1000, 'code': 'TEA', 'in_stock': True, 'photos': [], 'description': 'توضیح', 'attributes': [], 'published': True})
    s.new('faq_item', {'question': 'س', 'answer': 'ج', 'position': 1, 'published': True})
    s.new('page', {'slug': 'mixed', 'title': 't', 'published': True, 'doc': {'sections': [{'blocks': [{'id': 'a', 'type': 'paragraph', 'props': {'text': 'متن عادی'}}, {'id': 'b', 'type': 'shop_products', 'props': {'title': 'کالاهای ما'}}]}]}})
    assert s.raw('GET', '/products')[0] == 200; assert 'چای نمونه' in s.raw('GET', '/mixed')[2]
d = pristine_site(fill); s = Site(dir=d).start(admin=False); c, h, _ = s.raw('POST', '/v1/auth/login', {'username': 'admin', 'password': PW}); s.cookie = h['set-cookie'].split(';')[0]
check('no module', module(s, 'shop') is None); check('no record type', s.api('GET', '/v1/entities/shop_category')[0] == 404); check('no command', 'shop' not in ' '.join(str(x) for x in ([y.get('name') for y in s.api('GET', '/v1/commands')[1]] if isinstance(s.api('GET', '/v1/commands')[1], list) else [s.api('GET', '/v1/commands')[1]])))
check('its addresses are 404', all(s.raw('GET', u)[0] == 404 for u in ('/products', '/cart', '/checkout'))); c, _, t = s.raw('GET', '/mixed'); check('the page opens, without the block', c == 200 and 'متن عادی' in t and 'کالاهای ما' not in t and 'چای نمونه' not in t, c)
check('its rows are untouched', events(s).execute('select count(*) from shop_shop_category').fetchone() == (1,)); check('the rest is there', len(s.api('GET', '/v1/entities/faq_item')[1]['items']) == 1); s.stop()
for p in sorted(glob.glob(TREE + '/packs/*/pack.json')):
    n = p.split('/')[-2]; s = Site(); s.cli('migrate'); r = s.cli('pack', 'apply', '--pack', os.path.dirname(p), *(['--demo'] if json.load(open(p)).get('demo_only') else []), ok=False)
    if r.returncode: check(f'pack {n} applies', False, r.stderr); continue
    s.start(admin=False); c, _, t = s.raw('GET', '/'); check(f'pack {n} applies and leads to no shop', c == 200 and not any(f'href="/{u}' in t for u in ('products', 'cart', 'checkout')), c); s.stop()
check('no module folder', not os.path.exists(TREE + '/crates/modules/shop')); check('no screen', not os.path.exists(TREE + '/web/dashboard/src/routes/shop'))
check('no build switch', not any('\nshop' in open(f).read() or '"shop"' in open(f).read() for f in glob.glob(TREE + '/crates/**/Cargo.toml', recursive=True))); end()
