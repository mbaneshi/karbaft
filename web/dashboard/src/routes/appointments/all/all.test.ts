import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));

import { goto } from '$app/navigation';
import { NETWORK_ERROR } from '$lib/api';
import { forgetModules } from '$lib/api/modules';
import { jalali } from '$lib/jalali';
import { APPT } from '../messages';
import Page from './+page.svelte';

/**
 * `/appointments/all` as it is today, held before it is drawn from a document:
 * the same tests must stay green, unchanged. So the network answers here and no
 * function of the page is replaced: the command's address and the read's give
 * the same rows.
 */
type Row = Record<string, string>;
const row = (id: string, more: Row = {}): Row => ({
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
const status = {
	type: 'string',
	enum: ['booked', 'attended'],
	'x-labels': ['ثبت‌شده', 'آمده']
};
const module = {
	id: 'appointments',
	enabled: true,
	entities: [{ type: 'booking', schema: { properties: { status } } }]
};

let ahead: Row[];
let gone: Row[];
/** What the next answers of the list are, in place of its rows. */
let refuse: (() => Promise<Response>) | null;
/** Each list that was asked for: were the past ones wanted? */
let asked: boolean[];
const json = (body: unknown, code = 200) =>
	new Response(JSON.stringify(body), {
		status: code,
		headers: {
			'content-type': code < 400 ? 'application/json' : 'application/problem+json'
		}
	});

beforeEach(() => {
	forgetModules();
	ahead = [row('b1'), row('b2', { name: 'سارا', status: 'confirmed' })];
	gone = [row('g1', { status: 'attended' })];
	refuse = null;
	asked = [];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
			const url = new URL(input instanceof Request ? input.url : String(input), 'http://site.test');
			if (url.pathname.endsWith('/v1/modules')) return json([module]);
			if (/\/v1\/(commands\/appointment|reads\/appointments)\.upcoming$/.test(url.pathname)) {
				const past = url.searchParams.get('past') === 'true' || (typeof init?.body === 'string' && JSON.parse(init.body).past === true);
				asked.push(past);
				return refuse
					? refuse()
					: json({
							bookings: past ? gone : ahead,
							waiting: 0,
							ahead: { waiting: 0 }
						});
			}
			throw new Error(`not expected: ${url.pathname}`);
		})
	);
});
afterEach(() => {
	cleanup();
	vi.unstubAllGlobals();
	vi.clearAllMocks();
});

const press = (name: string) => fireEvent.click(screen.getByRole('button', { name }));
const pressed = (name: string) => screen.getByRole('button', { name }).getAttribute('aria-pressed');

describe('every booking, by its own time', () => {
	it('lists the ones ahead, in the order given, each with its eight facts', async () => {
		render(Page);
		const table = await screen.findByRole('table', { name: APPT.allBookings });
		expect(
			within(table)
				.getAllByRole('columnheader')
				.map((h) => h.textContent)
		).toEqual(Object.values(APPT.col));
		const rows = within(table).getAllByRole('row').slice(1);
		const cells = rows.map((r) =>
			within(r)
				.getAllByRole('cell')
				.map((c) => c.textContent?.trim())
		);
		const changed = jalali('2026-12-30T08:00:00Z');
		expect(cells).toEqual([
			['شنبه ۱۹ دی', '۰۹:۰۰', 'بیمار b1', 'معاینه', 'دکتر الف', 'ثبت‌شده', 'T-b1', changed],
			// A status the record type has no word for is shown as it is.
			['شنبه ۱۹ دی', '۰۹:۰۰', 'سارا', 'معاینه', 'دکتر الف', 'confirmed', 'T-b2', changed]
		]);
		expect(asked).toEqual([false]);
	});

	it('leads to each booking, to the day and to the search', async () => {
		render(Page);
		expect((await screen.findByRole('link', { name: 'سارا' })).getAttribute('href')).toMatch(/\/e\/booking\/b2$/);
		expect(screen.getByRole('link', { name: APPT.search }).getAttribute('href')).toMatch(/\/e\/booking$/);
		await press(APPT.title);
		expect(goto).toHaveBeenCalledWith(expect.stringMatching(/\/appointments$/));
	});

	it('changes to the past ones and back, and says which it shows', async () => {
		render(Page);
		await screen.findByText('سارا');
		expect([pressed(APPT.ahead), pressed(APPT.past)]).toEqual(['true', 'false']);
		await press(APPT.past);
		await screen.findByText('بیمار g1');
		expect(screen.queryByText('سارا')).toBeNull();
		expect([pressed(APPT.ahead), pressed(APPT.past)]).toEqual(['false', 'true']);
		await press(APPT.ahead);
		await screen.findByText('سارا');
		expect(asked).toEqual([false, true, false]);
	});

	it('says there is none, in the words of the side it shows', async () => {
		ahead = [];
		gone = [];
		render(Page);
		await screen.findByText(APPT.noneAhead);
		expect(screen.queryByRole('table')).toBeNull();
		await press(APPT.past);
		await screen.findByText(APPT.nonePast);
	});

	it('waits with no table and no word of there being none', async () => {
		refuse = () => new Promise(() => {});
		render(Page);
		await waitFor(() => expect(asked).toHaveLength(1));
		expect(screen.queryByRole('table')).toBeNull();
		expect(screen.queryByText(APPT.noneAhead)).toBeNull();
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('says that the network failed, and asks again when told to', async () => {
		refuse = () => Promise.reject(new TypeError('no network'));
		render(Page);
		const alert = await screen.findByRole('alert');
		expect(alert.textContent).toContain(NETWORK_ERROR);
		expect(screen.queryByRole('table')).toBeNull();
		refuse = null;
		await fireEvent.click(within(alert).getByRole('button'));
		await screen.findByText('سارا');
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it.each([
		['a person without the right', 403, 'forbidden'],
		['a site where booking is off', 404, 'module.disabled']
	])('gives %s an error and no row', async (_who, code, type) => {
		refuse = async () =>
			json(
				{
					type: 'about:blank',
					title: 'refused',
					status: code,
					code: type,
					detail: 'refused'
				},
				code
			);
		render(Page);
		expect((await screen.findByRole('alert')).textContent?.trim()).toBeTruthy();
		expect(screen.queryByRole('table')).toBeNull();
		expect(screen.queryByText(APPT.noneAhead)).toBeNull();
	});
});
