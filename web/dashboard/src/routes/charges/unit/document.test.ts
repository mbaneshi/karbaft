import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
vi.mock('$app/state', () => ({ page: { params: { id: 'u1' }, url: new URL('http://site.test/admin/charges/unit/u1') } }));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
import { NETWORK_ERROR } from '$lib/api';
import { forgetModules } from '$lib/api/modules';
import { MONEY } from '$lib/messages/money';
import { TREE_KEY } from '$lib/screens';
import { showAmount } from '$lib/money';
import { session } from '$lib/session.svelte';
import { money } from '../logic';
import { CHARGES } from '../messages';
import Unit from './[id]/+page.svelte';

/** The unit's account drawn from its document, held to what today's page says of the same answers (`account.test.ts`). */
const text = (label: string, more: object = {}) => ({ type: 'string', 'x-label': label, ...more });
const rial = (label: string) => ({ type: 'integer', 'x-label': label, 'x-money': true });
const part = (list: boolean, properties: object) => ({ list, schema: { type: 'object', properties } });
const READ = {
	name: 'charges.unit_account', label: 'حساب', shape: 'listed', filters: ['unit'], fields: ['balance_rial', 'lines'], route: 'GET /v1/reads/{name}', permission: 'charges_ledger:read',
	parts: {
		account: part(false, { balance_rial: rial('مانده') }),
		lines: part(true, { month: text('ماه', { 'x-month': true }), amount_rial: rial('مبلغ'), title: text('شرح'), paid_on: text('روز پرداخت', { 'x-widget': 'date' }), tracking: text('شمارهٔ پیگیری'), reversed: { type: 'boolean', 'x-label': 'برگشت خورده' } })
	}
};
const LINES = [
	{ month: '1405-10', amount_rial: -5_000_000, title: 'پرداخت', paid_on: '2027-01-09', tracking: '123456', reversed: true },
	{ month: '1405-09', amount_rial: 85_000_000, title: 'اجاره', paid_on: '', tracking: '', reversed: false }
];
let lines: typeof LINES;
let asked: string[];
let down: boolean;
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

beforeEach(() => {
	forgetModules();
	localStorage.setItem(TREE_KEY, '1');
	session.currency = 'IRR';
	[lines, asked, down] = [LINES, [], false];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (input: RequestInfo | URL) => {
			const url = new URL(String(input), 'http://site.test');
			if (url.pathname === '/v1/modules') return json([{ id: 'charges', enabled: true, entities: [] }]);
			if (url.pathname === '/v1/views') return json({ views: [], reads: [READ] });
			if (url.pathname === '/v1/entities/charges_unit/u1') {
				if (down) throw new TypeError('offline');
				return json({ id: 'u1', version: 1, data: { label: '12' }, updated_at: '' });
			}
			if (url.pathname !== '/v1/reads/charges.unit_account') throw new Error(`not expected: ${url}`);
			asked.push(url.search);
			return json({ account: { balance_rial: 80_000_000 }, lines });
		})
	);
});
afterEach(() => {
	cleanup();
	localStorage.removeItem(TREE_KEY);
	session.currency = '';
	vi.unstubAllGlobals();
});
const rows = () => within(screen.getByRole('grid', { name: CHARGES.lines })).getAllByRole('row').slice(1).map((r) => within(r).getAllByRole('gridcell').map((c) => c.textContent?.replace(/\s+/g, ' ').trim()));

describe("a unit's account from its document", () => {
	it('names the unit, says what it owes in toman and leads back', async () => {
		render(Unit);
		await screen.findByRole('heading', { level: 1, name: CHARGES.unit('۱۲') });
		expect(within(await screen.findByRole('article', { name: CHARGES.balance })).getByText(money(80_000_000))).toBeTruthy();
		expect(screen.getByRole('link', { name: CHARGES.title }).getAttribute('href')).toMatch(/\/charges$/);
	});

	it('lists every line in the order given, its month in words and its amount in toman', async () => {
		render(Unit);
		await screen.findByText('اجاره');
		const [paid, rent] = rows();
		expect(paid.slice(0, 2)).toEqual(['پرداخت', 'دی ۱۴۰۵']);
		expect(paid[2]).toContain('۱۹ دی');
		expect(paid.slice(3)).toEqual(['123456', showAmount(-5_000_000, 'IRR'), 'بله']);
		expect(rent.slice(0, 2)).toEqual(['اجاره', 'آذر ۱۴۰۵']);
		expect(rent.slice(4)).toEqual([money(85_000_000), 'خیر']);
	});

	it('asks for this unit, and once', async () => {
		render(Unit);
		await screen.findByText('اجاره');
		expect(new Set(asked)).toEqual(new Set(['?unit=u1']));
		expect(asked).toHaveLength(1);
	});

	it('says an amount is unknown until the currency is known', async () => {
		session.currency = '';
		render(Unit);
		await screen.findByText('اجاره');
		expect(rows()[1][4]).toBe(MONEY.unknown);
		session.currency = 'IRR';
		await waitFor(() => expect(rows()[1][4]).toBe(money(85_000_000)));
	});

	it('says that there is nothing yet', async () => {
		lines = [];
		render(Unit);
		await screen.findByText(CHARGES.noLines);
	});

	it('says that the network failed, and asks again when told to', async () => {
		down = true;
		render(Unit);
		const alert = await screen.findByRole('alert');
		expect(alert.textContent).toContain(NETWORK_ERROR);
		down = false;
		await fireEvent.click(alert.querySelector('button')!);
		await screen.findByText('اجاره');
	});

	it('has no button that writes', async () => {
		render(Unit);
		await screen.findByText('اجاره');
		for (const name of [CHARGES.addCharge, CHARGES.reverse]) expect(screen.queryByRole('button', { name })).toBeNull();
	});
});
