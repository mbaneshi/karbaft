import { describe, expect, it } from 'vitest';
import {
	CITIES,
	DETAIL_FIELDS,
	DETAIL_MAX,
	LOOKS,
	PACKS,
	checkSite,
	demoUrl,
	detailOk,
	detailsToSend,
	latinOnly,
	looksOf,
	normalMobile,
	prefillFromQuery,
	suggestSite,
	trackingLink
} from './form';

describe('demo form checks (#363)', () => {
	it('suggests a site name the server accepts', () => {
		expect(suggestSite('کلینیک دندانپزشکی تابان')).toBe('klinik-dndanpzshki-taban');
		expect(suggestSite('Dr. Rose Salon')).toBe('dr-rose-salon');
		expect(suggestSite('۱۲۳ موبایل')).toBe('mvbail');
		expect(suggestSite('ab')).toBe('');
		const long = suggestSite('رستوران سنتی خانوادگی بزرگ شیراز و حومه');
		expect(long.length).toBeLessThanOrEqual(31);
		expect(checkSite(long, [])).toBe('ok');
	});

	it('checks a site name: rule, reserved, taken', () => {
		expect(checkSite('', [])).toBe('empty');
		expect(checkSite('Demo', [])).toBe('format');
		expect(checkSite('1demo', [])).toBe('format');
		expect(checkSite('admin', [])).toBe('reserved');
		expect(checkSite('demo-a', ['demo-a'])).toBe('taken');
		expect(checkSite('demo-a', [])).toBe('ok');
	});

	it('takes a mobile in any usual form and gives 09xxxxxxxxx', () => {
		expect(normalMobile('۰۹۱۲۱۲۳۴۵۶۷')).toBe('09121234567');
		expect(normalMobile('+98 912 123 4567')).toBe('09121234567');
		expect(normalMobile('9121234567')).toBe('09121234567');
		expect(normalMobile('0712345678')).toBeNull();
		expect(normalMobile('0912123456')).toBeNull();
	});

	it('warns only on a name without Persian letters', () => {
		expect(latinOnly('Rose')).toBe(true);
		expect(latinOnly('سالن Rose')).toBe(false);
		expect(latinOnly('۱۲۳')).toBe(false);
	});

	it('ships every pack in packs/ but the demonstration ones, and no city twice', () => {
		// A demo_only pack is applied only with --demo, which a request does not send.
		const packs = import.meta.glob<{ demo_only?: boolean }>('../../../../../../packs/*/pack.json', {
			eager: true,
			import: 'default'
		});
		const dirs = Object.entries(packs)
			.filter(([, pack]) => !pack.demo_only)
			.map(([path]) => path.split('/').at(-2));
		expect(PACKS.map((p) => p.id).sort()).toEqual(dirs.sort());
		expect(new Set(CITIES).size).toBe(CITIES.length);
	});

	it('offers exactly the looks each pack has, with the pack\'s own labels', () => {
		const packs = import.meta.glob<{ default: { directions?: { id: string; label: string; about?: string }[] } }>(
			'../../../../../../packs/*/pack.json',
			{ eager: true }
		);
		for (const [path, mod] of Object.entries(packs)) {
			const id = path.split('/').at(-2)!;
			const want = (mod.default.directions ?? []).map((d) => ({ id: d.id, label: d.label, about: d.about ?? '' }));
			expect(looksOf(id), id).toEqual(want);
		}
		expect(Object.keys(LOOKS).every((p) => PACKS.some((x) => x.id === p))).toBe(true);
		expect(looksOf('their-own')).toEqual([]);
	});
});

describe('the details shown on the site', () => {
	it('takes a blank, and the forms the server takes', () => {
		for (const f of DETAIL_FIELDS) expect(detailOk(f, '  '), f).toBe(true);
		expect(detailOk('public_phone', '۰۲۱ 0000 0000')).toBe(true);
		expect(detailOk('public_mobile', '+98 900 000 0000')).toBe(true);
		expect(detailOk('map_link', 'https://example.com/map?q=1')).toBe(true);
		expect(detailOk('instagram', '@example_page')).toBe(true);
		expect(detailOk('instagram', 'https://www.instagram.com/example.page/')).toBe(true);
		expect(detailOk('hours', 'شنبه تا چهارشنبه ۹ تا ۱۷')).toBe(true);
	});

	it('refuses the wrong form and anything over the limit', () => {
		expect(detailOk('public_phone', 'call me')).toBe(false);
		expect(detailOk('public_phone', '123')).toBe(false);
		expect(detailOk('public_mobile', '0'.repeat(21))).toBe(false);
		expect(detailOk('map_link', 'http://example.com/map')).toBe(false);
		expect(detailOk('map_link', 'https://example.com/a b')).toBe(false);
		expect(detailOk('instagram', 'two words')).toBe(false);
		expect(detailOk('instagram', 'https://example.com/page')).toBe(false);
		expect(detailOk('address', 'خط اول\nخط دوم')).toBe(false);
		for (const f of ['address', 'hours', 'tagline'] as const) {
			expect(detailOk(f, 'ش'.repeat(DETAIL_MAX[f])), f).toBe(true);
			expect(detailOk(f, 'ش'.repeat(DETAIL_MAX[f] + 1)), f).toBe(false);
		}
	});

	it('sends only what was filled in, trimmed', () => {
		expect(
			detailsToSend({ public_phone: ' 021 0000 0000 ', public_mobile: '', address: '  ', map_link: '', instagram: 'example_page', hours: '', tagline: '' })
		).toEqual({ public_phone: '021 0000 0000', instagram: 'example_page' });
	});
});

describe('demo from an opportunity (#415)', () => {
	it('builds the demo address from the site and the zone', () => {
		expect(demoUrl('klinik-taban', 'karbaft.ir')).toBe('https://klinik-taban.karbaft.ir');
		expect(demoUrl('klinik-taban', null)).toBeNull();
		expect(demoUrl('klinik-taban', '')).toBeNull();
		expect(demoUrl('Klinik', 'karbaft.ir')).toBeNull();
		expect(demoUrl('a b', 'karbaft.ir')).toBeNull();
	});

	it('prefills the form from the query, with a safe pack and opportunity id', () => {
		const p = (q: string) => prefillFromQuery(new URLSearchParams(q));
		expect(p('opp=0193-ab_c&business=%DA%A9%D9%84%DB%8C%D9%86%DB%8C%DA%A9&city=%D8%B4%DB%8C%D8%B1%D8%A7%D8%B2&pack=dental')).toEqual({
			business: 'کلینیک',
			city: 'شیراز',
			pack: 'dental',
			opp: '0193-ab_c'
		});
		expect(p('pack=nope').pack).toBe('professional');
		expect(p('')).toEqual({ business: '', city: '', pack: 'professional', opp: null });
		expect(p('opp=a/../b').opp).toBeNull();
		expect(p('opp=' + 'a'.repeat(65)).opp).toBeNull();
		expect(p('business=' + 'x'.repeat(300)).business.length).toBe(100);
	});

	it('builds the tracking link from an origin and a tag', () => {
		expect(trackingLink('https://karbaft.ir', 'a1b2c3d4e5f6')).toBe('https://karbaft.ir/d/a1b2c3d4e5f6');
		expect(trackingLink('https://karbaft.ir/', 'a1b2c3d4e5f6')).toBe('https://karbaft.ir/d/a1b2c3d4e5f6');
	});
});
