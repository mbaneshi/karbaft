from karb import *
s = Site().start(); s.on('fleet')
def ask(pack, look=None, n=[0]):
    n[0] += 1; d = {'site': f'nemooneh{n[0]}', 'business_name': 'نان سحر', 'city': 'تهران', 'pack': pack, 'phone': '09120000000', 'consent': True, 'host_id': 'nemooneh'}
    if look: d['look'] = look
    return s.api('POST', '/v1/entities/fleet_site_request', {'data': d})
c, b = ask('professional', 'warm'); check('(the harness request is accepted)', c in (200, 201), b)
c, b = ask('bakery'); check('bakery without a look', c in (200, 201), b)
for l in ('warm', 'soft'):
    c, b = ask('bakery', l); check(f'bakery with the look {l} is refused on look', c == 422 and list(b.get('errors', {})) == ['/data/look'], b)
check('the form offers it', built('نانوایی و قنادی')); check('with its note', built('نان و شیرینی؛ معرفی، سفارش و فرم تماس'))
s.stop(); end()
