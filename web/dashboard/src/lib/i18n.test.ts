import { describe, expect, it, vi } from 'vitest';
import { readLocale, resolve } from './i18n';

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
