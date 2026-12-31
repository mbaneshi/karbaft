import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<typeof import('$lib/api/entities')>()), createEntity: vi.fn(), listEntities: vi.fn() }));
vi.mock('../data', async (orig) => ({ ...(await orig<typeof import('../data')>()), crmInfo: async () => ({}) }));

import * as entities from '$lib/api/entities';
import { faDigits } from '$lib/components/digits';
import { CSV_COLUMNS } from '../logic';
import { CRM } from '../messages';
import Page from './+page.svelte';

const row = (values: Record<string, string>) => CSV_COLUMNS.map((c) => values[c] ?? '').join(',');
const file = [CSV_COLUMNS.join(','), row({ name: 'آشنا', source_ref: 'ref-1' }), row({ name: 'تازه', source_ref: 'ref-2' })].join('\n');

describe.each([
	['the page', false],
	['its document', true]
])('import of businesses: %s', (_, tree) => {
	beforeEach(() => {
		vi.resetAllMocks();
		if (tree) localStorage.setItem('karb.screens.tree', '1');
		vi.mocked(entities.listEntities).mockResolvedValue({ items: [{ id: 'b1', version: 1, data: { name: 'آشنا', source_ref: 'ref-1' }, updated_at: '2026-12-01T00:00:00Z' }], next: null });
		vi.mocked(entities.createEntity).mockResolvedValue({ id: 'new', version: 1 });
	});
	afterEach(() => localStorage.removeItem('karb.screens.tree'));

	it('does not let a certain duplicate through', async () => {
		render(Page);
		const input = await waitFor(() => {
			const found = document.querySelector<HTMLInputElement>('input[type=file]');
			expect(found).not.toBeNull();
			return found!;
		});
		await fireEvent.change(input, { target: { files: [new File([file], 'b.csv', { type: 'text/csv' })] } });
		await fireEvent.click(await screen.findByRole('button', { name: CRM.runImport(faDigits(1)) }));
		await screen.findByRole('status');
		const made = vi.mocked(entities.createEntity).mock.calls.filter(([type]) => type === 'crm_business');
		expect(made.map(([, data]) => (data as { name: string }).name)).toEqual(['تازه']);
	});
});
