import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import * as commands from '$lib/api/commands';
import * as mods from '$lib/api/modules';
import type { ModuleInfo } from '$lib/types';
import { menu } from './menu';
import { APPT } from './messages';
import Page from './+page.svelte';

const STATUSES = ['held', 'booked', 'confirmed', 'attended', 'no_show', 'pending_approval', 'pending_payment', 'cancelled', 'expired'];
const LABELS = ['نگه‌داشته', 'رزرو شده', 'تأیید شده', 'آمد', 'نیامد', 'در انتظار تأیید', 'در انتظار پرداخت', 'لغو شده', 'منقضی'];

const module_ = {
	id: 'appointments',
	enabled: true,
	entities: [{ type: 'booking', schema: { properties: { status: { enum: STATUSES, 'x-labels': LABELS } } } }]
} as unknown as ModuleInfo;

const day = {
	date_label: 'شنبه ۲۱ آذر',
	providers: [
		{
			id: 'p1',
			name: 'دکتر الف',
			bookings: [
				{
					id: 'b1',
					start_label: '۰۹:۰۰',
					end_label: '۰۹:۳۰',
					service: 'ویزیت',
					service_id: 's1',
					status: 'booked',
					name: 'سارا',
					mobile: '09120000000',
					tracking_code: 'AB12',
					allowed: ['confirmed', 'attended', 'cancelled'],
					movable: true
				}
			]
		},
		{ id: 'p2', name: 'دکتر ب', bookings: [] }
	]
};

const run = vi.mocked(commands.runCommand);
const calls = (name: string) => run.mock.calls.filter((c) => c[0] === name);

beforeEach(() => {
	vi.useFakeTimers({ toFake: ['Date'] });
	vi.setSystemTime(new Date('2026-12-12T09:00:00Z'));
	vi.mocked(mods.modules).mockResolvedValue([module_]);
	run.mockReset();
	run.mockImplementation(async (name: string, input: unknown) => {
		if (name === 'appointment.day') return day;
		if (name === 'appointment.set_status') return { booking: 'b1', status: (input as { status: string }).status };
		if (name === 'appointment.find_slots') {
			const i = input as { service?: string; provider?: string };
			return {
				services: i.service ? [] : [{ id: 's1', name: 'ویزیت', duration_min: 30, price_text: '', questions: [] }],
				providers: i.service ? [{ id: 'p1', name: 'دکتر الف', title: '', photo: null }] : [],
				any_provider: false,
				days: [],
				slots: i.provider ? [{ start: '2026-12-12T05:30:00Z', label: '۰۹:۰۰', token: 't1' }] : [],
				empty_note: false
			};
		}
		if (name === 'appointment.book') return { id: 'b9', tracking_code: 'ZZ99' };
		if (name === 'appointment.reschedule') return { booking: 'b10', status: 'booked', tracking_code: 'YY88', from: 'b1' };
		throw new Error(name);
	});
});
afterEach(() => vi.useRealTimers());

describe('appointments day view', () => {
	it('is in the menu only with the booking entity', () => {
	const ctx = (types: string[]) => ({
		groups: [],
		perms: [],
		entities: types.map((type) => ({ kind: 'record' as const, type, version: 1, label: '', hint: '', description: '', label_plural: '', title_field: '', schema: {} }))
	});
		expect(typeof menu === 'function' && menu(ctx(['booking']))).toMatchObject([
			{ href: '/appointments', icon: 'calendar', section: 'booking' },
			{ href: '/appointments/closed', section: 'booking' },
			{ href: '/appointments/settings', section: 'booking', advanced: true }
		]);
		expect(typeof menu === 'function' && menu(ctx(['lead']))).toEqual([]);
	});

	it('day_view_renders_columns_and_allowed_buttons', async () => {
		render(Page);
		const cols = await screen.findAllByTestId('provider-column');
		expect(cols).toHaveLength(2);
		expect(calls('appointment.day')[0][1]).toEqual({ date: '2026-12-12' });
		const first = within(cols[0]);
		expect(first.getByRole('heading', { name: 'دکتر الف' })).toBeInTheDocument();
		expect(first.getByText('سارا')).toBeInTheDocument();
		const buttons = within(first.getByTestId('booking-b1')).getAllByRole('button');
		expect(buttons.map((b) => b.textContent?.trim())).toEqual(['تأیید شده', 'آمد', 'لغو شده', 'جابه‌جایی']);
		expect(within(cols[1]).queryByTestId('booking-b1')).toBeNull();
	});

	it('says what became of the reminder', async () => {
		const [p] = day.providers;
		const cases: [unknown, string | null, boolean][] = [
			[{ message: { stage: 'delivered', why: null }, reason: null }, 'یادآوری: به گوشی رسید', false],
			[{ message: { stage: 'sent', why: null }, reason: null }, 'یادآوری: فرستاده شد', false],
			[{ message: { stage: 'undelivered', why: 'kavenegar:14' }, reason: null }, 'یادآوری: به گوشی نرسید (گیرنده پیامک این نوع خط را بسته است)', true],
			[{ message: { stage: 'undelivered', why: 'other:9' }, reason: null }, 'یادآوری: به گوشی نرسید', true],
			[{ message: { stage: 'queued', why: null }, reason: 'approval' }, 'پیامک تأیید، به‌جای یادآوری: در صف ارسال', false],
			[{ message: null, reason: 'no_texts' }, 'یادآوری: فرستاده نشد؛ این سایت پیامک نمی‌فرستد', true],
			[{ message: null, reason: 'approval' }, null, false],
			[null, null, false]
		];
		for (const [reminder, said, missed] of cases) {
			run.mockImplementation(async (name: string) =>
				name === 'appointment.day' ? { ...day, providers: [{ ...p, bookings: [{ ...p.bookings[0], reminder }] }] } : { bookings: [], waiting: 0 }
			);
			const { unmount } = render(Page);
			await screen.findByTestId('booking-b1');
			const line = screen.queryByTestId('reminder-b1');
			expect(line?.textContent ?? null).toBe(said);
			expect(line?.classList.contains('missed') ?? false).toBe(missed);
			unmount();
		}
	});

	it('status_button_runs_set_status', async () => {
		render(Page);
		const card = await screen.findByTestId('booking-b1');
		await fireEvent.click(within(card).getByRole('button', { name: 'آمد' }));
		await waitFor(() => expect(calls('appointment.set_status')).toHaveLength(1));
		expect(calls('appointment.set_status')[0][1]).toEqual({ booking: 'b1', status: 'attended' });
		await waitFor(() => expect(calls('appointment.day').length).toBeGreaterThan(1));
	});

	it('new_booking_sends_idempotency_key', async () => {
		vi.spyOn(crypto, 'randomUUID').mockReturnValue('00000000-0000-4000-8000-000000000001');
		render(Page);
		await screen.findByTestId('booking-b1');
		await fireEvent.click(screen.getByRole('button', { name: 'نوبت جدید' }));
		await fireEvent.click(await screen.findByRole('button', { name: 'ویزیت' }));
		await fireEvent.click(await screen.findByRole('button', { name: 'دکتر الف' }));
		await fireEvent.click(await screen.findByRole('button', { name: '۰۹:۰۰' }));
		await fireEvent.input(screen.getByLabelText(/نام بیمار/), { target: { value: 'علی' } });
		await fireEvent.input(screen.getByLabelText(/^موبایل/), { target: { value: '۰۹۱۲۰۰۰۰۰۰۱' } });
		await fireEvent.click(screen.getByRole('button', { name: 'ثبت نوبت' }));
		await waitFor(() => expect(calls('appointment.book')).toHaveLength(1));
		expect(calls('appointment.book')[0][1]).toEqual({
			service: 's1',
			provider: 'p1',
			start: '2026-12-12T05:30:00Z',
			name: 'علی',
			mobile: '09120000001',
			answers: {},
			idempotency_key: '00000000-0000-4000-8000-000000000001',
			notify: false
		});
	});

	it('reschedule_action_moves_with_a_fresh_key', async () => {
		vi.spyOn(crypto, 'randomUUID').mockReturnValue('00000000-0000-4000-8000-000000000002');
		render(Page);
		const card = await screen.findByTestId('booking-b1');
		await fireEvent.click(within(card).getByRole('button', { name: 'جابه‌جایی' }));
		const dialog = await screen.findByRole('dialog');
		// The same staff picker: the booking's service and doctor, the day's times.
		await fireEvent.click(await within(dialog).findByRole('button', { name: '۰۹:۰۰' }));
		expect(within(dialog).queryByLabelText(/نام بیمار/)).toBeNull();
		await fireEvent.click(within(dialog).getByRole('button', { name: 'جابه‌جایی' }));
		await waitFor(() => expect(calls('appointment.reschedule')).toHaveLength(1));
		expect(calls('appointment.reschedule')[0][1]).toEqual({
			booking: 'b1',
			start: '2026-12-12T05:30:00Z',
			provider: 'p1',
			idempotency_key: '00000000-0000-4000-8000-000000000002'
		});
		expect(calls('appointment.book')).toHaveLength(0);
		// Every read the picker made was the staff view.
		const reads = calls('appointment.find_slots');
		expect(reads.length).toBeGreaterThan(0);
		for (const [, input] of reads) expect(input).toMatchObject({ staff: true });
		await waitFor(() => expect(calls('appointment.day').length).toBeGreaterThan(1));
	});

	it('says so when the module is off', async () => {
		vi.mocked(mods.modules).mockResolvedValue([]);
		render(Page);
		expect(await screen.findByText(/روشن نیست/)).toBeInTheDocument();
		expect(calls('appointment.day')).toHaveLength(0);
	});
});

describe('provider words', () => {
	it("speak the site's own term, and the clinic wording by default", () => {
		expect(APPT.words().provider).toBe(APPT.provider);
		expect(APPT.words('  ').any).toBe(APPT.anyProvider);
		expect(APPT.words(undefined).intro).toBe(APPT.intro);
		expect(APPT.words().none).toBe(APPT.noProviders);
		const salon = APPT.words('آرایشگر');
		expect(salon.provider).toBe('آرایشگر');
		expect(salon.pick).toBe('سپس آرایشگر را انتخاب کنید.');
		expect(salon.intro).toContain('به تفکیک آرایشگر');
		expect(salon.any).toBe('هر کدام');
	});
});
