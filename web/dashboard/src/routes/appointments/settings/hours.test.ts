import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import * as commands from '$lib/api/commands';
import { asTime, fromHours, losses, type Hours } from './hours';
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

describe('two doctors with different days', () => {
	const nine = [{ start: '09:00', end: '13:00' }];
	const ten = [{ start: '10:00', end: '13:00' }];
	const day = (weekday: string, ranges = nine) => ({ weekday, ranges });
	beforeEach(() => {
		const two: Hours = {
			same: false,
			extra_openings: 0,
			inactive_with_hours: 0,
			providers: [
				{ id: 'ali', name: 'دکتر علی', dated_rules: 0, days: [day('sat'), day('thu')] },
				{ id: 'sara', name: 'دکتر سارا', dated_rules: 0, days: [day('sat', ten)] }
			]
		};
		vi.mocked(commands.runCommand).mockImplementation((async (name: string) => (name === 'appointment.hours.get' ? two : result(0))) as never);
	});

	const start = async () => {
		render(WorkingHours);
		return (await screen.findAllByLabelText('از ساعت'))[0] as HTMLInputElement;
	};
	const save = () => fireEvent.click(screen.getByRole('button', { name: 'ذخیرهٔ ساعت کاری' }));

	it('starts on the first doctor by name, and changing the time changes no day', async () => {
		const field = await start();
		// «سارا» comes before «علی».
		expect(field.value).toBe('10:00');
		expect(screen.getByText(/پزشکان دیگر ساعت دیگری دارند/)).toBeTruthy();
		await fireEvent.input(field, { target: { value: '11:00' } });
		await save();
		const sentTo = { provider: 'sara', days: ['sat'], ranges: [{ start: '11:00', end: '13:00' }] };
		await waitFor(() => expect(sent()).toEqual([{ ...sentTo, check_only: true }, sentTo]));
	});

	it('for all doctors, names what each would lose before saving', async () => {
		await start();
		const tap = async (el: HTMLElement) => {
			await fireEvent.pointerDown(el, { button: 0, pointerType: 'mouse', pointerId: 1 });
			await fireEvent.pointerUp(el, { button: 0, pointerType: 'mouse', pointerId: 1 });
		};
		await tap(screen.getByRole('combobox', { name: 'برای چه کسی' }));
		await tap(await screen.findByRole('option', { name: 'همهٔ پزشکان', hidden: true }));
		await save();
		const alert = (await screen.findByRole('alert')).textContent ?? '';
		expect(alert).toContain('پنجشنبه برای دکتر علی بسته می‌شود');
		expect(alert).toContain('دکتر علی، شنبه: ۰۹:۰۰ تا ۱۳:۰۰ می‌شود ۱۰:۰۰ تا ۱۳:۰۰');
		expect(alert).not.toContain('دکتر سارا');
		expect(sent()).toHaveLength(1);
	});
});

describe('what would be lost', () => {
	const nine = [{ start: '09:00', end: '13:00' }];
	const one = (name: string, days: string[]) => ({ id: name, name, dated_rules: 0, days: days.map((weekday) => ({ weekday, ranges: nine })) });
	const all = (...providers: ReturnType<typeof one>[]): Hours => ({ same: false, extra_openings: 0, inactive_with_hours: 0, providers });
	const shown = fromHours(all(one('a', ['sat'])), '');

	it('is nothing when the change is the one the owner made', () => {
		const input = { days: ['sat'], ranges: [{ start: '16:00', end: '20:00' }] };
		expect(losses(all(one('a', ['sat']), one('b', ['sat'])), '', shown, input)).toEqual([]);
	});

	it('includes a day that would open', () => {
		const input = { days: ['sat'], ranges: nine };
		expect(losses(all(one('a', ['sat']), one('b', [])), '', shown, input)).toEqual([{ name: 'b', opens: ['sat'], closes: [], times: [] }]);
	});
});
