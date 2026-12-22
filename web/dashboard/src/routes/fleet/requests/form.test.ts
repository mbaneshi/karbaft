import { describe, expect, it } from 'vitest';
import { CITIES, PACKS, checkSite, demoUrl, latinOnly, normalMobile, prefillFromQuery, suggestSite, trackingLink } from './form';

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
