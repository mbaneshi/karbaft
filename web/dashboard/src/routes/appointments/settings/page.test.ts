import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { NETWORK_ERROR } from '$lib/api';
import { forgetModules } from '$lib/api/modules';
import { toasts } from '$lib/components';
import { faDigits } from '$lib/components/digits';
import { fieldMessage, problemMessage } from '$lib/messages';
import { Problem } from '$lib/api';
import { HOURS, SWITCHES } from '../messages';
import Page from './+page.svelte';

/**
 * The booking settings as today's page shows them, held before they are drawn
 * from a document: the notices of the working hours, and what is said when the
 * server refuses. The network answers, nothing of the page is replaced. Saving
 * and clearing are held in `settings.test.ts`, the hours' arithmetic in `hours.test.ts`.
 */
const schema = { type: 'object', 'x-order': ['key', 'horizon_days'], properties: { key: { enum: ['site'], 'x-label': 'ردیف' }, horizon_days: { type: ['integer', 'null'], minimum: 1, maximum: 365, 'x-label': 'چند روز جلوتر' } } };
const day = (weekday: string, start = '09:00', end = '13:00') => ({ weekday, ranges: [{ start, end }] });
const doctor = (id: string, name: string, days = [day('sat')]) => ({ id, name, dated_rules: 0, days });
const HOURS_OUT = { same: true, extra_openings: 0, inactive_with_hours: 0, providers: [doctor('p1', 'دکتر الف')] };

let hours: object;
let on: boolean;
let refuse: ((what: string) => Response | Promise<Response> | null) | null;
let wrote: string[];
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
const problem = (status: number, code: string, more: object = {}) => json({ title: 'no', status, code, detail: 'no', ...more }, status);
const inWords = (status: number, code: string) => problemMessage(new Problem({ status, code, title: '', detail: '' }));

beforeEach(() => {
	forgetModules();
	[hours, on, refuse, wrote] = [HOURS_OUT, true, null, []];
	vi.spyOn(toasts, 'show');
	vi.stubGlobal(
		'fetch',
		vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
			const path = new URL(String(input), 'http://site.test').pathname.replace(/^\/v1\//, '');
			const what = `${init?.method ?? 'GET'} ${path}`;
			const no = refuse?.(what);
			if (no) return no;
			if (path === 'modules') return json([{ id: 'appointments', enabled: true, entities: on ? [{ type: 'booking_settings', schema }] : [] }]);
			if (path === 'overview') return json({ services: { sms: { configured: true, providers: [] } } });
			if (what === 'GET entities/booking_settings') return json({ items: [{ id: 'r1', version: 3, data: { key: 'site', horizon_days: 60 } }], next: null });
			if (path === 'commands/appointment.hours.get') return json(hours);
			if (path === 'commands/appointment.find_slots') return json({ services: [], providers: [], slots: [] });
			wrote.push(what);
			if (path === 'commands/appointment.hours.set') return json({ saved: false, providers: 1, changed: [], bookings_outside: 0, closed_days: [] });
			if (path === 'entities/booking_settings/r1') return json({ version: 4 });
			throw new Error(`not expected: ${what}`);
		})
	);
});
afterEach(() => {
	cleanup();
	vi.unstubAllGlobals();
	vi.restoreAllMocks();
});
const card = () => screen.findByRole('region', { name: HOURS.title });

describe('the working hours', () => {
	it('show the days and the hours, and where the words on the pages are written', async () => {
		render(Page);
		const c = within(await card());
		await waitFor(() => expect((c.getAllByLabelText(HOURS.from)[0] as HTMLInputElement).value).toBe('09:00'));
		expect((c.getAllByLabelText(HOURS.to)[0] as HTMLInputElement).value).toBe('13:00');
		expect(c.getAllByRole('checkbox').map((b) => (b as HTMLInputElement).checked || b.getAttribute('aria-checked') === 'true')).toEqual([true, false, false, false, false, false, false]);
		expect(c.getByRole('link', { name: HOURS.toPages }).getAttribute('href')).toMatch(/\/e\/page$/);
		// One doctor: nobody to choose from.
		expect(c.queryByText(HOURS.who)).toBeNull();
		expect(c.queryByText(HOURS.uneven)).toBeNull();
	});

	it('say that a doctor comes first, and offer nothing to save', async () => {
		hours = { ...HOURS_OUT, providers: [] };
		render(Page);
		const c = within(await card());
		await c.findByText(HOURS.noDoctors);
		expect(c.queryByRole('button', { name: HOURS.save })).toBeNull();
	});

	it('say what stands apart from them: dated openings with the way there, and doctors who are switched off', async () => {
		hours = { ...HOURS_OUT, extra_openings: 3, inactive_with_hours: 2 };
		render(Page);
		const c = within(await card());
		await c.findByText(HOURS.openings(faDigits(3)), { exact: false });
		expect(c.getByRole('link', { name: HOURS.toOverrides }).getAttribute('href')).toMatch(/\/appointments\/closed$/);
		expect(c.getByRole('link', { name: HOURS.toRules }).getAttribute('href')).toMatch(/\/e\/availability_rule$/);
		expect(c.getByText(HOURS.inactive(faDigits(2)))).toBeTruthy();
	});

	it('say whose hours they are where the doctors differ', async () => {
		hours = { ...HOURS_OUT, same: false, providers: [doctor('p2', 'دکتر ب', [day('sun')]), doctor('p1', 'دکتر الف')] };
		render(Page);
		await within(await card()).findByText(HOURS.others('دکتر الف'));
	});

	it('say what is wrong with them when the server refuses, and keep what was typed', async () => {
		refuse = (what) => (what.endsWith('appointment.hours.set') ? problem(422, 'validation.failed') : null);
		render(Page);
		const c = within(await card());
		const end = (await c.findAllByLabelText(HOURS.to))[0] as HTMLInputElement;
		await fireEvent.input(end, { target: { value: '08:00' } });
		await fireEvent.click(c.getByRole('button', { name: HOURS.save }));
		expect((await c.findByRole('alert')).textContent).toBe(HOURS.invalid);
		expect(end.value).toBe('08:00');
	});

	it('that cannot be read are an error of their own: the switches below stand', async () => {
		refuse = (what) => (what.endsWith('appointment.hours.get') ? Promise.reject(new TypeError('offline')) : null);
		render(Page);
		const c = within(await card());
		const alert = await c.findByRole('alert');
		expect(alert.textContent).toContain(NETWORK_ERROR);
		expect(screen.getByRole('button', { name: 'ذخیره' })).toBeTruthy();
		refuse = null;
		await fireEvent.click(alert.querySelector('button')!);
		await c.findByRole('button', { name: HOURS.save });
	});
});

describe('the switches', () => {
	it('lead back to the bookings, and say so when the module is off', async () => {
		on = false;
		render(Page);
		await screen.findByText(SWITCHES.off);
		expect(screen.getByRole('link', { name: SWITCHES.back }).getAttribute('href')).toMatch(/\/appointments$/);
		expect(screen.queryByRole('button', { name: 'ذخیره' })).toBeNull();
	});

	it.each([[403, 'auth.forbidden'], [500, 'internal']])('are an error and no form when they cannot be read (%i), until asked again', async (status, code) => {
		refuse = (what) => (what === 'GET entities/booking_settings' ? problem(status, code) : null);
		render(Page);
		const alert = await screen.findByRole('alert');
		expect(alert.textContent).toContain(inWords(status, code));
		expect(screen.queryByRole('button', { name: 'ذخیره' })).toBeNull();
		refuse = null;
		await fireEvent.click(alert.querySelector('button')!);
		await screen.findByRole('button', { name: 'ذخیره' });
	});

	it('changed by someone else meanwhile are not written over: it is said, and what was typed stays', async () => {
		refuse = (what) => (what === 'PUT entities/booking_settings/r1' || what === 'PATCH entities/booking_settings/r1' ? problem(409, 'entity.conflict') : null);
		render(Page);
		const field = (await screen.findByLabelText('چند روز جلوتر', { exact: false })) as HTMLInputElement;
		await fireEvent.input(field, { target: { value: '45' } });
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		await waitFor(() => expect(toasts.show).toHaveBeenCalledWith(inWords(409, 'entity.conflict'), 'danger'));
		expect(field.value).toMatch(/45|۴۵/);
		expect(wrote).toEqual([]);
	});

	it('that the server refuses say which one and why, beside the field', async () => {
		refuse = (what) => (/^(PUT|PATCH) /.test(what) ? problem(422, 'validation.failed', { errors: { '/horizon_days': 'too big' }, error_codes: { '/horizon_days': 'maximum' } }) : null);
		render(Page);
		const field = (await screen.findByLabelText('چند روز جلوتر', { exact: false })) as HTMLInputElement;
		await fireEvent.input(field, { target: { value: '45' } });
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		await waitFor(() => expect(field).toHaveAttribute('aria-invalid', 'true'));
		expect(screen.getAllByText(fieldMessage('maximum')).length).toBeGreaterThan(0);
	});
});
