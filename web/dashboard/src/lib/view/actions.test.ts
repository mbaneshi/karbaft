import { fireEvent, render, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { ViewNode } from '$lib/api/views';
import { readOnlyContext } from '$lib/readOnly';
import { session } from '$lib/session.svelte';
import ViewTree from './ViewTree.svelte';
import { givenReads, type RecordsSource } from './reads';

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', async (original) => ({ ...(await original<object>()), goto }));

const action = { id: 'new', type: 'view-action', props: { label: 'دستهٔ تازه', href: '/shop/categories/new', may: 'shop_category:write' } };
const root: ViewNode = { id: '', type: 'view', children: [{ id: 'head', type: 'view-head', props: { title: 'دسته‌ها' }, children: [action] }] };
const draw = (readOnly = false) =>
	render(ViewTree, { props: { root, reads: givenReads({}) }, context: readOnly ? readOnlyContext() : undefined });

afterEach(() => {
	session.perms = [];
	goto.mockClear();
	document.body.innerHTML = '';
});

globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

describe('view-head and view-action', () => {
	it('draws the only h1 and a button that goes to a page of the dashboard', async () => {
		const { container } = draw();
		expect(within(container).getByRole('heading', { level: 1 }).textContent).toBe('دسته‌ها');
		await fireEvent.click(within(container).getByRole('button', { name: 'دستهٔ تازه' }));
		expect(goto).toHaveBeenCalledWith(expect.stringMatching(/\/shop\/categories\/new$/));
	});

	it('offers a write neither without the right nor on a screen only read', () => {
		session.perms = ['shop_category:read'];
		expect(within(draw().container).queryByRole('button', { name: 'دستهٔ تازه' })).toBeNull();
		session.perms = [];
		expect(within(draw(true).container).queryByRole('button', { name: 'دستهٔ تازه' })).toBeNull();
	});

	it('puts a table’s action on each row, with the row’s id', async () => {
		const source = {
			entity: { columns: [{ key: 'name', label: 'نام', kind: 'text', sortable: false, filterable: false }] },
			load: async () => ({ rows: [{ key: 'c 1', version: 1, cells: { name: { state: 'value', value: 'قاب' } } }], next: null })
		} as unknown as RecordsSource;
		const edit = { id: 'edit', type: 'view-action', props: { label: 'ویرایش {name}', href: '/shop/categories/{{item.id}}', icon: 'pencil' } };
		const table: ViewNode = { id: 'rows', type: 'data-table', props: { label: 'دسته‌ها', tools: false }, bind: { from: 'x.y' }, children: [edit] };
		const { container } = render(ViewTree, { props: { root: { id: '', type: 'view', children: [table] }, reads: givenReads({ records: source }) } });
		await fireEvent.click(await within(container).findByRole('button', { name: 'ویرایش قاب' }));
		expect(goto).toHaveBeenCalledWith(expect.stringMatching(/\/shop\/categories\/c%201$/));
	});

	it('says the empty list’s own words and offers its first button', async () => {
		const source = { entity: { columns: [] }, load: async () => ({ rows: [], next: null }) } as unknown as RecordsSource;
		const first = { id: 'first', type: 'view-action', props: { label: 'اولین دسته', href: '/shop/categories/new', may: 'shop_category:write' } };
		const table: ViewNode = { id: 'rows', type: 'data-table', props: { label: 'دسته‌ها', emptyTitle: 'دسته‌ای ندارید' }, bind: { from: 'x.y' }, children: [first] };
		const { container } = render(ViewTree, { props: { root: { id: '', type: 'view', children: [table] }, reads: givenReads({ records: source }) } });
		await fireEvent.click(await within(container).findByRole('button', { name: 'اولین دسته' }));
		expect(within(container).getByText('دسته‌ای ندارید')).toBeTruthy();
		expect(goto).toHaveBeenCalledWith(expect.stringMatching(/\/shop\/categories\/new$/));
	});

	it('a read whose module is off says so as a state, not as a failure', async () => {
		const reads = { ...givenReads({}), records: () => Promise.reject(Object.assign(new Error('این بخش فعال نیست.'), { off: true })) };
		const table: ViewNode = { id: 'rows', type: 'data-table', props: { label: 'دسته‌ها' }, bind: { from: 'x.y' } };
		const { container } = render(ViewTree, { props: { root: { id: '', type: 'view', children: [table] }, reads } });
		await within(container).findByText('این بخش فعال نیست.');
		expect(within(container).queryByRole('alert')).toBeNull();
		expect(within(container).queryByRole('button')).toBeNull();
	});
});
