import { afterEach, expect, it, vi } from 'vitest';
import { rial } from './format';

afterEach(() => localStorage.removeItem('karb.dashboard.lang'));
/** The first character that gives a text its direction. */
const first = (s: string) => /[\u200e\u200f\p{L}]/u.exec(s)?.[0];

it('an amount below zero keeps the direction of its words, so the unit stays after the number', () => {
	expect(first(rial(-1200))).toBe('\u200f');
	expect(rial(-1200)).toMatch(/−۱٬۲۰۰ ریال$/);
	expect(rial(1200)).toBe('۱٬۲۰۰ ریال');
	expect(rial(0)).toBe('۰ ریال');
});

it.each(['en', 'pt'])('has no such mark in %s', async (lang) => {
	localStorage.setItem('karb.dashboard.lang', lang);
	vi.resetModules();
	expect((await import('./format')).rial(-1200)).not.toMatch(/[\u200e\u200f]/);
});
