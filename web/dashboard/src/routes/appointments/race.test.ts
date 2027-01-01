import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
vi.mock('$lib/api/modules', () => ({ modules: vi.fn(async () => [{ id: 'appointments', enabled: true, entities: [] }]) }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
import * as commands from '$lib/api/commands';
import { APPT } from './messages';
import Page from './+page.svelte';

it('a slow answer for the day before does not stand under the day chosen after it', async () => {
	const waiting: { date: string; answer: (v: unknown) => void }[] = [];
	const day = (date: string) => ({ date_label: date, providers: [] });
	vi.useFakeTimers({ toFake: ['Date'] });
	vi.setSystemTime(new Date('2026-12-12T09:00:00Z'));
	vi.mocked(commands.runCommand).mockImplementation((async (name: string, input: { date: string }) => {
		if (name !== 'appointment.day') return { bookings: [], waiting: 0 };
		return input.date === '2026-12-12' ? day(input.date) : new Promise((answer) => waiting.push({ date: input.date, answer }));
	}) as never);
	render(Page);
	const label = () => screen.getByTestId('date-label').textContent;
	await waitFor(() => expect(label()).toBe('2026-12-12'));
	await fireEvent.click(screen.getByRole('button', { name: APPT.nextDay }));
	await fireEvent.click(screen.getByRole('button', { name: APPT.nextDay }));
	await waitFor(() => expect(waiting.map((w) => w.date)).toEqual(['2026-12-13', '2026-12-14']));
	waiting[1].answer(day('2026-12-14'));
	await waitFor(() => expect(label()).toBe('2026-12-14'));
	waiting[0].answer(day('2026-12-13'));
	await new Promise((done) => setTimeout(done, 20));
	expect(label()).toBe('2026-12-14');
	vi.useRealTimers();
});

describe('until the chosen day has answered', () => {
	const booking = { id: 'b1', start_label: '۰۹:۰۰', end_label: '۰۹:۳۰', service: 'ویزیت', service_id: 's1', status: 'booked', name: 'بیمار امروز', mobile: '09120000000', tracking_code: '', allowed: [], movable: false, reminder: null };
	let tomorrow: { answer: (v: unknown) => void; fail: (e: unknown) => void };
	beforeEach(async () => {
		vi.useFakeTimers({ toFake: ['Date'] });
		vi.setSystemTime(new Date('2026-12-12T09:00:00Z'));
		vi.mocked(commands.runCommand).mockImplementation((async (name: string, input: { date: string }) => {
			if (name !== 'appointment.day') return { bookings: [], waiting: 0 };
			if (input.date !== '2026-12-12') return new Promise((answer, fail) => (tomorrow = { answer, fail }));
			return { date_label: input.date, provider_label: 'مشاور', providers: [{ id: 'p1', name: 'دکتر الف', bookings: [booking] }] };
		}) as never);
		render(Page);
		await screen.findByText('بیمار امروز');
		await fireEvent.click(screen.getByRole('button', { name: APPT.nextDay }));
	});
	afterEach(() => void vi.useRealTimers());

	it('no booking of the day before is on the screen: nobody rings today’s patient for tomorrow', async () => {
		await waitFor(() => expect(screen.queryByText('بیمار امروز')).toBeNull());
		expect(screen.queryByTestId('date-label')).toBeNull();
		// The site's word for a provider is no day's: the line under the title stays.
		expect(screen.getByText(APPT.words('مشاور').intro)).toBeTruthy();
		tomorrow.answer({ date_label: '2026-12-13', providers: [] });
		await waitFor(() => expect(screen.getByTestId('date-label').textContent).toBe('2026-12-13'));
	});

	it('nor above an error', async () => {
		tomorrow.fail(new TypeError('offline'));
		await screen.findByRole('alert');
		expect(screen.queryByTestId('date-label')).toBeNull();
		expect(screen.queryByText('بیمار امروز')).toBeNull();
	});
});
