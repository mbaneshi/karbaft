import { fireEvent, render, within } from '@testing-library/svelte';
import { beforeAll, afterEach, describe, expect, it, vi } from 'vitest';
import * as entities from '$lib/api/entities';
import type { ViewNode } from '$lib/api/views';
import { ENTITIES } from '$lib/messages/entities';
import { PATTERNS } from '$lib/messages/patterns';
import { session } from '$lib/session.svelte';
import { givenReads, type RecordsSource } from './reads';
import ViewTree from './ViewTree.svelte';
import { warmViews } from './registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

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

	const drawn = async (perms: string[], src: Partial<RecordsSource> = {}, type = 'shop_request', props = {}) => {
		session.perms = perms;
		const n = { ...node, props, bind: { from: 'entities.row', where: { type, key: 'r1' } } };
		const { container } = render(ViewTree, { props: { root: { id: '', type: 'view', children: [n] }, reads: givenReads({ records: { ...source, ...src } }) } });
		await vi.waitFor(() => expect(container.textContent).toContain('نام'));
		const has = (name: string) => within(container).queryByRole('button', { name }) !== null;
		return { save: has(PATTERNS.save), del: has(PATTERNS.delete), history: within(container).queryByRole('region') !== null };
	};

	it('has no delete for an order without the right of its own to delete', async () => {
		vi.mocked(entities.revisions).mockResolvedValue([]);
		expect((await drawn(['shop_order:read', 'shop_order:write'], {}, 'shop_order')).del).toBe(false);
		document.body.innerHTML = '';
		expect((await drawn(['shop_order:read', 'shop_order:write', 'shop_order:delete'], {}, 'shop_order')).del).toBe(true);
	});

	it('shows only text where the record’s own module may only be read', async () => {
		expect(await drawn([], { locked: true })).toEqual({ save: false, del: false, history: false });
	});

	it('never deletes a record the document keeps', async () => {
		vi.mocked(entities.revisions).mockResolvedValue([]);
		expect(await drawn([], {}, 'shop_settings', { keep: true })).toMatchObject({ save: true, del: false });
	});

	it('restores an old version into the form, unsaved', async () => {
		vi.mocked(entities.revisions).mockResolvedValue([{ version: 1, at: '2026-12-07T08:30:00Z', actor: 'u', event: 'created', data: { name: 'پیشین' } }] as never);
		const { container } = draw();
		await fireEvent.click(await within(container).findByRole('button', { name: ENTITIES.restore }));
		await vi.waitFor(() => expect(within(container).getByLabelText('نام', { exact: false })).toHaveValue('پیشین'));
		expect(entities.updateEntity).not.toHaveBeenCalled();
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
