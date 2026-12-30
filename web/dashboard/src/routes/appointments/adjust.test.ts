import { afterEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn(async () => ({ provider_label: 'الطبيب' })) }));
import * as commands from '$lib/api/commands';
import { adjust, WORD_WAIT_MS } from './adjust';

const provider = () => [{ id: 'appointments', enabled: true, entities: [{ type: 'provider', label: 'پزشک', label_plural: 'پزشک‌ها' }] }] as never;
const label = (mods: { entities: { label: string }[] }[]) => mods[0].entities[0].label;

describe("appointments' read of the site's provider word", () => {
	it('is marked { read: true }, so the shared answers do not count it as a write and forget the module list', async () => {
		// find_slots is a POST that only reads. Unmarked, every module-list load would count as a write
		// and drop the kept list at once: share-get would stop working and no other test would turn red.
		await adjust([{ id: 'appointments', enabled: true, entities: [] }] as never);
		expect(commands.runCommand).toHaveBeenCalledWith('appointment.find_slots', {}, { read: true });
	});

	it('asks nothing when the module is off', async () => {
		vi.mocked(commands.runCommand).mockClear();
		await adjust([{ id: 'appointments', enabled: false, entities: [] }] as never);
		expect(commands.runCommand).not.toHaveBeenCalled();
	});
});

describe('how long the module list waits for the word', () => {
	/** Runs `adjust` with the word answered by `answer`, `ms` of fake time later. */
	async function after(ms: number, answer: () => Promise<unknown>) {
		vi.useFakeTimers();
		vi.mocked(commands.runCommand).mockImplementationOnce(answer as never);
		let got: string | undefined;
		void adjust(provider()).then((mods) => (got = label(mods as never)));
		await vi.advanceTimersByTimeAsync(ms);
		return () => got;
	}
	const answered = (ms: number) => () => new Promise((done) => setTimeout(() => done({ provider_label: 'وکیل' }), ms));
	afterEach(() => void vi.useRealTimers());

	it('takes a word that answers in time, without waiting out the clock', async () => {
		expect((await after(0, async () => ({ provider_label: 'وکیل' })))()).toBe('وکیل');
	});

	it('keeps the served titles when no answer ever comes', async () => {
		const got = await after(WORD_WAIT_MS - 1, () => new Promise(() => {}));
		expect(got()).toBeUndefined();
		await vi.advanceTimersByTimeAsync(1);
		expect(got()).toBe('پزشک');
	});

	it('does not change the titles when the word comes late', async () => {
		const got = await after(WORD_WAIT_MS, answered(WORD_WAIT_MS + 500));
		expect(got()).toBe('پزشک');
		await vi.advanceTimersByTimeAsync(1000);
		expect(got()).toBe('پزشک');
	});

	it('keeps the served titles at once when the answer is an error', async () => {
		expect((await after(0, () => Promise.reject(new Error('no'))))()).toBe('پزشک');
	});
});
