import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import Revisions from './Revisions.svelte';
import { ENTITIES } from '$lib/messages/entities';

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
		expect(screen.getByText('ساخته شد')).toBeInTheDocument();
	});

	it('restore passes that revision data', async () => {
		const onrestore = vi.fn();
		render(Revisions, { revisions: revs, onrestore });
		await fireEvent.click(screen.getAllByRole('button', { name: ENTITIES.restore })[1]);
		expect(onrestore).toHaveBeenCalledWith({ title: 'دو' });
	});

	it('names the person, or a Persian label, never a raw sub', () => {
		render(Revisions, {
			revisions: [
				{ at: '2026-12-07T10:00:00Z', actor: '0190-aaaa', actor_kind: 'human', actor_name: 'mehdi', event: 'updated', version: 4, data: {} },
				{ at: '2026-12-06T10:00:00Z', actor: 'agent:0190-aaaa', actor_kind: 'agent', actor_name: 'mehdi', event: 'updated', version: 3, data: {} },
				{ at: '2026-12-05T10:00:00Z', actor: 'system', actor_kind: 'system', actor_name: null, event: 'updated', version: 2, data: {} },
				{ at: '2026-12-04T10:00:00Z', actor: 'gone-user', actor_kind: 'human', actor_name: null, event: 'created', version: 1, data: {} }
			],
			onrestore: () => {}
		});
		const items = screen.getAllByRole('listitem').map((li) => li.textContent ?? '');
		expect(items[0]).toContain('mehdi');
		expect(items[1]).toContain(ENTITIES.agentFor);
		expect(items[2]).toContain(ENTITIES.actors.system);
		expect(items[3]).toContain(ENTITIES.actors.unknown);
		expect(items.join(' ')).not.toMatch(/system|0190|gone-user/);
	});

	it('shows an empty note', () => {
		render(Revisions, { revisions: [], onrestore: () => {} });
		expect(screen.getByText(ENTITIES.historyEmpty)).toBeInTheDocument();
	});
});
