import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

const at = vi.hoisted(() => ({ page: { url: new URL('http://site.test/admin/charges'), params: {} } }));
vi.mock('$app/state', () => at);
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

import { goto } from '$app/navigation';
import { forgetModules } from '$lib/api/modules';
import { GUIDE_UI } from '$lib/messages/guides';
import { MONEY } from '$lib/messages/money';
import { TREE_KEY } from '$lib/screens';
import { session } from '$lib/session.svelte';
import { warmViews } from '$lib/view/registry';
import Expenses from './expenses/+page.svelte';
import { GUIDE_LINK } from './guideLink';
import Leases from './leases/+page.svelte';
import { money, monthOptions, thisMonth } from './logic';
import { CHARGES } from './messages';
import Month from './+page.svelte';

// The look is right after drawing, so every view's code is here first.
beforeAll(async () => void (await warmViews()));

/**
 * The rent screens drawn from their documents: the lists and the sums, held to
 * what today's page says of the same answers. No button that writes is there
 * yet: each waits for a command that is taken once only.
 */
const text = (label: string, more: object = {}) => ({ type: 'string', 'x-label': label, ...more });
/** A text that is a number: a unit's. */
const number = (label: string) => text(label, { 'x-widget': 'number' });
const rial = (label: string) => ({ type: 'integer', 'x-label': label, 'x-money': true });
const part = (list: boolean, properties: object) => ({ list, schema: { type: 'object', properties } });
const read = (name: string, filters: string[], fields: string[], parts: object) => ({ name, label: name, shape: 'listed', filters, fields, route: 'GET /v1/reads/{name}', permission: 'charges_ledger:read', parts });
const READS = [
	read('charges.month', ['building', 'month'], ['expected_rial', 'received_rial', 'owed_rial', 'owing'], {
		month: part(false, { expected_rial: rial('باید برسد') }),
		owing: part(true, { unit_label: number('واحد'), tenant_name: text('مستأجر'), has_phone: { type: 'boolean', 'x-label': 'موبایل دارد' }, owed_rial: rial('مانده'), reminded_at: text('آخرین یادآوری', { 'x-widget': 'datetime' }) })
	}),
	read('charges.units', ['building'], ['units'], { units: part(true, { id: text('شناسه'), label: number('واحد') }) }),
	read('charges.expenses', ['building', 'month'], ['total_rial', 'expenses'], {
		sum: part(false, { total_rial: rial('جمع') }),
		expenses: part(true, { title: text('شرح'), category: text('نوع', { enum: ['lift', 'other'], 'x-labels': ['آسانسور', 'دیگر'] }), spent_on: text('روز', { 'x-widget': 'date' }), amount_rial: rial('مبلغ'), reversed: { type: 'boolean', 'x-label': 'برگشت' } })
	}),
	read('charges.leases', ['building'], ['leases'], {
		leases: part(true, { id: text('شناسه'), unit_label: number('واحد'), tenant_name: text('مستأجر'), rent_rial: rial('اجارهٔ ماهانه'), until: text('پایان', { 'x-widget': 'date' }), ends_soon: { type: 'boolean', 'x-label': 'رو به پایان' } })
	})
];
const ANSWERS: Record<string, unknown> = {
	'charges.month': {
		month: { expected_rial: 170_000_000, received_rial: 0, owed_rial: 255_000_000 },
		owing: [{ unit_label: '12', tenant_name: 'مستأجر نمونه', has_phone: false, owed_rial: 255_000_000, reminded_at: null }]
	},
	'charges.units': { units: [{ id: 'u1', label: '12' }] },
	'charges.expenses': { sum: { total_rial: 7_000_000 }, expenses: [{ title: 'سرویس', category: 'lift', spent_on: '2027-01-09', amount_rial: 7_000_000, reversed: false }] },
	'charges.leases': { leases: [{ id: 'l1', unit_label: '12', tenant_name: 'مستأجر نمونه', rent_rial: 85_000_000, until: '2027-01-09', ends_soon: true }] }
};

let asked: Record<string, string>[];
let buildings: string[];
const json = (body: unknown) => new Response(JSON.stringify(body), { headers: { 'content-type': 'application/json' } });

beforeEach(() => {
	forgetModules();
	localStorage.setItem(TREE_KEY, '1');
	session.currency = 'IRR';
	at.page.url = new URL('http://site.test/admin/charges');
	asked = [];
	buildings = ['b1', 'b2'];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (input: RequestInfo | URL) => {
			const url = new URL(String(input), 'http://site.test');
			if (url.pathname === '/v1/modules') return json([{ id: 'charges', enabled: true, entities: [] }]);
			if (url.pathname === '/v1/views') return json({ views: [], reads: READS });
			if (url.pathname === '/v1/entities/charges_building')
				return json({ items: buildings.map((id) => ({ id, version: 1, data: { title: `ساختمان ${id}` }, updated_at: '' })), next: null });
			const name = url.pathname.replace('/v1/reads/', '');
			if (!(name in ANSWERS)) throw new Error(`not expected: ${url}`);
			asked.push({ name, ...Object.fromEntries(url.searchParams) });
			return json(ANSWERS[name]);
		})
	);
});
afterEach(() => {
	cleanup();
	localStorage.removeItem(TREE_KEY);
	session.currency = '';
	vi.unstubAllGlobals();
	vi.clearAllMocks();
});

const rowsOf = (name: string) =>
	within(screen.getByRole('grid', { name }))
		.getAllByRole('row')
		.slice(1)
		.map((r) => within(r).getAllByRole('gridcell').map((c) => c.textContent?.replace(/\s+/g, ' ').trim()));

describe('the rent screens from their documents', () => {
	it('say the month in toman, as today: a sum in rials would read ten times as much', async () => {
		render(Month);
		await screen.findByText('مستأجر نمونه');
		for (const [label, amount] of [
			[CHARGES.expected, 170_000_000],
			[CHARGES.received, 0],
			[CHARGES.owed, 255_000_000]
		] as const)
			expect(within(await screen.findByRole('article', { name: label })).getByText(money(amount))).toBeTruthy();
		expect(rowsOf(CHARGES.whoOwes)).toEqual([['۱۲', 'مستأجر نمونه', money(255_000_000), 'خیر', '—خالی']]);
		expect(document.body.textContent).not.toContain('ریال');
		expect(document.body.textContent).toContain('تومان');
	});

	// G's case: the rows come before the site's currency. The card turned to toman and the row beside it
	// kept the bare number of rials, ten times as much.
	it('say an amount is unknown until the currency is known, then in toman, the cards and the rows alike', async () => {
		session.currency = '';
		render(Month);
		await screen.findByText('مستأجر نمونه');
		const card = within(screen.getByRole('article', { name: CHARGES.owed }));
		const row = () => rowsOf(CHARGES.whoOwes)[0][2];
		expect(card.getByText(MONEY.unknown)).toBeTruthy();
		expect(row()).toBe(MONEY.unknown);
		expect(document.body.textContent).not.toMatch(/۲۵[۰-۹٬]{4,}/);
		session.currency = 'IRR';
		await waitFor(() => expect(row()).toBe(money(255_000_000)));
		expect(card.getByText(money(255_000_000))).toBeTruthy();
		expect(screen.queryByText(MONEY.unknown)).toBeNull();
	});

	it('ask for the first building and this month, each read by the filters it has', async () => {
		render(Month);
		await screen.findByText('مستأجر نمونه');
		const month = thisMonth();
		await waitFor(() => expect(asked).toContainEqual({ name: 'charges.units', building: 'b1' }));
		expect(asked).toContainEqual({ name: 'charges.month', building: 'b1', month });
	});

	it('take the building and the month from the address, and put a choice there', async () => {
		const last = monthOptions()[3].value;
		at.page.url = new URL(`http://site.test/admin/charges?building=b2&month=${last}`);
		render(Month);
		await screen.findByText('مستأجر نمونه');
		expect(asked).toContainEqual({ name: 'charges.month', building: 'b2', month: last });
		const tabs = within(screen.getByRole('navigation', { name: CHARGES.tabs }));
		expect(tabs.getByRole('link', { name: CHARGES.allLeases }).getAttribute('href')).toBe(`/admin/charges/leases?building=b2&month=${last}`);
		expect(tabs.getByRole('link', { current: 'page' }).textContent).toBe(CHARGES.monthTab);
		await fireEvent.keyDown(screen.getByLabelText(CHARGES.building), { key: 'ArrowDown' });
		const first = await screen.findByRole('option', { name: 'ساختمان b1' });
		await fireEvent.pointerUp(first, { pointerType: 'mouse' });
		expect(goto).toHaveBeenCalledWith(`?building=b1&month=${last}`, expect.objectContaining({ replaceState: true }));
	});

	it('pass over a building or a month in the address that is none', async () => {
		at.page.url = new URL('http://site.test/admin/charges?building=zz&month=1300-01');
		render(Month);
		await screen.findByText('مستأجر نمونه');
		expect(asked).toContainEqual({ name: 'charges.month', building: 'b1', month: thisMonth() });
	});

	it('lead to the account of each unit', async () => {
		render(Month);
		expect((await screen.findByRole('link', { name: '۱۲' })).getAttribute('href')).toMatch(/\/charges\/unit\/u1$/);
	});

	it('list every expense of the building, not the chosen month only', async () => {
		render(Expenses);
		await screen.findByText('سرویس');
		expect(rowsOf(CHARGES.expensesTab)).toEqual([['سرویس', 'آسانسور', 'شنبه ۱۹ دی', money(7_000_000), 'خیر']]);
		expect(within(screen.getByRole('article', { name: CHARGES.total })).getByText(money(7_000_000))).toBeTruthy();
		expect(asked.every((a) => a.name === 'charges.expenses' && a.building === 'b1' && !('month' in a))).toBe(true);
	});

	it('list the leases, with their rent and which end soon', async () => {
		render(Leases);
		await screen.findByText('مستأجر نمونه');
		expect(rowsOf(CHARGES.allLeases)).toEqual([['۱۲', 'مستأجر نمونه', money(85_000_000), 'شنبه ۱۹ دی', 'بله']]);
		expect(screen.getByRole('link', { name: CHARGES.setup }).getAttribute('href')).toMatch(/\/charges\/setup$/);
	});

	it.each([
		['the month', Month],
		['the expenses', Expenses],
		['the leases', Leases]
	])('hold no button that writes on %s', async (_name, Page) => {
		render(Page);
		await screen.findAllByRole('gridcell');
		// The one there is says what the page is.
		expect(screen.queryAllByRole('button').map((b) => b.textContent?.trim()).filter((b) => b !== GUIDE_UI.what)).toEqual([]);
	});

	it('say where to begin on a site with no building', async () => {
		buildings = [];
		render(Month);
		await screen.findByText(CHARGES.noBuilding);
		expect(screen.getByRole('link', { name: GUIDE_LINK.firstMonth })).toBeTruthy();
		expect(screen.getByRole('link', { name: CHARGES.addBuilding }).getAttribute('href')).toMatch(/\/e\/charges_building\/new$/);
		expect(asked).toEqual([]);
	});
});
