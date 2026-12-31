/**
 * What `/charges/setup` does today, pinned before it is drawn from a document:
 * this file must stay green, unchanged, when it is.
 */
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn() };
});

import { base } from '$app/paths';
import { NETWORK_ERROR, Problem } from '$lib/api';
import * as commands from '$lib/api/commands';
import * as entities from '$lib/api/entities';
import { faDigits } from '$lib/components/digits';
import { toasts } from '$lib/components';
import { CHARGES } from '../messages';
import Setup from './+page.svelte';

const row = (id: string, title: string) => ({ id, version: 1, data: { title }, updated_at: '2026-12-01T00:00:00Z' });
const buildings = (...titles: string[]) =>
	vi.mocked(entities.listEntities).mockResolvedValue({ items: titles.map((t, i) => row(`b${i + 1}`, t)), next: null });
const run = vi.mocked(commands.runCommand);
const button = (name: string) => screen.getByRole('button', { name });
const paste = (text: string) => fireEvent.input(screen.getByLabelText(CHARGES.table), { target: { value: text } });
const TWO = '1, مستأجر ساختگی, 09120000000, 8500000, 1405/01/01\n2, مستأجر دیگر, , 100, 1405/07/01';

beforeEach(() => {
	vi.clearAllMocks();
	vi.spyOn(toasts, 'show').mockImplementation(() => '' as never);
	buildings('ساختمان نمونه');
	run.mockResolvedValue({ added: 2 } as never);
});
afterEach(() => vi.restoreAllMocks());

async function opened() {
	render(Setup);
	await screen.findByRole('heading', { name: CHARGES.setupUnits });
}

describe('the setup page', () => {
	it('has its name and the way back to the charges', async () => {
		await opened();
		expect(screen.getByRole('heading', { name: CHARGES.setup })).toBeTruthy();
		expect(screen.getByRole('link', { name: CHARGES.title }).getAttribute('href')).toBe(`${base}/charges`);
		expect(vi.mocked(entities.listEntities).mock.calls[0][0]).toBe('charges_building');
	});

	it('with no building says so and offers to make one, and no form', async () => {
		buildings();
		render(Setup);
		expect(await screen.findByText(CHARGES.noBuilding)).toBeTruthy();
		expect(screen.getByRole('link', { name: CHARGES.addBuilding }).getAttribute('href')).toBe(`${base}/e/charges_building/new`);
		expect(screen.queryByLabelText(CHARGES.table)).toBeNull();
	});

	it('says why the buildings could not be read, and reads them again', async () => {
		vi.mocked(entities.listEntities).mockRejectedValueOnce(new TypeError('offline'));
		render(Setup);
		expect(await screen.findByText(NETWORK_ERROR)).toBeTruthy();
		await fireEvent.click(screen.getByRole('button', { name: /دوباره/ }));
		expect(await screen.findByRole('heading', { name: CHARGES.setupUnits })).toBeTruthy();
	});

	it('asks which building only when there is more than one', async () => {
		await opened();
		expect(screen.queryByText(CHARGES.building)).toBeNull();
	});

	it('shows the choice of building for two', async () => {
		buildings('الف', 'ب');
		await opened();
		expect(screen.getByText(CHARGES.building)).toBeTruthy();
	});

	it('makes units from the first number to the last', async () => {
		await opened();
		expect(button(CHARGES.makeUnits)).toHaveProperty('disabled', true);
		await fireEvent.input(screen.getByLabelText(CHARGES.toUnit), { target: { value: '12' } });
		await fireEvent.click(button(CHARGES.makeUnits));
		await waitFor(() => expect(run).toHaveBeenCalled());
		expect(run.mock.calls[0].slice(0, 2)).toEqual(['charges.setup.units', { building: 'b1', from: 1, to: 12 }]);
		await waitFor(() => expect(toasts.show).toHaveBeenCalledWith(CHARGES.unitsMade(faDigits(2)), 'success'));
	});

	it('reads the pasted table, sends its rows and empties the box', async () => {
		await opened();
		await paste(TWO);
		await fireEvent.click(button(CHARGES.importRows(faDigits(2))));
		await waitFor(() => expect(run).toHaveBeenCalled());
		expect(run.mock.calls[0].slice(0, 2)).toEqual([
			'charges.setup.leases',
			{
				building: 'b1',
				rows: [
					{ unit: '1', name: 'مستأجر ساختگی', phone: '09120000000', rent_rial: 85_000_000, from: '2026-03-21', until: '' },
					{ unit: '2', name: 'مستأجر دیگر', phone: '', rent_rial: 1000, from: '2026-09-23', until: '' }
				]
			}
		]);
		await waitFor(() => expect((screen.getByLabelText(CHARGES.table) as HTMLTextAreaElement).value).toBe(''));
		expect(toasts.show).toHaveBeenCalledWith(CHARGES.imported(faDigits(2)), 'success');
	});

	it('names a heading line it leaves out', async () => {
		await opened();
		await paste(`واحد، نام\n${TWO}`);
		expect(screen.getByRole('status').textContent).toContain('واحد، نام');
		expect(button(CHARGES.importRows(faDigits(2)))).toBeTruthy();
	});

	it('does not send while a line cannot be sent', async () => {
		await opened();
		await paste('2, , , 100, 1405/01/01');
		expect(screen.getByText(new RegExp(CHARGES.errors.name))).toBeTruthy();
		expect(button(CHARGES.importRows(faDigits(1)))).toHaveProperty('disabled', true);
	});

	it('marks the line the server refused, and keeps what was pasted', async () => {
		run.mockRejectedValue(new Problem({ status: 422, title: 't', detail: 'd', error_codes: { '/rows/1/phone': 'invalid' } }));
		await opened();
		await paste(TWO);
		await fireEvent.click(button(CHARGES.importRows(faDigits(2))));
		expect(await screen.findByRole('alert')).toHaveProperty('textContent', CHARGES.badRows);
		expect(screen.getByText(`${CHARGES.row(faDigits(2))}: ${CHARGES.errors.phone}`)).toBeTruthy();
		expect((screen.getByLabelText(CHARGES.table) as HTMLTextAreaElement).value).toBe(TWO);
	});
});
