import { render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { session } from '$lib/session.svelte';
import { formatValue } from './format';
import StatCard from './StatCard.svelte';

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const plain = (s: string) => s.replace(/[\u200e\u200f\u061c\u00a0]/g, ' ').trim();
afterEach(() => (session.currency = ''));

describe("a number in the site's own money", () => {
	it('toman on a rial site, euro on a euro site, the bare number until the currency is known', () => {
		session.currency = 'IRR';
		expect(formatValue(250_000_000, 'money')).toBe('۲۵٬۰۰۰٬۰۰۰ تومان');
		expect(formatValue(0, 'money')).toBe('۰ تومان');
		session.currency = 'EUR';
		expect(plain(formatValue(12_50, 'money'))).toContain('۱۲٫۵۰');
		expect(formatValue(12_50, 'money')).toContain('€');
		expect(formatValue(0, 'money')).toContain('€');
		session.currency = '';
		expect(formatValue(1250, 'money')).toBe('۱٬۲۵۰');
	});

	it('rial is rial whatever the site counts in', () => {
		session.currency = 'EUR';
		expect(formatValue(0, 'rial')).toBe('۰ ریال');
	});
});

describe('a card is low by itself where there is nothing to compare', () => {
	const low = (props: object) => {
		const { unmount } = render(StatCard, { label: 'الف', value: 3, ...props });
		const is = screen.getByRole('article', { name: 'الف' }).classList.contains('low');
		unmount();
		return is;
	};
	it('no comparison and no strip: low', () => expect(low({ compare: false })).toBe(true));
	it('a period that is not there yet, or a strip: the full card', () => {
		expect(low({ previous: null })).toBe(false);
		expect(low({ previous: 2 })).toBe(false);
		expect(low({ compare: false, series: [1, 2, 3] })).toBe(false);
	});
});
