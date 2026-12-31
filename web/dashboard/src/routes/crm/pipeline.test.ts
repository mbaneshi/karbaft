/**
 * Two people on one pipeline: a stage is saved over the version this screen read, so a change made
 * elsewhere in between is refused rather than overwritten.
 */
import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<typeof import('$lib/api/entities')>()), listEntities: vi.fn(), updateEntity: vi.fn() }));
vi.mock('./data', async (orig) => ({ ...(await orig<typeof import('./data')>()), crmInfo: async () => ({}) }));

import * as entities from '$lib/api/entities';
import Page from './+page.svelte';

describe.each([
	['the page', false],
	['its document', true]
])('a stage change: %s', (_, tree) => {
	beforeEach(() => {
		vi.resetAllMocks();
		if (tree) localStorage.setItem('karb.screens.tree', '1');
		vi.mocked(entities.listEntities).mockImplementation((async (type: string) => ({
			items: type === 'crm_opportunity' ? [{ id: 'o1', version: 7, data: { title: 'سایت', stage: 'new' } }] : [],
			next: null,
			ref_titles: {}
		})) as never);
		vi.mocked(entities.updateEntity).mockResolvedValue({ id: 'o1', version: 9 });
	});
	afterEach(() => localStorage.removeItem('karb.screens.tree'));

	it('is saved over the version that was read, then over the one the save gave', async () => {
		render(Page);
		const move = async (nth: number) => {
			const list = await waitFor(() => {
				const found = document.querySelector<HTMLButtonElement>('#crm-stage-o1');
				expect(found).not.toBeNull();
				expect(found!.disabled).toBe(false);
				return found!;
			});
			await fireEvent.keyDown(list, { key: 'ArrowDown' });
			const options = await screen.findAllByRole('option');
			await fireEvent.pointerUp(options[nth], { pointerType: 'mouse' });
		};
		await move(1);
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledTimes(1));
		await screen.findByTestId('opportunity');
		await move(2);
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledTimes(2));
		expect(vi.mocked(entities.updateEntity).mock.calls.map((c) => c[3])).toEqual([7, 9]);
	});
});
