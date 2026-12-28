import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn() };
});

import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import type { ModuleInfo } from '$lib/types';
import { CSV_COLUMNS } from '../logic';
import { CRM } from '../messages';
import Import from './+page.svelte';

describe('CRM import preview', () => {
	it('shows a possible duplicate, and imports it only when asked to', async () => {
		vi.mocked(mods.modules).mockResolvedValue([{ id: 'crm', name: 'crm', enabled: true, entities: [] } as unknown as ModuleInfo]);
		// Already recorded: another name, the same telephone number.
		vi.mocked(entities.listEntities).mockResolvedValue({
			items: [{ id: 'b1', version: 1, data: { name: 'کلینیک ساختگی الف', city: 'شیراز', phone: '07130000001' } }],
			next: null
		});
		const { container } = render(Import);
		const input = container.querySelector('input[type=file]') as HTMLInputElement;
		const row: Partial<Record<(typeof CSV_COLUMNS)[number], string>> = { name: 'کلینیک ساختگی ب', city: 'شیراز', phone: '07130000001' };
		const csv = `${CSV_COLUMNS.join(',')}\n${CSV_COLUMNS.map((c) => row[c] ?? '').join(',')}\n`;
		Object.defineProperty(input, 'files', { value: [new File([csv], 'sample.csv', { type: 'text/csv' })], configurable: true });
		await fireEvent.change(input);

		const anyway = await screen.findByRole('checkbox', { name: CRM.importAnyway });
		expect(screen.getByTestId('import-preview')).toHaveTextContent('کلینیک ساختگی ب');
		expect(anyway).not.toBeChecked();
		const run = screen.getByRole('button', { name: CRM.runImport('۰') });
		expect(run).toBeDisabled();
		await fireEvent.click(anyway);
		expect(screen.getByRole('button', { name: CRM.runImport('۱') })).toBeEnabled();
	});
});
