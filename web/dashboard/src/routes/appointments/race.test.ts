import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';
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
