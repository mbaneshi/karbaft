import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import * as commands from '$lib/api/commands';
import { asTime, fromHours, type Hours } from './hours';
import WorkingHours from './WorkingHours.svelte';

const morning = [{ start: '09:00', end: '13:00' }];
const hours: Hours = {
	same: true,
	extra_openings: 0,
	inactive_with_hours: 0,
	providers: [{ id: 'p1', name: 'دکتر الف', dated_rules: 0, days: [{ weekday: 'sat', ranges: morning }] }]
};
const result = (outside: number) => ({ saved: false, providers: 1, changed: [], bookings_outside: outside, closed_days: closed });

const sent = () => vi.mocked(commands.runCommand).mock.calls.filter((c) => c[0] === 'appointment.hours.set').map((c) => c[1]);

let outside = 0;
let closed: string[] = [];
beforeEach(() => {
	outside = 0;
	closed = [];
	vi.mocked(commands.runCommand)
		.mockReset()
		.mockImplementation((async (name: string) => (name === 'appointment.hours.get' ? hours : result(outside))) as never);
});

async function edit() {
	render(WorkingHours);
	const start = (await screen.findAllByLabelText('از ساعت'))[0] as HTMLInputElement;
	expect(start.value).toBe('09:00');
	await fireEvent.input(start, { target: { value: '۱۶' } });
	await fireEvent.input(screen.getAllByLabelText('تا ساعت')[0], { target: { value: '20:00' } });
	await fireEvent.click(screen.getByRole('button', { name: 'ذخیرهٔ ساعت کاری' }));
}

const wanted = { days: ['sat'], ranges: [{ start: '16:00', end: '20:00' }] };

describe('working hours card', () => {
	it('asks first, then saves when nothing is lost', async () => {
		await edit();
		await waitFor(() => expect(sent()).toEqual([{ ...wanted, check_only: true }, wanted]));
	});

	it('says how many bookings fall outside and waits for a yes', async () => {
		outside = 2;
		await edit();
		expect((await screen.findByRole('alert')).textContent).toContain('۲ نوبت');
		expect(sent()).toEqual([{ ...wanted, check_only: true }]);
		await fireEvent.click(screen.getByRole('button', { name: 'بله، ذخیره شود' }));
		await waitFor(() => expect(sent().at(-1)).toEqual(wanted));
	});

	it('names a closed day and saves nothing', async () => {
		closed = ['fri'];
		await edit();
		expect((await screen.findByRole('alert')).textContent).toContain('جمعه');
		expect(screen.getByRole('link', { name: 'روزهای تعطیل (پایین همین صفحه)' }).getAttribute('href')).toBe('#f-closed_weekdays-fri');
		expect(sent()).toEqual([{ ...wanted, check_only: true }]);
	});

	it('reads Persian digits and a bare hour', () => {
		expect([asTime('۱۶'), asTime('9:30'), asTime('x')]).toEqual(['16:00', '09:30', 'x']);
	});

	it('says when days differ', () => {
		const two: Hours = {
			same: true,
			extra_openings: 0,
			inactive_with_hours: 0,
			providers: [{ ...hours.providers[0], days: [...hours.providers[0].days, { weekday: 'sun', ranges: [] }] }]
		};
		expect(fromHours(two, '').uneven).toBe(true);
		expect(fromHours(hours, '').uneven).toBe(false);
	});
});
