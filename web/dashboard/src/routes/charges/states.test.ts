import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn() };
});

import { Problem } from '$lib/api';
import * as commands from '$lib/api/commands';
import * as entities from '$lib/api/entities';
import { CHARGES } from '$lib/messages/charges';
import Expenses from './Expenses.svelte';
import Leases from './Leases.svelte';

const refused = () => Promise.reject(new Problem({ status: 500, title: 'x', detail: 'x' }));

beforeEach(() => vi.clearAllMocks());

describe('expenses: waiting, failed and empty are three different things', () => {
	it('says nothing is there only after the server says so', async () => {
		vi.mocked(commands.runCommand).mockReturnValue(new Promise(() => {}));
		render(Expenses, { building: 'b1' });
		expect(screen.queryByText(CHARGES.noExpenses)).toBeNull();
	});

	it('shows a failure with a retry that asks again, and no empty list', async () => {
		vi.mocked(commands.runCommand).mockImplementationOnce(refused).mockResolvedValue({ total_rial: 0, expenses: [] });
		render(Expenses, { building: 'b1' });
		const retry = await screen.findByRole('button', { name: /تلاش/ });
		expect(screen.queryByText(CHARGES.noExpenses)).toBeNull();
		await fireEvent.click(retry);
		expect(await screen.findByText(CHARGES.noExpenses)).toBeTruthy();
	});
});

describe('leases: waiting, failed and empty are three different things', () => {
	it('says nothing is there only after the server says so', () => {
		vi.mocked(entities.listEntities).mockReturnValue(new Promise(() => {}));
		render(Leases, { units: [], ending: [] });
		expect(screen.queryByText(CHARGES.noLeases)).toBeNull();
	});

	it('shows a failure with a retry that asks again, and no empty list', async () => {
		vi.mocked(entities.listEntities)
			.mockImplementationOnce(refused)
			.mockImplementationOnce(refused)
			.mockResolvedValue({ items: [], refTitles: {} } as never);
		render(Leases, { units: [], ending: [] });
		const retry = await screen.findByRole('button', { name: /تلاش/ });
		expect(screen.queryByText(CHARGES.noLeases)).toBeNull();
		await fireEvent.click(retry);
		expect(await screen.findByText(CHARGES.noLeases)).toBeTruthy();
	});
});
