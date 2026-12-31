import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
vi.mock('$app/state', () => ({ page: { params: { id: 'u1' }, url: new URL('http://site.test/admin/charges/unit/u1') } }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
import { NETWORK_ERROR } from '$lib/api';
import { forgetModules } from '$lib/api/modules';
import { session } from '$lib/session.svelte';
import { money } from '../logic';
import { CHARGES } from '../messages';
import Unit from './[id]/+page.svelte';

/**
 * One unit's account as today's page shows it, held before it is drawn from a
 * document: the network answers, nothing of the page is replaced.
 */
const LINES = [
	{ id: 9, kind: 'reversal', lease: 'l1', month: '1405-10', amount_rial: 5_000_000, title: 'برگشت پرداخت', paid_on: '', tracking: '', reverses: 7, reversed: false },
	{ id: 7, kind: 'payment', lease: 'l1', month: '1405-10', amount_rial: -5_000_000, title: 'پرداخت', paid_on: '2027-01-09', tracking: '123456', reverses: null, reversed: true },
	{ id: 5, kind: 'rent', lease: 'l1', month: '1405-09', amount_rial: 85_000_000, title: 'اجاره', paid_on: '', tracking: '', reverses: null, reversed: false }
];
let lines: typeof LINES;
let refuse: (() => Promise<Response>) | null;
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

beforeEach(() => {
	forgetModules();
	session.currency = 'IRR';
	lines = LINES;
	refuse = null;
	vi.stubGlobal(
		'fetch',
		vi.fn(async (input: RequestInfo | URL) => {
			const path = new URL(String(input), 'http://site.test').pathname;
			if (path === '/v1/entities/charges_unit/u1') return json({ id: 'u1', version: 1, data: { label: '12', building: 'b1' }, updated_at: '' });
			if (path === '/v1/entities/charges_lease') return json({ items: [], next: null, ref_titles: {} });
			if (path.endsWith('charges.unit.account')) return refuse ? refuse() : json({ balance_rial: 85_000_000, lines });
			throw new Error(`not expected: ${path}`);
		})
	);
});
afterEach(() => {
	cleanup();
	session.currency = '';
	vi.unstubAllGlobals();
});

const said = (el: Element) => el.textContent?.replace(/\s+/g, ' ').trim();

describe("a unit's account", () => {
	it('names the unit in the words and digits of the page, and what it owes', async () => {
		render(Unit);
		await screen.findByRole('heading', { level: 1, name: CHARGES.unit('۱۲') });
		await waitFor(() => expect(document.body.textContent).toContain(`${CHARGES.balance}: ${money(85_000_000)}`));
		expect(screen.getByRole('link', { name: CHARGES.title }).getAttribute('href')).toMatch(/\/charges$/);
	});

	it('lists every line, newest first: what for, its month in words, when and how it was paid, how much', async () => {
		render(Unit);
		await screen.findByText('اجاره');
		expect(screen.getAllByRole('listitem').map(said)).toEqual([
			`برگشت پرداخت · دی ۱۴۰۵ ${money(5_000_000)}`,
			`پرداخت · دی ۱۴۰۵ · ۱۹ دی · 123456 ${money(-5_000_000)} ${CHARGES.reversed}`,
			`اجاره · آذر ۱۴۰۵ ${money(85_000_000)} ${CHARGES.reverse}`
		]);
	});

	it('offers to put back only what was not put back, and never a putting back', async () => {
		render(Unit);
		await screen.findByText('اجاره');
		expect(screen.getAllByRole('button', { name: CHARGES.reverse })).toHaveLength(1);
	});

	it('says that there is nothing yet', async () => {
		lines = [];
		render(Unit);
		await screen.findByText(CHARGES.noLines);
	});

	it('says that the network failed, and asks again when told to', async () => {
		refuse = () => Promise.reject(new TypeError('offline'));
		render(Unit);
		const alert = await screen.findByRole('alert');
		expect(alert.textContent).toContain(NETWORK_ERROR);
		refuse = null;
		await fireEvent.click(alert.querySelector('button')!);
		await screen.findByText('اجاره');
	});

	it.each([[403, 'auth.forbidden'], [404, 'module.disabled']])('is an error and no list for who is refused (%i)', async (status, code) => {
		refuse = async () => json({ title: 'no', status, code, detail: 'no' }, status);
		render(Unit);
		await screen.findByRole('alert');
		expect(screen.queryByRole('listitem')).toBeNull();
		expect(screen.queryByText(CHARGES.noLines)).toBeNull();
	});
});
