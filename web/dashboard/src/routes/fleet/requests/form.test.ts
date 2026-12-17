import { describe, expect, it } from 'vitest';
import { CITIES, PACKS, checkSite, latinOnly, normalMobile, suggestSite } from './form';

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

	it('ships every pack in packs/ and no city twice', () => {
		const dirs = Object.keys(import.meta.glob('../../../../../../packs/*/pack.json')).map((p) => p.split('/').at(-2));
		expect(PACKS.map((p) => p.id).sort()).toEqual(dirs.sort());
		expect(new Set(CITIES).size).toBe(CITIES.length);
	});
});
