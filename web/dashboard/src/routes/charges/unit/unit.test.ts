import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
vi.mock('$app/state', () => ({ page: { params: { id: 'u1' } } }));
vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/entities', () => ({ getEntity: vi.fn(), listEntities: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn() }));
import * as commands from '$lib/api/commands';
import * as entities from '$lib/api/entities';
import * as site from '$lib/api/site';
import { CHARGES } from '../messages';
import Unit from './[id]/+page.svelte';

beforeAll(() => {
	vi.stubEnv('TZ', 'America/Los_Angeles');
	// The stub must reach Date, or these cases prove nothing.
	expect(new Date('2026-12-28T12:00:00Z').getTimezoneOffset()).toBe(480);
});
afterAll(() => void vi.unstubAllEnvs());

beforeEach(() => {
	vi.mocked(entities.getEntity).mockResolvedValue({ id: 'u1', data: { label: '1' } } as never);
	vi.mocked(entities.listEntities).mockResolvedValue({
		items: [{ id: 'l1', data: { unit: 'u1', tenant: 't1', from: '2026-01-01' } }],
		refTitles: { t1: 'الف' },
		next: null
	} as never);
	vi.mocked(commands.runCommand).mockReset();
	vi.mocked(commands.runCommand).mockResolvedValue({ balance_rial: 0, lines: [] } as never);
	vi.useFakeTimers({ toFake: ['Date'] });
});
afterEach(() => void vi.useRealTimers());

/** Fills the dialog for one more charge and saves it. */
async function charge(at: string, zone: string | null) {
	vi.setSystemTime(new Date(at));
	if (zone) vi.mocked(site.siteInfo).mockResolvedValue({ timezone: zone } as never);
	else vi.mocked(site.siteInfo).mockRejectedValue(new Error('no'));
	render(Unit);
	(await screen.findByRole('button', { name: CHARGES.addCharge })).click();
	const dialog = within(await screen.findByRole('dialog'));
	await fireEvent.input(dialog.getByLabelText(CHARGES.amount, { exact: false }), { target: { value: '1000' } });
	await new Promise((done) => setTimeout(done));
	dialog.getByRole('button', { name: CHARGES.save }).click();
	return dialog;
}
const sent = () => vi.mocked(commands.runCommand).mock.calls.find(([name]) => name === 'charges.charge.add')?.[1] as { month: string } | undefined;

describe('the month a charge is added to is the site’s, not the device’s', () => {
	// A minute before and after the Tehran midnight that starts Dey, and the Lisbon one that starts Tir.
	for (const [zone, at, month] of [
		['Asia/Tehran', '2026-12-21T20:29:00Z', '1405-09'],
		['Asia/Tehran', '2026-12-21T20:31:00Z', '1405-10'],
		['Europe/Lisbon', '2026-06-21T22:59:00Z', '1405-03'],
		['Europe/Lisbon', '2026-06-21T23:01:00Z', '1405-04']
	] as const) {
		it(`on a site in ${zone} at ${at} it is ${month}`, async () => {
			const dialog = await charge(at, zone);
			await waitFor(() => expect(sent()?.month).toBe(month));
			expect(dialog.queryByText(CHARGES.month)).toBeNull();
		});
	}

	it('is asked for, and nothing is sent, when the time zone cannot be read', async () => {
		const dialog = await charge('2026-12-28T21:30:00Z', null);
		await screen.findByText(CHARGES.errors.date);
		expect(dialog.getByText(CHARGES.month)).toBeTruthy();
		expect(sent()).toBeUndefined();
	});

	it('cannot be saved before the time zone has answered', async () => {
		vi.setSystemTime(new Date('2026-12-21T20:31:00Z'));
		let answer: (v: never) => void = () => {};
		vi.mocked(site.siteInfo).mockReturnValue(new Promise((done) => (answer = done)));
		render(Unit);
		(await screen.findByRole('button', { name: CHARGES.addCharge })).click();
		const dialog = within(await screen.findByRole('dialog'));
		await fireEvent.input(dialog.getByLabelText(CHARGES.amount, { exact: false }), { target: { value: '1000' } });
		const save = dialog.getByRole('button', { name: CHARGES.save }) as HTMLButtonElement;
		expect(save.disabled).toBe(true);
		answer({ timezone: 'Asia/Tehran' } as never);
		await waitFor(() => expect(save.disabled).toBe(false));
		expect(screen.queryByText(CHARGES.errors.date)).toBeNull();
		save.click();
		await waitFor(() => expect(sent()?.month).toBe('1405-10'));
	});
});
