import { fireEvent, render, screen } from '@testing-library/svelte';
import { expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn() };
});

import { Problem } from '$lib/api';
import * as commands from '$lib/api/commands';
import * as entities from '$lib/api/entities';
import { CHARGES } from '$lib/messages/charges';
import Month from './+page.svelte';

const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data, updated_at: '2026-12-01T00:00:00Z' });

it('retry after a failed month asks for the month again and shows it', async () => {
	vi.mocked(entities.listEntities).mockImplementation(async (type: string) =>
		({ items: type === 'charges_building' ? [row('b1', { title: 'ساختمان نمونه' })] : [], refTitles: {} }) as never
	);
	let failed = false;
	vi.mocked(commands.runCommand).mockImplementation(async (name: string) => {
		if (name === 'charges.leases.ending') return { leases: [] } as never;
		if (name === 'charges.expense.list') return { total_rial: 0, expenses: [] } as never;
		if (!failed) {
			failed = true;
			throw new Problem({ status: 500, title: 'x', detail: 'x' });
		}
		return { month: '1405-09', posted: false, expected_rial: 0, received_rial: 0, owed_rial: 0, owing: [] } as never;
	});
	render(Month);
	await fireEvent.click(await screen.findByRole('button', { name: /تلاش/ }));
	expect(await screen.findByText(CHARGES.nobodyOwes)).toBeTruthy();
});
