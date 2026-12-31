import { fireEvent, render, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as entities from '$lib/api/entities';
import type { ViewNode } from '$lib/api/views';
import { PATTERNS } from '$lib/messages/patterns';
import { session } from '$lib/session.svelte';
import { givenReads, type RecordsSource } from './reads';
import ViewTree from './ViewTree.svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/entities', async (original) => ({ ...(await original<object>()), updateEntity: vi.fn(), revisions: vi.fn() }));

const source = {
	entity: { label: 'درخواست', labelPlural: 'درخواست‌ها', columns: [], titleColumn: 'name', schema: { type: 'object', properties: { name: { type: 'string', 'x-label': 'نام' } } } },
	row: { id: 'r1', version: 2, value: { name: 'خریدار' } }
} as unknown as RecordsSource;
const node: ViewNode = { id: 'one', type: 'record-view', bind: { from: 'entities.row', where: { type: 'shop_request', key: 'r1' } } };
const draw = () => render(ViewTree, { props: { root: { id: '', type: 'view', children: [node] }, reads: givenReads({ records: source }) } });

afterEach(() => {
	vi.resetAllMocks();
	session.perms = [];
	document.body.innerHTML = '';
});

describe('record-view', () => {
	it('saves through the record route against the version it read, and reads the history', async () => {
		vi.mocked(entities.revisions).mockResolvedValue([]);
		vi.mocked(entities.updateEntity).mockResolvedValue({ id: 'r1', version: 3 } as never);
		const { container } = draw();
		await fireEvent.input(await within(container).findByLabelText('نام', { exact: false }), { target: { value: 'خریدار دیگر' } });
		await fireEvent.click(within(container).getByRole('button', { name: PATTERNS.save }));
		await vi.waitFor(() => expect(entities.updateEntity).toHaveBeenCalledWith('shop_request', 'r1', { name: 'خریدار دیگر' }, 2));
		expect(entities.revisions).toHaveBeenCalledWith('shop_request', 'r1');
	});

	it('offers no saving or history without the right to write', async () => {
		session.perms = ['shop_request:read'];
		const { container } = draw();
		await within(container).findByLabelText('نام', { exact: false });
		expect(within(container).queryByRole('button', { name: PATTERNS.save })).toBeNull();
		expect(within(container).queryByRole('button', { name: PATTERNS.delete })).toBeNull();
		expect(within(container).queryByRole('region')).toBeNull();
	});
});
