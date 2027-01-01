import { KIT_DATA } from '$lib/messages/kit-data';
import { render } from '@testing-library/svelte';
import { afterEach, beforeAll, describe, expect, it } from 'vitest';
import type { ViewNode } from '$lib/api/views';
import { session } from '$lib/session.svelte';
import { givenReads } from '$lib/view/reads';
import ViewTree from '$lib/view/ViewTree.svelte';
import { formatValue } from './format';
import { warmViews } from '$lib/view/registry';

beforeAll(async () => void (await warmViews()));

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const plain = (s: string) => s.replace(/[\u200e\u200f\u061c\u00a0]/g, ' ').trim();
afterEach(() => (session.currency = ''));

describe("a number in the site's own money", () => {
	it('toman on a rial site, euro on a euro site, unknown until the currency is, never a bare number', () => {
		session.currency = 'IRR';
		expect(formatValue(250_000_000, 'money')).toBe('۲۵٬۰۰۰٬۰۰۰ تومان');
		expect(formatValue(0, 'money')).toBe('۰ تومان');
		session.currency = 'EUR';
		expect(plain(formatValue(12_50, 'money'))).toContain('۱۲٫۵۰');
		expect(formatValue(12_50, 'money')).toContain('€');
		expect(formatValue(0, 'money')).toContain('€');
		session.currency = '';
		expect(formatValue(1250, 'money')).toBe(KIT_DATA.unknown);
	});

	it('rial is rial whatever the site counts in', () => {
		session.currency = 'EUR';
		expect(formatValue(0, 'rial')).toBe('۰ ریال');
	});
});

describe('how tall a card is, its row says', () => {
	const SOURCE = (import.meta.glob('./StatCard.svelte', { query: '?raw', import: 'default', eager: true }) as Record<string, string>)['./StatCard.svelte'];
	const ROW = '[data-cards]:not(:has(.stat.full))';
	const card = (id: string, props: object = {}): ViewNode => ({ id, type: 'stat-card', props: { label: id, value: 3, ...props } });
	/** The names of the cards that the low style takes. */
	const low = (...nodes: ViewNode[]) => {
		const { container, unmount } = render(ViewTree, { root: { id: '', type: 'view', props: {}, children: nodes }, reads: givenReads({}) });
		const names = [...container.querySelectorAll(`${ROW} .stat`)].map((c) => c.getAttribute('aria-label'));
		unmount();
		return names;
	};
	const row = (...children: ViewNode[]): ViewNode => ({ id: 'row', type: 'view-grid', props: {}, children });
	const plainCard = { compare: false };

	it('the style is the rule tried here', () => {
		expect(SOURCE).toContain(`:global(${ROW}) .stat {`);
		expect(SOURCE).toContain(`:global(${ROW}) .value {`);
	});
	it('a row with nothing to compare is low', () => expect(low(row(card('a', plainCard), card('b', plainCard)))).toEqual(['a', 'b']));
	it('one card with a comparison, or a period that is not there yet, keeps the whole row tall', () => {
		expect(low(row(card('a', plainCard), card('b', { previous: 2 })))).toEqual([]);
		expect(low(row(card('a', plainCard), card('b', { previous: null })))).toEqual([]);
	});
	it('a strip does too', () => expect(low(row(card('a', plainCard), card('b', { compare: false, series: [1, 2, 3] })))).toEqual([]));
	it('a card in no row is tall', () => expect(low(card('a', plainCard))).toEqual([]));
});
