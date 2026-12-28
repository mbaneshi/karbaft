import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { Problem } from '$lib/api/core';
import { Frame, frameActionContext } from '$lib/frameAction.svelte';
import { KIT_DATA } from '$lib/messages/kit-data';
import { PATTERNS } from '$lib/messages/patterns';
import EntityForm from './EntityForm.svelte';
import ListDetail from './ListDetail.svelte';
import ListActionsProbe from '$lib/testing/ListActionsProbe.svelte';
import { business, CASE_ENTITY, SALES_ENTITY } from './fixtures';
import { page } from './local';

const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto }));
vi.mock('$app/paths', () => ({ base: '/admin' }));

import type { Row } from '$lib/api/daftar';

const seedSales = Array.from({ length: 7 }, (_, i) => ({ number: String(1001 + i), customer: 'مریم احمدی', amount: 1_000_000 * (i + 1), status: 'ثبت‌شده' }));
const seedCases = Array.from({ length: 7 }, (_, i) => ({ number: String(2001 + i), client: 'علی رضایی', hearing: '2026-12-20', status: 'باز' }));

const grid = (name: string) => screen.findByRole('grid', { name });

async function openFirst(name: string) {
	const g = await grid(name);
	await waitFor(() => expect(within(g).getAllByRole('row').length).toBeGreaterThan(1));
	const firstCell = within(g).getAllByRole('gridcell')[0];
	firstCell.focus();
	await fireEvent.keyDown(firstCell, { key: 'Enter' });
	return screen.findByRole('dialog');
}

describe('local paging', () => {
	const rows: Row[] = Array.from({ length: 5 }, (_, i) => ({
		key: String(i),
		version: 1,
		cells: { n: { state: 'value', value: i }, t: { state: 'value', value: `ردیف ${i}` }, m: { state: 'masked' } }
	}));
	it('pages with an opaque offset, sorts, filters and searches (never inside masked cells)', () => {
		const q = { limit: 2, filters: [], columns: [] };
		const p1 = page(rows, q);
		expect(p1.rows.map((r) => r.key)).toEqual(['0', '1']);
		expect(page(rows, { ...q, after: p1.next! }).rows.map((r) => r.key)).toEqual(['2', '3']);
		expect(page(rows, { ...q, sort: 'n', desc: true }).rows.map((r) => r.key)).toEqual(['4', '3']);
		expect(page(rows, { ...q, filters: [{ column: 'n', op: 'gte', value: 3 }] }).rows.map((r) => r.key)).toEqual(['3', '4']);
		expect(page(rows, q, '۲').rows.map((r) => r.key)).toEqual(['2']);
		expect(page(rows, { ...q, columns: ['n'] }).rows[0].cells).toEqual({ n: { state: 'value', value: 0 } });
	});
});

describe('list → detail, one pattern for two businesses', () => {
	for (const [entity, seed, firstNumber] of [
		[SALES_ENTITY, seedSales, '1001'],
		[CASE_ENTITY, seedCases, '2001']
	] as const) {
		it(`${entity.labelPlural}: pages, opens a row, shows history and reveals on request`, async () => {
			const b = business(entity, [...seed], 5);
			const reveal = vi.fn(b.reveal);
			render(ListDetail, { ...b, reveal });
			const g = await grid(entity.labelPlural);
			await waitFor(() => expect(within(g).getAllByRole('row')).toHaveLength(6));
			await fireEvent.click(screen.getByRole('button', { name: 'صفحهٔ بعد' }));
			await waitFor(() => expect(within(g).getAllByRole('row')).toHaveLength(3));
			await fireEvent.click(screen.getByRole('button', { name: 'صفحهٔ قبل' }));
			const dialog = await openFirst(entity.labelPlural);
			expect(dialog).toHaveTextContent(firstNumber);
			await waitFor(() => expect(within(dialog).getByRole('list', { name: PATTERNS.history })).toBeInTheDocument());
			// the masked field shows no value until revealed
			const masked = entity.columns.find((c) => c.mask === 'masked')!;
			expect(dialog).not.toHaveTextContent(String(seed[0][masked.key as keyof (typeof seed)[0]]));
			await fireEvent.click(within(dialog).getByRole('button', { name: `نمایش ${masked.label}` }));
			await waitFor(() => expect(dialog).toHaveTextContent(String(seed[0][masked.key as keyof (typeof seed)[0]])));
			expect(reveal).toHaveBeenCalledTimes(1);
		});

		it(`${entity.labelPlural}: edit announces the server's field error in place, then saves`, async () => {
			const b = business(entity, [...seed], 5);
			const run = vi.fn(b.run);
			render(ListDetail, { ...b, run });
			const dialog = await openFirst(entity.labelPlural);
			await fireEvent.click(await within(dialog).findByRole('button', { name: PATTERNS.edit }));
			const number = await within(dialog).findByLabelText(entity.fields![0].label, { exact: false });
			await fireEvent.input(number, { target: { value: '' } });
			await fireEvent.click(within(dialog).getByRole('button', { name: PATTERNS.save }));
			await waitFor(() => expect(within(dialog).getAllByRole('alert').map((a) => a.textContent?.trim())).toContain(PATTERNS.fixErrors));
			expect(within(dialog).getByText('این خانه لازم است.')).toBeInTheDocument();
			await waitFor(() => expect(number).toHaveFocus());
			expect(run).toHaveBeenLastCalledWith(entity.commands.update, expect.objectContaining({ id: '1', version: 1 }));
			await fireEvent.input(number, { target: { value: '9999' } });
			await fireEvent.click(within(dialog).getByRole('button', { name: PATTERNS.save }));
			await waitFor(() => expect(within(dialog).getByRole('status')).toHaveTextContent(PATTERNS.saved));
			expect(dialog).toHaveTextContent('9999');
			// the masked field went back unchanged: the form carried the full data
			const sent = run.mock.lastCall![1] as { data: Record<string, unknown> };
			const masked = entity.columns.find((c) => c.mask === 'masked')!.key;
			expect(sent.data[masked]).toBe(seed[0][masked as keyof (typeof seed)[0]]);
		});
	}

	it('after a save and Escape the focus is on the row, though the list was drawn anew', async () => {
		const b = business(SALES_ENTITY, [...seedSales], 5);
		render(ListDetail, { ...b });
		const g = await grid(SALES_ENTITY.labelPlural);
		await waitFor(() => expect(within(g).getAllByRole('row')).toHaveLength(6));
		// The second row, from its third column.
		const cell = within(within(g).getAllByRole('row')[2]).getAllByRole('gridcell')[2];
		cell.focus();
		await fireEvent.keyDown(cell, { key: 'Enter' });
		const dialog = await screen.findByRole('dialog');
		await fireEvent.click(await within(dialog).findByRole('button', { name: PATTERNS.edit }));
		await fireEvent.input(await within(dialog).findByLabelText(/^مشتری/), { target: { value: 'زهرا کریمی' } });
		await fireEvent.click(within(dialog).getByRole('button', { name: PATTERNS.save }));
		await within(dialog).findByText(PATTERNS.saved);
		await fireEvent.keyDown(document.activeElement ?? dialog, { key: 'Escape' });
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		const again = await grid(SALES_ENTITY.labelPlural);
		await waitFor(() => expect(within(again).getAllByRole('row')).toHaveLength(6));
		await waitFor(() => expect(within(within(again).getAllByRole('row')[2]).getAllByRole('gridcell')[2]).toHaveFocus());
	});

	it('offers no edit or reveal when the screen gives neither', async () => {
		const b = business(SALES_ENTITY, [...seedSales], 5);
		render(ListDetail, { entity: SALES_ENTITY, load: b.load, loadRow: b.loadRow });
		const dialog = await openFirst(SALES_ENTITY.labelPlural);
		await waitFor(() => expect(dialog).toHaveTextContent('1001'));
		expect(within(dialog).queryByRole('button', { name: PATTERNS.edit })).not.toBeInTheDocument();
		expect(within(dialog).queryByRole('button', { name: /^نمایش/ })).not.toBeInTheDocument();
		expect(within(dialog).getByText(PATTERNS.masked)).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: PATTERNS.create(SALES_ENTITY.label) })).not.toBeInTheDocument();
	});

	it('links a foreign key to the related row', async () => {
		const entity = {
			...SALES_ENTITY,
			columns: [...SALES_ENTITY.columns, { key: 'owner', label: 'مسئول', kind: 'text' as const, mask: 'visible' as const, foreignKey: { table: 'users', column: 'id' } }]
		};
		const row: Row = { key: '1', version: 1, cells: { number: { state: 'value', value: '1001' }, owner: { state: 'value', value: 'u7' } } };
		render(ListDetail, {
			entity,
			load: async () => ({ rows: [row], next: null }),
			link: (fk, v) => `/daftar/t/${fk.table}?by=${fk.column}&v=${v}`
		});
		const dialog = await openFirst(SALES_ENTITY.labelPlural);
		expect(within(dialog).getByRole('link', { name: 'رفتن به ردیف مرتبط در users' })).toHaveAttribute('href', '/daftar/t/users?by=id&v=u7');
	});

	it('the toolbar snippet receives what the list shows', async () => {
		const b = business(SALES_ENTITY, [...seedSales], 5);
		const first = render(ListActionsProbe, { ...b });
		const state = await screen.findByTestId('list-state');
		expect(state.dataset.q).toBe('');
		expect(state.dataset.filters).toBe('0');
		expect(state.dataset.visible).toBe(String(SALES_ENTITY.columns.length));
		// the search applies after a short pause; the snippet then holds the new text
		await fireEvent.input(screen.getByLabelText(PATTERNS.search), { target: { value: '1003' } });
		await waitFor(() => expect(state.dataset.q).toBe('1003'), { timeout: 1500 });
		expect(state).toHaveTextContent('1003');
		first.unmount();

		// a list that starts filtered hands its snippet that filter
		render(ListActionsProbe, { ...b, filters: [{ column: 'number', op: 'contains', value: '100' }], visible: ['number', 'status'] });
		const filtered = await screen.findByTestId('list-state');
		expect(filtered.dataset.filters).toBe('1');
		expect(filtered.dataset.visible).toBe('2');
	});
});

describe('what a screen document chooses in a list', () => {
	beforeEach(() => goto.mockClear());
	const pages = { order: '/shop/orders', 'new-order': '/shop/orders/new' };
	const heads = (g: HTMLElement) => within(g).getAllByRole('columnheader').map((h) => h.textContent?.trim());
	const labelOf = (key: string) => SALES_ENTITY.columns.find((c) => c.key === key)!.label;
	const empty = async () => ({ rows: [], next: null });

	it('shows the named columns first and in that order; the others stay in the column picker', async () => {
		render(ListDetail, { ...business(SALES_ENTITY, [...seedSales], 5), columns: ['status', 'not-there', 'number', 'status'] });
		const g = await grid(SALES_ENTITY.labelPlural);
		await waitFor(() => expect(within(g).getAllByRole('row')).toHaveLength(6));
		expect(heads(g)).toEqual([labelOf('status'), labelOf('number')]);
		await fireEvent.click(screen.getByRole('button', { name: /ستون/ }));
		const picks = screen.getAllByRole('checkbox').map((c) => [c.closest('label')!.textContent!.trim(), (c as HTMLInputElement).checked]);
		expect(picks.slice(0, 2)).toEqual([[labelOf('status'), true], [labelOf('number'), true]]);
		expect(picks).toHaveLength(SALES_ENTITY.columns.length);
		expect(picks.slice(2).every(([, on]) => on === false)).toBe(true);
	});

	it('shows every column when none of the named ones is there', async () => {
		render(ListDetail, { ...business(SALES_ENTITY, [...seedSales], 5), columns: ['gone'] });
		const g = await grid(SALES_ENTITY.labelPlural);
		await waitFor(() => expect(within(g).getAllByRole('row')).toHaveLength(6));
		expect(heads(g)).toEqual(SALES_ENTITY.columns.map((c) => c.label));
	});

	it('asks for the first sort, and for none when the column cannot be sorted', async () => {
		const b = business(SALES_ENTITY, [...seedSales], 5);
		const load = vi.fn(b.load);
		const { unmount } = render(ListDetail, { ...b, load, sort: 'number', desc: true });
		await waitFor(() => expect(load).toHaveBeenCalled());
		expect(load.mock.calls[0][0]).toMatchObject({ sort: 'number', desc: true });
		unmount();
		load.mockClear();
		render(ListDetail, { ...b, load, sort: 'gone', desc: true });
		await waitFor(() => expect(load).toHaveBeenCalled());
		expect(load.mock.calls[0][0].sort).toBeUndefined();
	});

	it('a row leads to its address: a link in the first cell, Enter and a click elsewhere in the row; no sheet', async () => {
		const b = business(SALES_ENTITY, [...seedSales], 5);
		render(ListDetail, { ...b, load: async (...a) => {
			const p = await b.load(...a);
			return { ...p, rows: p.rows.map((r, i) => (i === 0 ? { ...r, key: 'a/b ۱' } : r)) };
		}, pages, rowPage: 'order' });
		const g = await grid(SALES_ENTITY.labelPlural);
		await waitFor(() => expect(within(g).getAllByRole('row')).toHaveLength(6));
		const to = `/admin/shop/orders/${encodeURIComponent('a/b ۱')}`;
		const cells = within(within(g).getAllByRole('row')[1]).getAllByRole('gridcell');
		expect(within(cells[0]).getByRole('link')).toHaveAttribute('href', to);
		expect(within(cells[1]).queryByRole('link')).toBeNull();
		await fireEvent.click(cells[1]);
		expect(goto).toHaveBeenLastCalledWith(to);
		cells[2].focus();
		await fireEvent.keyDown(cells[2], { key: 'Enter' });
		expect(goto).toHaveBeenCalledTimes(2);
		expect(screen.queryByRole('dialog')).toBeNull();
	});

	it('the link is in the first column that shows its value, never in a masked one', async () => {
		render(ListDetail, { ...business(SALES_ENTITY, [...seedSales], 5), columns: ['customer', 'amount'], pages, rowPage: 'order' });
		const g = await grid(SALES_ENTITY.labelPlural);
		await waitFor(() => expect(within(g).getAllByRole('row')).toHaveLength(6));
		const cells = within(within(g).getAllByRole('row')[1]).getAllByRole('gridcell');
		expect(within(cells[0]).queryByRole('link')).toBeNull();
		expect(within(cells[1]).getByRole('link')).toBeInTheDocument();
	});

	it('"new" leads to its address, and is not offered without the create command', async () => {
		const b = business(SALES_ENTITY, [...seedSales], 5);
		const name = PATTERNS.create(SALES_ENTITY.label);
		const { unmount } = render(ListDetail, { ...b, pages, newPage: 'new-order' });
		await fireEvent.click(screen.getByRole('button', { name }));
		expect(goto).toHaveBeenCalledWith('/admin/shop/orders/new');
		expect(screen.queryByRole('dialog')).toBeNull();
		unmount();
		render(ListDetail, { ...b, run: undefined, load: empty, pages, newPage: 'new-order', emptyTitle: 'هنوز سفارشی نیست', emptyAction: 'ثبت سفارش' });
		await screen.findByText('هنوز سفارشی نیست');
		expect(screen.queryByRole('button', { name })).toBeNull();
		expect(screen.queryByRole('button', { name: 'ثبت سفارش' })).toBeNull();
	});

	it('a page the module does not declare leads nowhere: the row opens its sheet and "new" its form', async () => {
		for (const name of ['elsewhere', 'toString', '/shop/orders']) {
			const { unmount } = render(ListDetail, { ...business(SALES_ENTITY, [...seedSales], 5), pages, rowPage: name, newPage: name });
			const g = await grid(SALES_ENTITY.labelPlural);
			await waitFor(() => expect(within(g).getAllByRole('row')).toHaveLength(6));
			expect(within(g).queryAllByRole('link')).toEqual([]);
			await fireEvent.click(screen.getByRole('button', { name: PATTERNS.create(SALES_ENTITY.label) }));
			expect(await screen.findByRole('dialog')).toBeInTheDocument();
			expect(goto).not.toHaveBeenCalled();
			unmount();
		}
	});

	it('the words of the search box and of the empty list are the screen’s', async () => {
		render(ListDetail, { ...business(SALES_ENTITY, [], 5), load: empty, searchLabel: 'جست‌وجوی سفارش', searchHint: 'شماره یا نام مشتری', emptyTitle: 'هنوز سفارشی نیست', emptyText: 'اولین سفارش را ثبت کنید.', emptyAction: 'ثبت سفارش' });
		const box = screen.getByRole('searchbox', { name: 'جست‌وجوی سفارش' });
		expect(box).toHaveAccessibleDescription('شماره یا نام مشتری');
		expect(await screen.findByText('هنوز سفارشی نیست')).toBeInTheDocument();
		expect(screen.getByText('اولین سفارش را ثبت کنید.')).toBeInTheDocument();
		// A search that finds nothing is not an empty list.
		await fireEvent.input(box, { target: { value: 'هیچ' } });
		await fireEvent.submit(box.closest('form')!);
		await waitFor(() => expect(screen.queryByText('هنوز سفارشی نیست')).toBeNull());
		await fireEvent.input(box, { target: { value: '' } });
		await fireEvent.submit(box.closest('form')!);
		await fireEvent.click(await screen.findByRole('button', { name: 'ثبت سفارش' }));
		expect(await screen.findByRole('dialog')).toBeInTheDocument();
	});
});

describe('a list that is a page’s whole content (a layout is named)', () => {
	beforeEach(() => goto.mockClear());
	const create = PATTERNS.create(SALES_ENTITY.label);
	const none = async () => ({ rows: [], next: null });

	it('hands "new" to the header of a page that takes it, and takes it back when it goes', async () => {
		const frame = new Frame();
		const { unmount } = render(ListDetail, { props: { ...business(SALES_ENTITY, [...seedSales], 5), layout: 'table' }, context: frameActionContext(frame) });
		await waitFor(() => expect(frame.action?.label).toBe(create));
		expect(screen.queryByRole('button', { name: create })).toBeNull();
		frame.action!.run();
		expect(await screen.findByRole('dialog')).toBeInTheDocument();
		unmount();
		expect(frame.action).toBeNull();
	});

	it('hands nothing over without the create command, and keeps its own button where no header takes it', async () => {
		const frame = new Frame();
		const b = business(SALES_ENTITY, [...seedSales], 5);
		const { unmount } = render(ListDetail, { props: { ...b, run: undefined, layout: 'table' }, context: frameActionContext(frame) });
		await grid(SALES_ENTITY.labelPlural);
		expect(frame.action).toBeNull();
		unmount();
		render(ListDetail, { ...b, layout: 'table' });
		expect(screen.getByRole('button', { name: create })).toBeInTheDocument();
	});

	it('one button opens the tools and counts the filters; the editor starts anew each time', async () => {
		render(ListDetail, { ...business(SALES_ENTITY, [...seedSales], 5), layout: 'table', filters: [{ column: 'number', op: 'contains', value: '10' }] });
		await grid(SALES_ENTITY.labelPlural);
		const tools = screen.getByRole('button', { name: PATTERNS.toolsWith('۱') });
		expect(tools).toHaveAttribute('aria-expanded', 'false');
		await fireEvent.click(tools);
		expect(tools).toHaveAttribute('aria-expanded', 'true');
		const add = screen.getByRole('button', { name: KIT_DATA.addFilter });
		await fireEvent.click(add);
		await fireEvent.input(await screen.findByLabelText(KIT_DATA.filterValue), { target: { value: '1003' } });
		await fireEvent.click(add);
		await waitFor(() => expect(screen.queryByLabelText(KIT_DATA.filterValue)).toBeNull());
		await fireEvent.click(add);
		expect(await screen.findByLabelText(KIT_DATA.filterValue)).toHaveValue('');
	});

	it('when nothing matches, one button clears the search and the filters, and the search box has the focus', async () => {
		const b = business(SALES_ENTITY, [...seedSales], 5);
		render(ListDetail, { ...b, layout: 'table', filters: [{ column: 'number', op: 'eq', value: 'هیچ' }] });
		expect(await screen.findByRole('button', { name: PATTERNS.toolsWith('۱') })).toBeInTheDocument();
		await screen.findByText(PATTERNS.noMatchText);
		await fireEvent.click(screen.getByRole('button', { name: KIT_DATA.clearFilters }));
		await waitFor(async () => expect(within(await grid(SALES_ENTITY.labelPlural)).getAllByRole('row')).toHaveLength(6));
		const box = screen.getByRole('searchbox');
		expect(box).toHaveFocus();
		await fireEvent.input(box, { target: { value: 'هیچ' } });
		await fireEvent.submit(box.closest('form')!);
		await fireEvent.click(await screen.findByRole('button', { name: PATTERNS.clearSearch }));
		expect(box).toHaveValue('');
	});

	it('leaves out the system’s own columns and, in the detail, the facts with nothing in them', async () => {
		const internal = { key: 'version', label: 'version', kind: 'integer' as const, sortable: true, mask: 'visible' as const };
		const entity = { ...SALES_ENTITY, columns: [internal, ...SALES_ENTITY.columns] };
		const b = business(entity, [{ ...seedSales[0], status: '', version: 3 }], 5);
		const shows = async (props: object) => {
			const { unmount } = render(ListDetail, { ...b, ...props });
			const g = await grid(entity.labelPlural);
			await waitFor(() => expect(within(g).getAllByRole('row')).toHaveLength(2));
			const heads = within(g).getAllByRole('columnheader').map((h) => h.textContent?.trim());
			await openFirst(entity.labelPlural);
			await waitFor(() => expect(document.querySelectorAll('[data-field]').length).toBeGreaterThan(0));
			const facts = [...document.querySelectorAll<HTMLElement>('[data-field]')].map((f) => f.dataset.field);
			unmount();
			return { heads, facts };
		};
		const page = await shows({ layout: 'table' });
		expect(page.heads).not.toContain('version');
		expect(page.facts).toEqual(['number', 'customer', 'amount']);
		// The table page of the database shows everything, as before.
		const plain = await shows({});
		expect(plain.heads).toContain('version');
		expect(plain.facts).toEqual(['version', 'number', 'customer', 'amount', 'status']);
	});

	it('an empty list offers the first one, only to a person who may create', async () => {
		const b = business(SALES_ENTITY, [], 5);
		const { unmount } = render(ListDetail, { props: { ...b, load: none, layout: 'table', emptyAction: 'اولین سفارش' }, context: frameActionContext() });
		await fireEvent.click(await screen.findByRole('button', { name: 'اولین سفارش' }));
		expect(await screen.findByRole('dialog')).toBeInTheDocument();
		unmount();
		render(ListDetail, { ...b, load: none, run: undefined, layout: 'table', emptyTitle: 'هنوز سفارشی نیست', emptyAction: 'اولین سفارش' });
		await screen.findByText('هنوز سفارشی نیست');
		expect(screen.queryByRole('button', { name: 'اولین سفارش' })).toBeNull();
	});
});

describe('entity form', () => {
	it('creates through the create command and reports the new id', async () => {
		const b = business(CASE_ENTITY, []);
		const run = vi.fn(b.run);
		const onsaved = vi.fn();
		render(EntityForm, { entity: CASE_ENTITY, run, onsaved });
		await fireEvent.input(screen.getByLabelText('شمارهٔ پرونده', { exact: false }), { target: { value: '3001' } });
		await fireEvent.click(screen.getByRole('button', { name: PATTERNS.save }));
		// the hearing date is required: the server says so, under the date field
		await waitFor(() => expect(screen.getByText('این خانه لازم است.')).toBeInTheDocument());
		expect(run).toHaveBeenCalledWith('case.create', { data: { number: '3001' } });
		expect(onsaved).not.toHaveBeenCalled();
	});

	const ordered = {
		label: 'کالا',
		labelPlural: 'کالاها',
		titleColumn: 'name',
		columns: [],
		schema: {
			type: 'object' as const,
			required: ['name', 'code'],
			// As the server sends it: the keys by the alphabet, the form's own order beside them.
			properties: {
				attributes: { type: 'array', 'x-label': 'ویژگی‌ها', items: { type: 'object', properties: { key: { type: 'string', 'x-label': 'نام ویژگی' } } } },
				code: { type: 'string', 'x-label': 'کد' },
				hidden: { type: 'string', 'x-label': 'پنهان', 'x-hidden': true },
				name: { type: 'string', 'x-label': 'نام' },
				seen: { type: 'string', 'x-label': 'شمارهٔ سامانه', readOnly: true }
			},
			'x-order': ['hidden', 'seen', 'name', 'code', 'attributes']
		},
		commands: { create: 'item.create' }
	};

	it("starts in the first field a person can fill, in the form's own order", async () => {
		render(EntityForm, { entity: ordered as never, run: vi.fn(), autofocus: true });
		await waitFor(() => expect(screen.getByLabelText(/^نام/)).toHaveFocus());
	});

	it("goes to the first field with an error in the form's own order", async () => {
		const run = vi.fn(async () => {
			throw new Problem({ status: 422, title: '', detail: '', code: 'validation.failed', error_codes: { '/data/code': 'required', '/data/name': 'required' } });
		});
		render(EntityForm, { entity: ordered as never, run: run as never });
		await fireEvent.click(screen.getByRole('button', { name: PATTERNS.save }));
		await waitFor(() => expect(screen.getByLabelText(/^نام/)).toHaveFocus());
	});

	it('offers a reload after a version conflict', async () => {
		const onreload = vi.fn();
		const run = vi.fn(async () => {
			throw new Problem({ status: 409, title: 'Conflict', detail: '', code: 'entity.conflict', current_version: 3 });
		});
		render(EntityForm, { entity: SALES_ENTITY, id: '1', version: 1, value: { ...seedSales[0] }, run, onreload });
		await fireEvent.input(screen.getAllByRole('textbox')[0], { target: { value: 'تازه' } });
		await fireEvent.click(screen.getByRole('button', { name: PATTERNS.save }));
		await waitFor(() => expect(screen.getByRole('alert')).toHaveTextContent('این مورد در جای دیگری تغییر کرده'));
		await fireEvent.click(screen.getByRole('button', { name: PATTERNS.reload }));
		expect(onreload).toHaveBeenCalled();
	});

	it('Esc cancels a form nothing was typed into (#176)', async () => {
		const oncancel = vi.fn();
		render(EntityForm, { entity: CASE_ENTITY, run: business(CASE_ENTITY, []).run, oncancel });
		const outer = vi.fn();
		document.addEventListener('keydown', outer);
		await fireEvent.keyDown(screen.getByLabelText('شمارهٔ پرونده', { exact: false }), { key: 'Escape' });
		document.removeEventListener('keydown', outer);
		expect(oncancel).toHaveBeenCalledOnce();
		// a sheet around the form (Esc listener on the document) must not close as well
		expect(outer).not.toHaveBeenCalled();
	});

	it('Esc and Cancel on a changed form ask before discarding (#176)', async () => {
		const oncancel = vi.fn();
		render(EntityForm, { entity: CASE_ENTITY, run: business(CASE_ENTITY, []).run, oncancel });
		const number = screen.getByLabelText('شمارهٔ پرونده', { exact: false });
		await fireEvent.input(number, { target: { value: '3001' } });
		await fireEvent.keyDown(number, { key: 'Escape' });
		const ask = await screen.findByRole('dialog', { name: PATTERNS.discardTitle });
		expect(oncancel).not.toHaveBeenCalled();
		await fireEvent.click(within(ask).getByRole('button', { name: PATTERNS.keepEditing }));
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
		expect(number).toHaveValue('3001');
		await fireEvent.click(screen.getByRole('button', { name: PATTERNS.cancel }));
		await fireEvent.click(within(await screen.findByRole('dialog', { name: PATTERNS.discardTitle })).getByRole('button', { name: PATTERNS.discard }));
		expect(oncancel).toHaveBeenCalledOnce();
	});

	it('Esc in an open list or picker is left to it, and a form without cancel ignores Esc (#176)', async () => {
		const oncancel = vi.fn();
		render(EntityForm, { entity: CASE_ENTITY, run: business(CASE_ENTITY, []).run, oncancel });
		const number = screen.getByLabelText('شمارهٔ پرونده', { exact: false });
		number.setAttribute('aria-expanded', 'true');
		await fireEvent.keyDown(number, { key: 'Escape' });
		number.removeAttribute('aria-expanded');
		const handled = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true });
		handled.preventDefault();
		number.dispatchEvent(handled);
		expect(oncancel).not.toHaveBeenCalled();
	});

	it('uses SchemaForm for a schema description and strips the /data prefix from error pointers', async () => {
		const run = vi.fn(async () => {
			throw new Problem({ status: 422, title: 'x', detail: '', code: 'validation.failed', error_codes: { '/data/title': 'maxLength' } });
		});
		render(EntityForm, {
			entity: { label: 'یادداشت', labelPlural: 'یادداشت‌ها', columns: [], schema: { type: 'object', properties: { title: { type: 'string', 'x-label': 'عنوان' } } }, commands: { create: 'note.create' } },
			run
		});
		await fireEvent.input(screen.getByLabelText('عنوان'), { target: { value: 'x' } });
		await fireEvent.click(screen.getByRole('button', { name: PATTERNS.save }));
		await waitFor(() => expect(screen.getByText('بلندتر از حد مجاز است.')).toBeInTheDocument());
		expect(run).toHaveBeenCalledWith('note.create', { data: { title: 'x' } });
	});
});

describe('every description carries a schema (U9)', () => {
	it('a description with fields draws kit controls even with a schema', () => {
		const b = business(SALES_ENTITY, seedSales);
		const { container, unmount } = render(EntityForm, { props: { entity: SALES_ENTITY, run: b.run, idPrefix: 'u9-' } });
		expect(SALES_ENTITY.schema).toBeTruthy();
		expect(screen.getByText(PATTERNS.rial)).toBeInTheDocument();
		expect(container.querySelector('#u9-f-amount')).not.toBeNull();
		unmount();
		// Without fields, the same description draws its schema through SchemaForm: no rial control.
		render(EntityForm, { props: { entity: { ...SALES_ENTITY, fields: undefined }, run: b.run, idPrefix: 'u9s-' } });
		expect(screen.queryByText(PATTERNS.rial)).toBeNull();
		expect(screen.getByLabelText(/مبلغ/)).toBeInTheDocument();
	});

	it("the fixtures' schema names their fields in order", () => {
		const known = ['x-label', 'x-widget', 'x-hint', 'x-labels', 'x-order'];
		for (const e of [SALES_ENTITY, CASE_ENTITY]) {
			const names = e.fields!.map((f) => f.name);
			expect(Object.keys(e.schema.properties ?? {})).toEqual(names);
			expect(e.schema['x-order']).toEqual(names);
			const keys = JSON.stringify(e.schema).match(/"x-[a-z-]+"/g) ?? [];
			for (const k of keys) expect(known, k).toContain(k.slice(1, -1));
		}
	});
});
