import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

import { goto } from '$app/navigation';
import { NETWORK_ERROR } from '$lib/api';
import { forgetModules } from '$lib/api/modules';
import { jalali } from '$lib/jalali';
import { KIT } from '$lib/messages/kit';
import { TREE_KEY } from '$lib/screens';
import Past from '../past/+page.svelte';
import { APPT } from '../messages';
import Ahead from './+page.svelte';

/**
 * The two lists of bookings drawn from their documents, held to what
 * `all.test.ts` holds today's page to. What differs is meant: ahead and past
 * are two addresses with links between them that look as the two buttons do.
 */
const text = (label: string, more: object = {}) => ({ type: 'string', 'x-label': label, ...more });
const PROPERTIES = {
	id: text('شناسه'),
	date: text('تاریخ', { 'x-widget': 'date' }),
	day_label: text('روز'),
	start_label: text('ساعت'),
	service: text('خدمت'),
	provider: text('با'),
	name: text('نام'),
	status: text('وضعیت', { enum: ['booked', 'attended'], 'x-labels': ['ثبت‌شده', 'آمده'] }),
	tracking_code: text('کد پیگیری'),
	updated_at: text('آخرین تغییر', { 'x-widget': 'datetime' })
};
const READ = {
	name: 'appointments.upcoming',
	label: 'نوبت‌ها',
	shape: 'listed',
	filters: ['past', 'live', 'limit'],
	fields: ['waiting', 'bookings'],
	route: 'GET /v1/reads/{name}',
	permission: 'booking:read',
	parts: { ahead: { list: false, schema: { type: 'object', properties: {} } }, bookings: { list: true, schema: { type: 'object', properties: PROPERTIES } } }
};
const row = (id: string, more: object = {}) => ({
	id,
	date: '2027-01-09',
	day_label: 'شنبه ۱۹ دی',
	start_label: '۰۹:۰۰',
	service: 'معاینه',
	provider: 'دکتر الف',
	name: `بیمار ${id}`,
	status: 'booked',
	tracking_code: `T-${id}`,
	updated_at: '2026-12-30T08:00:00Z',
	...more
});

let rows: { ahead: object[]; past: object[] };
let enabled: boolean;
let refuse: (() => Promise<Response>) | null;
let asked: string[];
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

beforeEach(() => {
	forgetModules();
	localStorage.setItem(TREE_KEY, '1');
	rows = { ahead: [row('b1'), row('b2', { name: 'سارا', status: 'confirmed' })], past: [row('g1', { status: 'attended' })] };
	enabled = true;
	refuse = null;
	asked = [];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (input: RequestInfo | URL) => {
			const url = String(input);
			if (url === '/v1/modules') return json([{ id: 'appointments', enabled, entities: [] }]);
			if (url === '/v1/views') return json({ views: [], reads: [READ] });
			if (!url.startsWith('/v1/reads/appointments.upcoming?')) throw new Error(`not expected: ${url}`);
			asked.push(url.split('?')[1]);
			return refuse ? refuse() : json({ ahead: { waiting: 0 }, bookings: url.includes('past=true') ? rows.past : rows.ahead });
		})
	);
});
afterEach(() => {
	cleanup();
	localStorage.removeItem(TREE_KEY);
	vi.unstubAllGlobals();
	vi.clearAllMocks();
});

const cells = (r: HTMLElement) => within(r).getAllByRole('gridcell').map((c) => c.textContent?.trim());

describe('the bookings from their documents', () => {
	it('list the ones ahead, in the order given, each with its eight facts', async () => {
		render(Ahead);
		await screen.findByText('سارا');
		const table = screen.getByRole('grid', { name: APPT.allBookings });
		expect(within(table).getAllByRole('columnheader').map((h) => h.textContent?.trim())).toEqual(Object.values(APPT.col));
		const changed = jalali('2026-12-30T08:00:00Z');
		expect(within(table).getAllByRole('row').slice(1).map(cells)).toEqual([
			['شنبه ۱۹ دی', '۰۹:۰۰', 'بیمار b1', 'معاینه', 'دکتر الف', 'ثبت‌شده', 'T-b1', changed],
			['شنبه ۱۹ دی', '۰۹:۰۰', 'سارا', 'معاینه', 'دکتر الف', 'confirmed', 'T-b2', changed]
		]);
		expect(asked).toEqual(['past=false&limit=200']);
	});

	it('list the past ones at an address of their own', async () => {
		render(Past);
		await screen.findByText('بیمار g1');
		expect(asked).toEqual(['past=true&limit=200']);
	});

	it.each([
		['ahead', Ahead, APPT.ahead],
		['past', Past, APPT.past]
	])('lead from the %s ones to each other, the open one marked', async (_name, Page, current) => {
		render(Page);
		const nav = within(await screen.findByRole('navigation', { name: APPT.allBookings }));
		expect(nav.getByRole('link', { name: APPT.ahead }).getAttribute('href')).toMatch(/\/appointments\/all$/);
		expect(nav.getByRole('link', { name: APPT.past }).getAttribute('href')).toMatch(/\/appointments\/past$/);
		expect(nav.getByRole('link', { current: 'page' }).textContent).toBe(current);
	});

	it('lead to each booking by its name, to the day and to the search', async () => {
		render(Ahead);
		await screen.findByText('سارا');
		expect(screen.getByRole('link', { name: 'سارا' }).getAttribute('href')).toMatch(/\/e\/booking\/b2$/);
		// The whole row opens it too, and there is no button beside the name.
		expect(within(screen.getByRole('grid')).queryByRole('button')).toBeNull();
		await fireEvent.click(screen.getByText('T-b2'));
		expect(goto).toHaveBeenCalledWith(expect.stringMatching(/\/e\/booking\/b2$/));
		await fireEvent.click(screen.getByRole('button', { name: APPT.title }));
		expect(goto).toHaveBeenLastCalledWith(expect.stringMatching(/\/appointments$/));
		expect(screen.getByRole('link', { name: APPT.search }).getAttribute('href')).toMatch(/\/e\/booking$/);
	});

	it.each([
		['ahead', Ahead, APPT.noneAhead],
		['past', Past, APPT.nonePast]
	])('say there is none, in the words of the %s ones', async (_name, Page, words) => {
		rows = { ahead: [], past: [] };
		render(Page);
		await screen.findByText(words);
		expect(screen.queryByRole('grid')).toBeNull();
	});

	it('wait with no word of there being none', async () => {
		let answer = (_: Response) => {};
		refuse = () => new Promise((done) => (answer = done));
		render(Ahead);
		await waitFor(() => expect(asked).toHaveLength(1));
		expect(screen.queryByText(APPT.noneAhead)).toBeNull();
		expect(screen.queryByRole('alert')).toBeNull();
		// One question at a time is shared while it is open: it ends here.
		answer(json({ ahead: { waiting: 0 }, bookings: rows.ahead }));
		await screen.findByText('سارا');
	});

	it('say that the network failed, and ask again when told to', async () => {
		refuse = () => Promise.reject(new TypeError('no network'));
		render(Ahead);
		const alert = await screen.findByRole('alert');
		expect(alert.textContent).toContain(NETWORK_ERROR);
		refuse = null;
		await fireEvent.click(within(alert).getByRole('button'));
		await screen.findByText('سارا');
	});

	it('say so to a person without the right, and that booking is off where it is', async () => {
		refuse = async () => json({ title: 'no', status: 403, code: 'auth.forbidden', detail: 'no' }, 403);
		render(Ahead);
		await screen.findByText(KIT.noAccess);
		expect(screen.queryByRole('grid')).toBeNull();
		cleanup();
		forgetModules();
		enabled = false;
		asked = [];
		render(Ahead);
		await screen.findByText(APPT.off);
		expect(asked).toEqual([]);
	});
});

describe('the bookings’ table breaks its text onto lines, as today’s page does', () => {
	it('keeps a day, a time of change and nothing else of the text whole', async () => {
		localStorage.setItem(TREE_KEY, '1');
		const { container } = render(Ahead);
		await screen.findByText('سارا');
		expect(container.querySelector('table')).toHaveClass('wraps');
		const whole = [...container.querySelectorAll('tbody tr:first-child td.whole')].map((c) => c.getAttribute('data-label'));
		expect(whole).toEqual([APPT.col.day, APPT.col.updated]);
	});
});
