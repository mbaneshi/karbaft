import { describe, expect, it, vi } from 'vitest';
import { offeredLocales, parseOffered, readLocale, resolve } from './i18n';

describe('resolve', () => {
	const fa = { a: 'الف', nested: { b: 'ب', c: 'ج' }, list: ['یک', 'دو'], f: (n: number) => `${n} مورد` };
	const en = { a: 'A', nested: { b: 'B', c: 'C' }, list: ['one', 'two'], f: (n: number) => `${n} items` };

	it('returns the Persian source untouched for fa', () => {
		expect(resolve('fa', fa, en)).toBe(fa);
	});

	it('returns the English twin for en, including nested objects, lists and functions', () => {
		const out = resolve('en', fa, en);
		expect(out.a).toBe('A');
		expect(out.nested.c).toBe('C');
		expect(out.list).toEqual(['one', 'two']);
		expect(out.f(3)).toBe('3 items');
	});

	it('falls back to Persian for a key the English twin lacks', () => {
		const partial = { a: 'A' } as unknown as typeof fa;
		const out = resolve('en', fa, partial);
		expect(out.a).toBe('A');
		expect(out.nested.b).toBe('ب');
		expect(out.f(2)).toBe('2 مورد');
	});
});

describe('readLocale', () => {
	it('accepts only known codes and defaults to fa', () => {
		expect(readLocale('en')).toBe('en');
		expect(readLocale('fa')).toBe('fa');
		expect(readLocale('de')).toBe('fa');
		expect(readLocale(null)).toBe('fa');
	});
});

describe('English page load', () => {
	it('shows Gregorian dates, Latin digits and ltr', async () => {
		const { vi } = await import('vitest');
		localStorage.setItem('karb.dashboard.lang', 'en');
		vi.resetModules();
		const i18n = await import('./i18n');
		const { jalali } = await import('./jalali');
		const { faDigits } = await import('./components/digits');
		expect(i18n.LOCALE).toBe('en');
		expect(i18n.DIR).toBe('ltr');
		expect(jalali('2026-12-18T10:00:00Z')).toMatch(/2026/);
		expect(faDigits(12)).toBe('12');
		const { SHELL } = await import('./messages/shell');
		expect(SHELL.signOut).toBe('Sign out');
		localStorage.removeItem('karb.dashboard.lang');
	});
});

describe('the language a page starts in', () => {
	it('is Persian, unless the site asks for English', () => {
		expect(readLocale(null)).toBe('fa');
		expect(readLocale(null, 'en')).toBe('en');
	});

	it("is a person's own choice over the site's", () => {
		expect(readLocale('fa', 'en')).toBe('fa');
		expect(readLocale('en')).toBe('en');
	});
});

describe('the small joins', () => {
	const at = async (lang: string | null) => {
		vi.resetModules();
		if (lang) localStorage.setItem('karb.dashboard.lang', lang);
		else localStorage.removeItem('karb.dashboard.lang');
		const m = await import('./i18n');
		return [m.COMMA, m.spanText('1', '9')];
	};
	it('follow the dashboard language', async () => {
		expect(await at('en')).toEqual([', ', '1 to 9']);
		expect(await at(null)).toEqual(['، ', 'از 1 تا 9']);
	});
});

describe('Portuguese', () => {
	const fa = { a: 'الف', nested: { b: 'ب', c: 'ج' }, list: ['یک', 'دو'], f: (n: number) => `${n} مورد` };
	const en = { a: 'A', nested: { b: 'B', c: 'C' }, list: ['one', 'two'], f: (n: number) => `${n} items` };
	const pt = { a: 'Á', nested: { b: 'Bê' }, f: (n: number) => `${n} itens` } as unknown as typeof fa;

	it('uses the Portuguese twin, then English, never Persian while English has the key', () => {
		const out = resolve('pt', fa, en, pt);
		expect(out.a).toBe('Á');
		expect(out.nested.b).toBe('Bê');
		expect(out.nested.c).toBe('C'); // missing in Portuguese: English
		expect(out.list).toEqual(['one', 'two']);
		expect(out.f(2)).toBe('2 itens');
	});

	it('falls back to English for everything when there is no Portuguese twin', () => {
		const out = resolve('pt', fa, en);
		expect(out.a).toBe('A');
		expect(out.f(3)).toBe('3 items');
	});

	it('keeps Persian only where English lacks the key too', () => {
		const partial = { a: 'A' } as unknown as typeof fa;
		const out = resolve('pt', fa, partial, {} as typeof fa);
		expect(out.a).toBe('A');
		expect(out.nested.b).toBe('ب');
	});

	it('reads pt from a choice or from the page the server marked', () => {
		expect(readLocale('pt')).toBe('pt');
		expect(readLocale(null, 'pt')).toBe('pt');
		expect(readLocale('fa', 'pt')).toBe('fa');
		expect(readLocale(null, 'de')).toBe('fa');
	});

	it('is left to right with Gregorian dates, Latin digits and European formats', async () => {
		localStorage.setItem('karb.dashboard.lang', 'pt');
		vi.resetModules();
		const i18n = await import('./i18n');
		const { jalali } = await import('./jalali');
		const { faDigits } = await import('./components/digits');
		const { MONTHS, WEEKDAYS_SHORT } = await import('./components/jalaliCalendar');
		expect(i18n.LOCALE).toBe('pt');
		expect(i18n.LATIN).toBe(true);
		expect(i18n.DIR).toBe('ltr');
		expect(i18n.NUMBER_TAG).toBe('pt-PT');
		expect(i18n.DATE_TAG).toBe('pt-PT');
		expect(i18n.COMMA).toBe(', ');
		expect(i18n.spanText('3 dez', '9 dez')).toBe('3 dez a 9 dez');
		expect(jalali('2026-12-18T10:00:00Z')).toMatch(/2026/);
		expect(faDigits(12)).toBe('12');
		expect(MONTHS[2]).toBe('Março');
		expect(WEEKDAYS_SHORT[0]).toBe('Seg');
		expect(12345.6.toLocaleString(i18n.NUMBER_TAG)).toBe('12\u00a0345,6');
		const { SHELL } = await import('./messages/shell');
		// Portuguese, or English where a twin is still missing; never Persian.
		expect(SHELL.signOut).toMatch(/^[A-Za-zÀ-ÿ ]+$/);
		localStorage.removeItem('karb.dashboard.lang');
	});
});

describe('the languages the switch offers', () => {
	it('reads the list the page carries, in the dashboard\'s own order, and ignores what it does not know', () => {
		expect(parseOffered('pt,en')).toEqual(['en', 'pt']);
		expect(parseOffered(' en , xx , pt ')).toEqual(['en', 'pt']);
		expect(parseOffered('xx')).toBeNull();
		expect(parseOffered('')).toBeNull();
		expect(parseOffered(null)).toBeNull();
	});

	it('offers Persian and English with no list, and Portuguese only where it belongs', () => {
		expect(offeredLocales(null, null, 'fa')).toEqual(['fa', 'en']);
		expect(offeredLocales(null, 'en', 'en')).toEqual(['fa', 'en']);
		expect(offeredLocales(null, 'pt', 'en')).toEqual(['fa', 'en', 'pt']);
		expect(offeredLocales(null, null, 'pt')).toEqual(['fa', 'en', 'pt']);
	});

	it('offers exactly the listed languages, so a Portuguese site can leave Persian out', () => {
		expect(offeredLocales(['en', 'pt'], 'pt', 'pt')).toEqual(['en', 'pt']);
		expect(offeredLocales(['en', 'pt'], 'pt', 'en')).toEqual(['en', 'pt']);
	});

	it('keeps the language a person already chose, even when the site does not list it', () => {
		expect(offeredLocales(['en', 'pt'], 'pt', 'fa')).toEqual(['fa', 'en', 'pt']);
	});
});
