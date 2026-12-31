import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import { Problem } from '$lib/api';
import * as commands from '$lib/api/commands';
import * as mods from '$lib/api/modules';
import { toasts } from '$lib/components';
import { KIT } from '$lib/messages/kit';
import type { ModuleInfo } from '$lib/types';
import { APPT } from './messages';
import Page from './+page.svelte';

/**
 * One booking, whatever the line does. The server here is the real one's rule
 * (`staff.rs`): a key it has seen answers with the booking it made, if the mobile
 * (or the booking moved from) is the same, and does not say that it is the old
 * one; another's is `idempotency.conflict`. Two doctors are free at every time.
 */
interface Booking { id: string; key: string; service: string; mobile: string; name: string; start: string; provider: string; from?: string }
type Input = Record<string, string>;
let made: Booking[];
let line: ('answer lost' | 'never arrived' | 'refused')[];
const LABELS: Record<string, string> = { '2026-12-12T05:30:00Z': '۰۹:۰۰', '2026-12-12T06:30:00Z': '۱۰:۰۰' };
const DOCTORS = ['p1', 'p2'];
const sent = (name: string) => vi.mocked(commands.runCommand).mock.calls.filter(([n]) => n === name).map(([, i]) => (i as Input).idempotency_key);

function write(name: string, i: Input) {
	const next = line.shift();
	if (next === 'never arrived') throw new TypeError('Failed to fetch');
	if (next === 'refused') throw new Problem({ status: 422, title: 't', detail: 'd', code: 'slot.taken' });
	const old = made.find((b) => b.key === i.idempotency_key);
	const same = old && (name === 'appointment.book' ? old.mobile === i.mobile : old.from === i.booking);
	if (old && !same) throw new Problem({ status: 422, title: 't', detail: 'd', code: 'validation', error_codes: { '': 'idempotency.conflict' } });
	let b = old;
	if (!b) {
		const free = DOCTORS.filter((d) => !made.some((x) => x.provider === d && x.start === i.start));
		b = { id: `b${made.length + 10}`, key: i.idempotency_key, service: i.service ?? 's1', mobile: i.mobile ?? '09120000000', name: i.name ?? 'سارا', start: i.start, provider: i.provider ?? free[0], from: i.booking };
		made.push(b);
	}
	if (next === 'answer lost') throw new TypeError('Failed to fetch');
	return { booking: b.id, status: 'booked', tracking_code: `C-${b.id}` };
}

const row = (b: { id: string; service: string; name: string; start: string; mobile: string }) => ({
	id: b.id, start_label: LABELS[b.start], end_label: '', service: '', service_id: b.service, status: 'booked', name: b.name, mobile: b.mobile, tracking_code: '', allowed: [], movable: true
});

beforeEach(() => {
	localStorage.clear();
	toasts.items.length = 0;
	made = [];
	line = [];
	vi.setSystemTime(new Date('2026-12-12T09:00:00Z'));
	vi.mocked(mods.modules).mockResolvedValue([{ id: 'appointments', enabled: true, entities: [{ type: 'booking', schema: { properties: {} } }] } as unknown as ModuleInfo]);
	vi.mocked(commands.runCommand).mockReset();
	vi.mocked(commands.runCommand).mockImplementation((async (name: string, i: Input) => {
		if (name === 'appointment.book' || name === 'appointment.reschedule') return write(name, i);
		if (name === 'appointment.day') {
			const first = { id: 'b1', service: 's1', name: 'سارا', start: '2026-12-12T05:30:00Z', mobile: '09120000000', provider: 'p1' };
			return { date_label: 'شنبه', providers: DOCTORS.map((id) => ({ id, name: `دکتر ${id}`, bookings: [first, ...made].filter((b) => b.provider === id).map(row) })) };
		}
		if (name === 'appointment.find_slots')
			return {
				services: i.service ? [] : [['s1', 'ویزیت'], ['s2', 'لیزر']].map(([id, name]) => ({ id, name, duration_min: 30, price_text: '', questions: [] })),
				providers: i.service ? DOCTORS.map((id) => ({ id, name: `پزشک ${id}`, title: '', photo: null })) : [],
				any_provider: true,
				days: [],
				slots: i.provider ? Object.entries(LABELS).map(([start, label]) => ({ start, label, token: start })) : [],
				empty_note: false
			};
		return { bookings: [], waiting: 0 };
	}) as never);
});

const dialog = async () => within(await screen.findByRole('dialog'));
const press = async (name: string | RegExp) => fireEvent.click(await (await dialog()).findByRole('button', { name }));
async function fill(time = '۰۹:۰۰', who = 'علی', mobile = '09120000001', service = 'ویزیت') {
	await fireEvent.click(await screen.findByRole('button', { name: 'نوبت جدید' }));
	await press(service);
	await press(APPT.words().any);
	await press(time);
	const d = await dialog();
	await fireEvent.input(d.getByLabelText(/نام بیمار/), { target: { value: who } });
	await fireEvent.input(d.getByLabelText(/^موبایل/), { target: { value: mobile } });
}
async function save(name = 'appointment.book', label = APPT.save) {
	const before = sent(name).length;
	await press(label);
	await waitFor(() => expect(sent(name).length).toBe(before + 1));
	await new Promise((done) => setTimeout(done, 5));
}
const close = async () => {
	await press(APPT.cancel);
	await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
};
const said = () => toasts.items.map((t) => t.text);

describe('a booking is made once, whatever the line does', () => {
	it('the answer is lost and it is sent again, with two doctors free: one booking', async () => {
		render(Page);
		line = ['answer lost'];
		await fill(); await save();
		expect((await dialog()).getByRole('alert')).toHaveTextContent(KIT.notKnown);
		await save();
		expect(made).toHaveLength(1);
		await waitFor(() => expect(said()).toEqual([APPT.booked('C-b10')]));
	});

	it('the window is closed and opened in between: still one', async () => {
		render(Page);
		line = ['answer lost'];
		await fill(); await save(); await close();
		await fill(); await save();
		expect(made).toHaveLength(1);
		await waitFor(() => expect(said()).toEqual([APPT.booked('C-b10')]));
	});

	it('never arrived, then another time: that one is booked, and said', async () => {
		render(Page);
		line = ['never arrived'];
		await fill(); await save(); await close();
		await fill('۱۰:۰۰'); await save();
		expect(made.map((b) => b.start)).toEqual(['2026-12-12T06:30:00Z']);
		await waitFor(() => expect(said()).toEqual([APPT.booked('C-b10')]));
	});

	it('it had been booked and now another time is asked: never told as booked; pressed again it is', async () => {
		render(Page);
		line = ['answer lost'];
		await fill(); await save(); await close();
		await fill('۱۰:۰۰'); await save();
		await waitFor(async () => expect((await dialog()).getByRole('alert')).toHaveTextContent(KIT.earlier));
		expect(said()).toEqual([]);
		expect(made).toHaveLength(1);
		await save();
		expect(made.map((b) => b.start)).toEqual(['2026-12-12T05:30:00Z', '2026-12-12T06:30:00Z']);
	});

	it('the same patient and time with another service: never told as booked; pressed again it is', async () => {
		render(Page);
		line = ['answer lost'];
		await fill(); await save(); await close();
		await fill('۰۹:۰۰', 'علی', '09120000001', 'لیزر'); await save();
		await waitFor(async () => expect((await dialog()).getByRole('alert')).toHaveTextContent(KIT.earlier));
		expect(said()).toEqual([]);
		await save();
		expect(made.map((b) => b.service)).toEqual(['s1', 's2']);
	});

	it("another patient after a lost answer: told that this one was not booked, and pressed again it is", async () => {
		render(Page);
		line = ['answer lost'];
		await fill(); await save(); await close();
		await fill('۱۰:۰۰', 'رضا', '09120000002'); await save();
		expect((await dialog()).getByRole('alert')).toHaveTextContent(KIT.earlier);
		await save();
		expect(made.map((b) => b.name)).toEqual(['علی', 'رضا']);
	});

	it('a refusal of the second try does not settle the first: one booking', async () => {
		render(Page);
		line = ['answer lost', 'refused'];
		await fill(); await save(); await save(); await save();
		expect(made).toHaveLength(1);
	});

	it('two bookings that both went well have a key each', async () => {
		render(Page);
		await fill(); await save();
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		await fill('۱۰:۰۰', 'رضا', '09120000002'); await save();
		expect(new Set(sent('appointment.book')).size).toBe(2);
		expect(made).toHaveLength(2);
	});

	it('a move: the answer is lost and it is sent again: moved once', async () => {
		render(Page);
		line = ['answer lost'];
		await fireEvent.click(within(await screen.findByTestId('booking-b1')).getByRole('button', { name: APPT.move }));
		await press('۱۰:۰۰');
		await save('appointment.reschedule', APPT.move);
		await save('appointment.reschedule', APPT.move);
		expect(new Set(sent('appointment.reschedule')).size).toBe(1);
		expect(made).toHaveLength(1);
		await waitFor(() => expect(said()).toEqual([APPT.moved('C-b10')]));
	});

	it('nothing of the patient is kept in the browser', async () => {
		render(Page);
		line = ['answer lost'];
		await fill(); await save();
		const all = JSON.stringify({ ...localStorage });
		expect(Object.keys({ ...localStorage })).toHaveLength(1);
		expect(all).not.toContain('0912');
		expect(all).not.toContain('علی');
	});
});
