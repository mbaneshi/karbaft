import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import Revisions from './Revisions.svelte';
import { UI } from '$lib/messages/ui';

const revs = [
	{ at: '2026-12-06T10:00:00Z', actor: 'mehdi', event: 'updated', version: 3, data: { title: 'سه' } },
	{ at: '2026-12-05T10:00:00Z', actor: 'mehdi', event: 'updated', version: 2, data: { title: 'دو' } },
	{ at: '2026-12-04T10:00:00Z', actor: 'sara', event: 'created', version: 1, data: { title: 'یک' } }
];

describe('Revisions', () => {
	it('lists each revision with actor and event', () => {
		render(Revisions, { revisions: revs, onrestore: () => {} });
		expect(screen.getAllByRole('listitem')).toHaveLength(3);
		expect(screen.getByText('sara')).toBeInTheDocument();
		expect(screen.getByText('ایجاد')).toBeInTheDocument();
	});

	it('restore passes that revision data', async () => {
		const onrestore = vi.fn();
		render(Revisions, { revisions: revs, onrestore });
		await fireEvent.click(screen.getAllByRole('button', { name: UI.restore })[1]);
		expect(onrestore).toHaveBeenCalledWith({ title: 'دو' });
	});

	it('shows an empty note', () => {
		render(Revisions, { revisions: [], onrestore: () => {} });
		expect(screen.getByText(UI.empty)).toBeInTheDocument();
	});
});
