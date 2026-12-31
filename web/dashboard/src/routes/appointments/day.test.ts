import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
import { goto } from '$app/navigation';
import { NETWORK_ERROR } from '$lib/api';
import { forgetModules } from '$lib/api/modules';
import { session } from '$lib/session.svelte';
import { APPT } from './messages';
import Page from './+page.svelte';

/**
 * One day of bookings as today's page shows it and how one walks from day to
 * day, held before it is drawn from a document: the network answers, nothing
 * of the page is replaced. What its buttons run is held in `appointments.test.ts`.
 */
const STATUSES = ['booked', 'confirmed', 'attended', 'no_show', 'pending_approval', 'cancelled'];
const LABELS = ['رزرو شده', 'تأیید شده', 'آمد', 'نیامد', 'در انتظار تأیید', 'لغو شده'];
const booking = (id: string, more: object = {}) => ({
	id, start_label: '۰۹:۰۰', end_label: '۰۹:۳۰', service: 'ویزیت', service_id: 's1', status: 'booked', name: `بیمار ${id}`, mobile: '09120000000', tracking_code: 'AB12', allowed: [], movable: false, reminder: null, ...more
});
const DAYS: Record<string, string> = { '2026-12-11': 'جمعه ۲۰ آذر', '2026-12-12': 'شنبه ۲۱ آذر', '2026-12-13': 'یکشنبه ۲۲ آذر', '2026-12-15': 'سه‌شنبه ۲۴ آذر' };
const ahead = (date: string, day_label: string) => ({ id: date, date, day_label, start_label: '۱۰:۰۰', service: 'ویزیت', provider: 'دکتر الف', name: 'بیمار', mobile: '', status: 'booked', tracking_code: '', updated_at: '' });

let providers: object[];
let word: string | undefined;
let upcoming: object[];
let refuse: ((name: string) => Response | Promise<Response> | null) | null;
let asked: string[];
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
const problem = (status: number, code: string) => json({ title: 'no', status, code, detail: 'no' }, status);

beforeEach(() => {
	forgetModules();
	vi.useFakeTimers({ toFake: ['Date'] });
	vi.setSystemTime(new Date('2026-12-12T09:00:00Z'));
	history.replaceState(null, '', '/admin/appointments');
	providers = [{ id: 'p1', name: 'دکتر الف', bookings: [booking('b1')] }, { id: 'p2', name: 'دکتر ب', bookings: [] }];
	[word, upcoming, refuse, asked] = [undefined, [], null, []];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
			const path = new URL(String(input), 'http://site.test').pathname;
			if (path === '/v1/modules') return json([{ id: 'appointments', enabled: true, entities: [{ type: 'booking', schema: { properties: { status: { enum: STATUSES, 'x-labels': LABELS } } } }] }]);
			const name = path.replace('/v1/commands/', '');
			const no = refuse?.(name);
			if (no) return no;
			const body = JSON.parse(String(init?.body ?? '{}')) as { date?: string };
			if (name === 'appointment.upcoming') return json({ bookings: upcoming, waiting: 0 });
			if (name === 'appointment.day') {
				asked.push(body.date!);
				return json({ date_label: DAYS[body.date!] ?? body.date, providers, provider_label: word });
			}
			if (name === 'appointment.set_status') return json({});
			throw new Error(`not expected: ${path}`);
		})
	);
});
afterEach(() => {
	cleanup();
	session.perms = [];
	vi.useRealTimers();
	vi.unstubAllGlobals();
	vi.clearAllMocks();
});
const said = (el: Element | null) => el?.textContent?.replace(/\s+/g, ' ').trim();
/** The days asked for, one after the other; opening asks for the first twice today. */
const days = () => asked.filter((d, i) => d !== asked[i - 1]);
const label = async (text: string) => waitFor(() => expect(said(screen.getByTestId('date-label'))).toBe(text));
const press = (name: string) => fireEvent.click(screen.getByRole('button', { name }));

describe("a day's bookings", () => {
	it('open on today, a column for each provider in the order given, and say where there is none', async () => {
		render(Page);
		await label('شنبه ۲۱ آذر');
		const columns = screen.getAllByTestId('provider-column');
		expect(columns.map((c) => said(within(c).getByRole('heading')))).toEqual(['دکتر الف', 'دکتر ب']);
		expect(within(columns[0]).queryByText(APPT.noBookings)).toBeNull();
		expect(within(columns[1]).getByText(APPT.noBookings)).toBeTruthy();
		expect(days()).toEqual(['2026-12-12']);
	});

	it('say of each when, who, for what, the number to call and the code; no code is no word of it', async () => {
		providers = [{ id: 'p1', name: 'دکتر الف', bookings: [booking('b1'), booking('b2', { start_label: '۱۰:۰۰', end_label: '۱۰:۳۰', tracking_code: '' })] }];
		render(Page);
		const first = await screen.findByTestId('booking-b1');
		expect(said(first)).toBe(`۰۹:۰۰ – ۰۹:۳۰ رزرو شده بیمار b1 ویزیت ${APPT.phone('09120000000')} · ${APPT.tracking('AB12')}`);
		expect(said(screen.getByTestId('booking-b2'))).toBe(`۱۰:۰۰ – ۱۰:۳۰ رزرو شده بیمار b2 ویزیت ${APPT.phone('09120000000')}`);
	});

	it('say each status in its own word, and an unknown one as it is', async () => {
		providers = [{ id: 'p1', name: 'دکتر الف', bookings: [...STATUSES, 'new_one'].map((status, i) => booking(`b${i}`, { status })) }];
		render(Page);
		await screen.findByTestId('booking-b0');
		expect([...STATUSES, 'new_one'].map((_, i) => said(screen.getByTestId(`booking-b${i}`).querySelector('header > :last-child')))).toEqual([...LABELS, 'new_one']);
	});

	it('leave the reminder out once the person has come', async () => {
		const reminder = { message: { stage: 'delivered', why: null }, reason: null };
		providers = [{ id: 'p1', name: 'دکتر الف', bookings: [booking('b1', { reminder }), booking('b2', { reminder, status: 'attended' })] }];
		render(Page);
		await screen.findByTestId('reminder-b1');
		expect(screen.queryByTestId('reminder-b2')).toBeNull();
	});

	it('offer no button where nothing may be done', async () => {
		render(Page);
		expect(within(await screen.findByTestId('booking-b1')).queryAllByRole('button')).toEqual([]);
	});

	it("say in the site's own word that no provider is there yet", async () => {
		[providers, word] = [[], 'مشاور'];
		render(Page);
		await screen.findByText(APPT.words('مشاور').none);
		expect(screen.queryByTestId('provider-column')).toBeNull();
	});
});

describe('from day to day', () => {
	it('goes a day back, a day on, and back to today', async () => {
		render(Page);
		await label('شنبه ۲۱ آذر');
		await press(APPT.nextDay);
		await label('یکشنبه ۲۲ آذر');
		await press(APPT.today);
		await label('شنبه ۲۱ آذر');
		await press(APPT.previousDay);
		await label('جمعه ۲۰ آذر');
		expect(days()).toEqual(['2026-12-12', '2026-12-13', '2026-12-12', '2026-12-11']);
	});

	it.each(['day', 'date'])('opens on the day a link names (?%s=)', async (name) => {
		history.replaceState(null, '', `/admin/appointments?${name}=2026-12-15`);
		render(Page);
		await label('سه‌شنبه ۲۴ آذر');
		expect(days()).toEqual(['2026-12-15']);
	});

	it('opens on today when the link names no day', async () => {
		history.replaceState(null, '', '/admin/appointments?day=soon');
		render(Page);
		await label('شنبه ۲۱ آذر');
	});

	it('says how many are booked in the seven days after today and goes to the first', async () => {
		upcoming = [ahead('2026-12-12', 'امروز'), ahead('2026-12-15', 'سه‌شنبه ۲۴ آذر'), ahead('2026-12-19', 'شنبه ۲۸ آذر'), ahead('2026-12-20', 'یکشنبه ۲۹ آذر')];
		render(Page);
		// Today is on the screen and the eighth day is too far: two of the four.
		expect(said(await screen.findByTestId('week-ahead'))).toBe(`${APPT.more('۲')} ${APPT.goTo('سه‌شنبه ۲۴ آذر')}`);
		await press(APPT.goTo('سه‌شنبه ۲۴ آذر'));
		await label('سه‌شنبه ۲۴ آذر');
		expect(screen.queryByTestId('week-ahead')).toBeNull();
	});

	it('keeps the day when the week ahead cannot be read', async () => {
		refuse = (name) => (name === 'appointment.upcoming' ? problem(500, 'internal') : null);
		render(Page);
		await label('شنبه ۲۱ آذر');
		expect(screen.queryByTestId('week-ahead')).toBeNull();
		expect(screen.queryByRole('alert')).toBeNull();
	});
});

describe('when it cannot be shown', () => {
	it('says that the network failed, and asks again when told to', async () => {
		refuse = (name) => (name === 'appointment.day' ? Promise.reject(new TypeError('offline')) : null);
		render(Page);
		const alert = await screen.findByRole('alert');
		expect(alert.textContent).toContain(NETWORK_ERROR);
		refuse = null;
		await fireEvent.click(alert.querySelector('button')!);
		await screen.findByTestId('booking-b1');
	});

	it.each([[403, 'auth.forbidden'], [404, 'module.disabled']])('is an error and no bookings for who is refused (%i)', async (status, code) => {
		refuse = (name) => (name === 'appointment.day' ? problem(status, code) : null);
		render(Page);
		await screen.findByRole('alert');
		expect(screen.queryByTestId('provider-column')).toBeNull();
	});
});

it('leads to every booking, and to the settings only who may change them', async () => {
	session.perms = ['booking:read'];
	const { unmount } = render(Page);
	await screen.findByTestId('booking-b1');
	expect(screen.queryByRole('button', { name: APPT.settings })).toBeNull();
	await press(APPT.allBookings);
	expect(goto).toHaveBeenLastCalledWith(expect.stringMatching(/\/appointments\/all$/));
	unmount();
	session.perms = ['booking:read', 'booking_settings:write'];
	render(Page);
	await press(APPT.settings);
	expect(goto).toHaveBeenLastCalledWith(expect.stringMatching(/\/appointments\/settings$/));
});
