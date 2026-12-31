import { describe, expect, it } from 'vitest';
import type { ViewNode } from '$lib/api/views';
import type { ReadAnswer } from './adapters';
import { VIEWS } from './registry';

describe('no screen document reaches a delete', () => {
	const entity = { columns: [], commands: { create: 'note.create', update: 'note.update', delete: 'note.delete' } };
	const answer = { state: 'records', source: { entity, load: () => {}, run: () => {} } } as unknown as ReadAnswer;
	const node = { id: 'n', type: '', props: {} } as ViewNode;
	const parts = Object.entries(VIEWS).filter(([, v]) => v.takes === 'records');

	it.each(parts)('%s is handed no delete command', (_type, part) => {
		const props = part.adapt(node, answer) as { entity?: typeof entity } | null;
		expect(props?.entity?.commands.delete).toBeUndefined();
		if (props?.entity) expect(props.entity.commands.update).toBe('note.update');
	});
});
