import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));

import * as commands from '$lib/api/commands';
import { APPT } from './messages';
import NewBooking from './NewBooking.svelte';

/** Every question for free times waits until the test answers it, in any order. */
type Input = { service?: string; provider?: string; day?: string };
let asked: { input: Input; answer: (v: unknown) => void; fail: (e: unknown) => void }[];
const base = { services: [{ id: 'a', name: 'ویزیت' }, { id: 'b', name: 'لیزر' }], providers: [], any_provider: false, days: [], slots: [], empty_note: false };
const answers: Record<string, unknown> = {
	'': base,
	a: { ...base, services: [], providers: [{ id: 'pa', name: 'دکتر آ' }] },
	b: { ...base, services: [], providers: [{ id: 'pb', name: 'دکتر ب' }, { id: 'pc', name: 'دکتر پ' }] },
	'b/pb': { ...base, slots: [{ start: 'T-pb', label: '۰۹:۰۰' }] },
	'b/pc': { ...base, slots: [{ start: 'T-pc', label: '۱۰:۰۰' }] }
};
const keyOf = (i: Input) => [i.service, i.provider].filter(Boolean).join('/');
const waiting = (key: string) => waitFor(() => {
	const q = asked.find((x) => keyOf(x.input) === key);
	expect(q, `asked for ${key}`).toBeTruthy();
	return q!;
});
async function answer(key: string) {
	const q = await waiting(key);
	asked.splice(asked.indexOf(q), 1);
	q.answer(answers[key]);
	await new Promise((done) => setTimeout(done, 5));
}
const choose = async (name: string) => fireEvent.click(await screen.findByRole('button', { name }));
const names = () => within(screen.getByRole('dialog')).getAllByRole('button').map((b) => b.textContent?.trim());

beforeEach(() => {
	localStorage.clear();
	asked = [];
	vi.mocked(commands.runCommand).mockReset();
	vi.mocked(commands.runCommand).mockImplementation(((name: string, input: Input) =>
		name === 'appointment.find_slots' ? new Promise((answer, fail) => asked.push({ input, answer, fail })) : Promise.resolve({ booking: 'b9', tracking_code: 'Z' })) as never);
	render(NewBooking, { open: true, date: '2026-12-12', ondone: () => {} });
});

describe('only the latest question may write', () => {
	it("a slow answer for service A after B was chosen: B's doctors stand", async () => {
		await answer('');
		await choose('ویزیت');
		await choose('لیزر');
		await answer('b');
		await answer('a');
		expect(names()).toContain('دکتر ب');
		expect(names()).not.toContain('دکتر آ');
	});

	it("a slow answer for doctor B after P was chosen: P's times stand, and that time is what is booked", async () => {
		await answer('');
		await choose('لیزر');
		await answer('b');
		await choose('دکتر ب');
		await waiting('b/pb');
		await choose('دکتر پ');
		await answer('b/pc');
		await answer('b/pb');
		expect(names()).toContain('۱۰:۰۰');
		expect(names()).not.toContain('۰۹:۰۰');
		await choose('۱۰:۰۰');
		await fireEvent.input(screen.getByLabelText(/نام بیمار/), { target: { value: 'علی' } });
		await fireEvent.input(screen.getByLabelText(/^موبایل/), { target: { value: '09120000001' } });
		await choose(APPT.save);
		await waitFor(() => expect(commands.runCommand).toHaveBeenCalledWith('appointment.book', expect.objectContaining({ service: 'b', provider: 'pc', start: 'T-pc' })));
	});

	it("while the new doctor's times are read the old one's cannot be picked", async () => {
		await answer('');
		await choose('لیزر');
		await answer('b');
		await choose('دکتر ب');
		await answer('b/pb');
		expect(names()).toContain('۰۹:۰۰');
		await choose('دکتر پ');
		await waiting('b/pc');
		expect(names()).not.toContain('۰۹:۰۰');
	});

	it("while the new service's doctors are read the old one's cannot be picked", async () => {
		await answer('');
		await choose('لیزر');
		await answer('b');
		await choose('ویزیت');
		await waiting('a');
		expect(names()).not.toContain('دکتر ب');
	});

	it('a late failure of what was left says nothing', async () => {
		await answer('');
		await choose('ویزیت');
		await choose('لیزر');
		const late = await waiting('a');
		await answer('b');
		late.fail(new TypeError('Failed to fetch'));
		await new Promise((done) => setTimeout(done, 5));
		expect(screen.queryByRole('alert')).toBeNull();
		expect(names()).toContain('دکتر ب');
	});
});
