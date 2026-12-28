import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { listEntities, createEntity } from '$lib/api/entities';
import Page from './+page.svelte';
import { CLOSED } from '../messages';

vi.mock('$lib/api/entities', () => ({ listEntities: vi.fn(), createEntity: vi.fn(), deleteEntity: vi.fn() }));
vi.mock('../data', () => ({ loadDay: vi.fn(() => Promise.resolve({ date_label: '', provider_label: '', providers: [] })) }));

const row = (id: string, data: Record<string, unknown>) => ({ id, version: 1, data });
const rows: Record<string, ReturnType<typeof row>[]> = {
	availability_override: [
		row('old', { from: '2000-01-01', until: '2000-01-01', kind: 'closed' }),
		row('next', { from: '2999-03-21', until: '2999-03-21', kind: 'closed' })
	],
	location: [row('l1', { name: 'مطب' })],
	provider: []
};

describe('closed days', () => {
	afterEach(() => {
		cleanup();
		vi.clearAllMocks();
	});

	it('lists only what is ahead, asks no branch when there is one, and wants a day', async () => {
		vi.mocked(listEntities).mockImplementation((type: string) => Promise.resolve({ items: rows[type], next: null }) as never);
		render(Page);
		await waitFor(() => expect(screen.getByText(CLOSED.list)).toBeTruthy());
		expect(document.querySelectorAll('[aria-labelledby=closed-list] li')).toHaveLength(1);
		expect(screen.queryByText(CLOSED.branch)).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: CLOSED.save }));
		expect(screen.getByRole('alert').textContent?.trim()).toBe(CLOSED.pickDay);
		expect(createEntity).not.toHaveBeenCalled();
	});
});
