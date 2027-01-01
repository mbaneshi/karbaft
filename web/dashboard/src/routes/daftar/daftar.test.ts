import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeAll, afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const state = vi.hoisted(() => ({ params: { table: 'note' } as Record<string, string>, url: new URL('http://x/admin/daftar/t/note') }));
vi.mock('$app/state', () => ({ page: state }));
vi.mock('$app/paths', () => ({ base: '' }));
vi.mock('$lib/api/auth', async (orig) => ({ ...(await orig<typeof import('$lib/api/auth')>()), me: vi.fn() }));
vi.mock('$lib/api/modules', async (orig) => ({ ...(await orig<typeof import('$lib/api/modules')>()), modules: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => ({ ...(await orig<typeof import('$lib/api/entities')>()), getEntity: vi.fn() }));
vi.mock('$lib/api/commands', async (orig) => ({ ...(await orig<typeof import('$lib/api/commands')>()), runCommand: vi.fn() }));
vi.mock('$lib/api/daftar', async (orig) => ({
	...(await orig<typeof import('$lib/api/daftar')>()),
	catalogue: vi.fn(),
	browse: vi.fn(),
	getRow: vi.fn(),
	rowHistory: vi.fn(),
	reveal: vi.fn(),
	exportCsv: vi.fn(),
	runQuery: vi.fn()
}));
// The daftar pages are switched on in the code. Here the switch follows the
// browser's own only, so both drawings can still be drawn and compared.
vi.mock('$lib/screens/switch', async (orig) => {
	const real = await orig<typeof import('$lib/screens/switch')>();
	return { ...real, useTree: () => real.localTree() };
});
// The real module, with `fill` watched: a reset puts a mock back to the function it was made with.
vi.mock('$lib/screens', async (orig) => {
	const real = await orig<typeof import('$lib/screens')>();
	return { ...real, fill: vi.fn(real.fill) };
});

import { Problem } from '$lib/api';
import * as auth from '$lib/api/auth';
import * as commands from '$lib/api/commands';
import * as daftar from '$lib/api/daftar';
import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import { problemMessage } from '$lib/messages';
import { DAFTAR, PROBLEMS, TABLES } from '$lib/messages/daftar';
import { PATTERNS } from '$lib/messages/patterns';
import { fill, SCREENS, TREE_KEY } from '$lib/screens';
import { drawing, settle } from '$lib/testing/drawing';
import type { ModuleInfo } from '$lib/types';
import ListPage from './+page.svelte';
import QueryPage from './query/+page.svelte';
import TablePage from './t/[table]/+page.svelte';
import { describeRecord } from './describe';
import { warmViews } from '$lib/view/registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

const col = (name: string, over: Partial<daftar.Column> = {}): daftar.Column => ({
	name,
	label: null,
	sql_type: 'TEXT',
	kind: 'text',
	nullable: true,
	primary_key: false,
	mask: 'visible',
	sortable: true,
	foreign_key: null,
	...over
});

const NOTE: daftar.Table = {
	name: 'note',
	label: 'یادداشت‌ها',
	class: 'entity',
	entity_type: 'note',
	editable: true,
	owner_screen: null,
	rows: 1,
	columns: [
		col('id', { primary_key: true }),
		col('version', { kind: 'integer' }),
		col('data.title', { label: 'عنوان', sql_type: 'JSON' }),
		col('data.phone', { label: 'تلفن', sql_type: 'JSON', mask: 'masked', sortable: false })
	]
};
const USERS: daftar.Table = {
	name: 'users',
	label: null,
	class: 'personal',
	entity_type: null,
	editable: false,
	owner_screen: '/account',
	rows: 2,
	columns: [col('id', { primary_key: true }), col('username', { mask: 'masked', sortable: false }), col('password_hash', { mask: 'hidden', sortable: false })]
};
const EVENTS: daftar.Table = { name: 'event_log', label: null, class: 'infrastructure', entity_type: null, editable: false, owner_screen: null, rows: 40, columns: [col('seq', { kind: 'integer', primary_key: true })] };

const ROW: daftar.Row = {
	key: 'n1',
	version: 2,
	cells: {
		id: { state: 'value', value: 'n1' },
		version: { state: 'value', value: 2 },
		'data.title': { state: 'value', value: 'سلام' },
		'data.phone': { state: 'masked' }
	}
};
const MODULES: ModuleInfo[] = [
	{
		id: 'notes',
		version: '1',
		label: 'یادداشت',
		enabled: true,
		reason: null,
		settings: [],
		entities: [
			{
				kind: 'record',
				type: 'note',
				version: 1,
				label: 'یادداشت',
				hint: '',
				description: '',
				label_plural: 'یادداشت‌ها',
				title_field: 'title',
				schema: { type: 'object', required: ['title'], properties: { title: { type: 'string', 'x-label': 'عنوان' }, phone: { type: 'string', 'x-label': 'تلفن' } } }
			}
		]
	}
];

function signedIn(perms: string[]) {
	vi.mocked(auth.me).mockResolvedValue({ sub: 'u1', username: 'admin', perms });
}

beforeEach(() => {
	vi.resetAllMocks();
	state.params = { table: 'note' };
	state.url = new URL('http://x/admin/daftar/t/note');
	vi.mocked(daftar.catalogue).mockResolvedValue({ tables: [NOTE, USERS, EVENTS] });
	vi.mocked(daftar.browse).mockResolvedValue({ columns: NOTE.columns.map((c) => c.name), rows: [ROW], next: null });
	vi.mocked(daftar.getRow).mockResolvedValue(ROW);
	vi.mocked(daftar.rowHistory).mockResolvedValue({ items: [] });
	vi.mocked(mods.modules).mockResolvedValue(MODULES);
});

async function openRow(label: string) {
	const g = await screen.findByRole('grid', { name: label });
	const cell = await within(g).findByRole('gridcell', { name: 'سلام' });
	cell.focus();
	await fireEvent.keyDown(cell, { key: 'Enter' });
	return screen.findByRole('dialog');
}

describe('Daftar problem messages', () => {
	it('has Persian copy for every Daftar problem code, merged into problemMessage', () => {
		for (const code of ['data.table_not_found', 'data.row_not_found', 'data.forbidden', 'data.query_rejected', 'data.query_join', 'data.query_timeout', 'data.query_failed']) {
			expect(PROBLEMS[code], code).toMatch(/[؀-ۿ]/);
			expect(problemMessage(new Problem({ status: 400, title: '', detail: '', code }))).toBe(PROBLEMS[code]);
		}
	});
});

describe.each([
	['the page', false],
	['its document', true]
])('Daftar table list: %s', (_, tree) => {
	beforeEach(() => (tree ? localStorage.setItem(TREE_KEY, '1') : localStorage.removeItem(TREE_KEY)));
	afterEach(() => localStorage.removeItem(TREE_KEY));

	it('has exactly one main heading', async () => {
		signedIn(['data:query']);
		render(ListPage);
		await screen.findByRole('link', { name: DAFTAR.query.title });
		expect(document.querySelectorAll('h1')).toHaveLength(1);
	});

	it('lists business data first; system tables sit closed under technical details; search filters both', async () => {
		signedIn(['note:read']);
		const { container } = render(ListPage);
		const business = await screen.findByRole('region', { name: DAFTAR.business });
		expect(within(business).getByRole('link', { name: 'یادداشت‌ها' })).toHaveAttribute('href', '/daftar/t/note');
		// No raw table name next to business data.
		expect(within(business).queryByText('note')).not.toBeInTheDocument();
		const technical = container.querySelector('details.technical') as HTMLDetailsElement;
		expect(technical.open).toBe(false);
		expect(technical).toHaveTextContent(DAFTAR.technical);
		expect(technical).toHaveTextContent('users');
		expect(technical).toHaveTextContent('event_log');
		expect(screen.queryByRole('link', { name: DAFTAR.query.title })).not.toBeInTheDocument();
		// A search that only finds system tables opens the technical list.
		await fireEvent.input(screen.getByLabelText(DAFTAR.findTable), { target: { value: 'event' } });
		await waitFor(() => expect(technical.open).toBe(true));
		expect(within(business).queryByRole('link')).not.toBeInTheDocument();
		expect(technical).not.toHaveTextContent('users');
	});

	it('engine tables get a Persian title and description; the name shows only in the technical list, LTR-isolated, underscore first', async () => {
		signedIn(['*:*']);
		vi.mocked(daftar.catalogue).mockResolvedValue({
			tables: [
				{ ...NOTE },
				{ ...NOTE, name: '_sqlx_migrations', label: null, class: 'infrastructure', entity_type: null, editable: false },
				{ ...NOTE, name: 'mystery_table', label: null, class: 'infrastructure', entity_type: null, editable: false }
			]
		});
		const { container } = render(ListPage);
		const card = await screen.findByRole('link', { name: TABLES._sqlx_migrations.title });
		expect(card).toHaveAttribute('href', '/daftar/t/_sqlx_migrations');
		expect(card.closest('details')).not.toBeNull();
		expect(container.querySelector('[data-table="_sqlx_migrations"]')).toHaveTextContent(TABLES._sqlx_migrations.text);
		const label = container.querySelector('[data-table="_sqlx_migrations"] .name bdi[dir="ltr"]')!;
		expect(label.textContent).toBe('_sqlx_migrations');
		expect(label.textContent!.startsWith('_')).toBe(true);
		// An unknown table: its name is the title, still isolated left-to-right.
		const unknown = container.querySelector('[data-table="mystery_table"] .title bdi[dir="ltr"]')!;
		expect(unknown.textContent).toBe('mystery_table');
	});

	it('shows the query box link to an owner', async () => {
		signedIn(['*:*']);
		render(ListPage);
		expect(await screen.findByRole('link', { name: DAFTAR.query.title })).toHaveAttribute('href', '/daftar/query');
	});
});

/** Both drawings of the screen: the route's own markup, and its screen document through the tree. */
describe.each([
	['as today', false],
	['from its document', true]
])('Daftar table screen, %s', (_, tree) => {
	beforeEach(() => (tree ? localStorage.setItem(TREE_KEY, '1') : localStorage.removeItem(TREE_KEY)));
	afterEach(() => localStorage.removeItem(TREE_KEY));

	it('is drawn by the route or by its document, as the switch says', async () => {
		signedIn(['*:*']);
		render(TablePage);
		await screen.findByRole('grid', { name: 'یادداشت‌ها' });
		expect(vi.mocked(fill).mock.calls.length > 0).toBe(tree);
	});

	it('browses with search through the API; no reveal, export or edit without the permissions', async () => {
		signedIn(['note:read']);
		vi.mocked(daftar.catalogue).mockResolvedValue({ tables: [{ ...NOTE, editable: false }, USERS] });
		render(TablePage);
		await screen.findByRole('grid', { name: 'یادداشت‌ها' });
		expect(daftar.browse).toHaveBeenCalledWith('note', expect.objectContaining({ limit: 25 }));
		expect(screen.queryByRole('button', { name: DAFTAR.export })).not.toBeInTheDocument();
		expect(screen.queryByRole('button', { name: PATTERNS.create('یادداشت') })).not.toBeInTheDocument();
		await fireEvent.input(screen.getByLabelText(PATTERNS.search), { target: { value: 'سلام' } });
		await waitFor(() => expect(daftar.browse).toHaveBeenLastCalledWith('note', expect.objectContaining({ q: 'سلام' })), { timeout: 1500 });
		const dialog = await openRow('یادداشت‌ها');
		await waitFor(() => expect(daftar.getRow).toHaveBeenCalledWith('note', 'n1'));
		expect(daftar.rowHistory).toHaveBeenCalledWith('note', 'n1');
		expect(within(dialog).queryByRole('button', { name: PATTERNS.edit })).not.toBeInTheDocument();
		expect(within(dialog).queryByRole('button', { name: 'نمایش تلفن' })).not.toBeInTheDocument();
	});

	it('reveals through the audited API and exports what the list shows', async () => {
		signedIn(['*:*']);
		vi.mocked(daftar.reveal).mockResolvedValue({ value: '09120000000' });
		vi.mocked(daftar.exportCsv).mockResolvedValue(new Blob(['a,b']));
		URL.createObjectURL = vi.fn(() => 'blob:x');
		URL.revokeObjectURL = vi.fn();
		render(TablePage);
		const dialog = await openRow('یادداشت‌ها');
		await fireEvent.click(await within(dialog).findByRole('button', { name: 'نمایش تلفن' }));
		await waitFor(() => expect(dialog).toHaveTextContent('09120000000'));
		expect(daftar.reveal).toHaveBeenCalledWith({ table: 'note', key: 'n1', column: 'data.phone' });
		await fireEvent.keyDown(dialog, { key: 'Escape' });
		await fireEvent.click(await screen.findByRole('button', { name: DAFTAR.export }));
		await waitFor(() =>
			expect(daftar.exportCsv).toHaveBeenCalledWith({ table: 'note', columns: ['id', 'version', 'data.title', 'data.phone'], filters: [], q: undefined })
		);
	});

	it('edits an editable entity through its update command, with server field errors in place', async () => {
		signedIn(['*:*']);
		vi.mocked(entities.getEntity).mockResolvedValue({ id: 'n1', version: 2, data: { title: 'سلام', phone: '0912' } });
		vi.mocked(commands.runCommand)
			.mockRejectedValueOnce(new Problem({ status: 422, title: 'x', detail: '', code: 'validation.failed', error_codes: { '/data/title': 'maxLength' } }))
			.mockResolvedValueOnce({ version: 3 });
		render(TablePage);
		const dialog = await openRow('یادداشت‌ها');
		await fireEvent.click(await within(dialog).findByRole('button', { name: PATTERNS.edit }));
		const title = await within(dialog).findByLabelText('عنوان');
		await fireEvent.input(title, { target: { value: 'سلام دنیا' } });
		await fireEvent.click(within(dialog).getByRole('button', { name: PATTERNS.save }));
		await waitFor(() => expect(within(dialog).getByText('بلندتر از حد مجاز است.')).toBeInTheDocument());
		expect(commands.runCommand).toHaveBeenCalledWith('note.update', { id: 'n1', version: 2, data: { title: 'سلام دنیا', phone: '0912' } });
		await fireEvent.input(title, { target: { value: 'درود' } });
		await fireEvent.click(within(dialog).getByRole('button', { name: PATTERNS.save }));
		await waitFor(() => expect(within(dialog).getByRole('status')).toHaveTextContent(PATTERNS.saved));
	});

	it('links a read-only table to the screen that owns it, and opens a related row by key', async () => {
		signedIn(['*:*']);
		state.params = { table: 'users' };
		state.url = new URL('http://x/admin/daftar/t/users?by=id&v=u7');
		vi.mocked(daftar.getRow).mockResolvedValue({ key: 'u7', version: null, cells: { id: { state: 'value', value: 'u7' }, username: { state: 'masked' } } });
		render(TablePage);
		expect(await screen.findByRole('link', { name: DAFTAR.ownerScreen })).toHaveAttribute('href', '/account');
		await waitFor(() => expect(daftar.getRow).toHaveBeenCalledWith('users', 'u7'));
		expect(await screen.findByRole('dialog')).toHaveTextContent('u7');
	});

	it('says so when the table does not exist', async () => {
		signedIn(['*:*']);
		state.params = { table: 'nope' };
		render(TablePage);
		expect(await screen.findByText(DAFTAR.tableNotFound)).toBeInTheDocument();
	});

	it('a link to a column that is not the key filters the list', async () => {
		signedIn(['*:*']);
		state.url = new URL('http://x/admin/daftar/t/note?by=data.title&v=سلام');
		render(TablePage);
		await screen.findByRole('grid', { name: 'یادداشت‌ها' });
		const filters = JSON.stringify([{ column: 'data.title', op: 'eq', value: 'سلام' }]);
		await waitFor(() => expect(daftar.browse).toHaveBeenLastCalledWith('note', expect.objectContaining({ filters })));
		// every request carried the filter: the list never showed the unfiltered rows
		for (const [, q] of vi.mocked(daftar.browse).mock.calls) expect(q?.filters).toBe(filters);
		expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
	});
});

describe('Daftar table screen from its document', () => {
	afterEach(() => localStorage.removeItem(TREE_KEY));

	/** Renders the screen with the switch off or on and waits for its row. */
	async function drawn(tree: boolean, label = 'یادداشت‌ها') {
		if (tree) localStorage.setItem(TREE_KEY, '1');
		else localStorage.removeItem(TREE_KEY);
		const view = render(TablePage);
		const g = await screen.findByRole('grid', { name: label });
		await waitFor(() => expect(within(g).getAllByRole('row').length).toBeGreaterThan(1));
		await settle();
		return view;
	}

	it('the document draws the same screen as the route', async () => {
		const cases: [string, () => void][] = [
			['an owner on an editable table', () => signedIn(['*:*'])],
			[
				'a reader on a read-only table',
				() => {
					signedIn(['note:read']);
					vi.mocked(daftar.catalogue).mockResolvedValue({ tables: [{ ...NOTE, editable: false }, USERS] });
				}
			],
			[
				'a link that filters the list',
				() => {
					signedIn(['*:*']);
					state.url = new URL('http://x/admin/daftar/t/note?by=data.title&v=سلام');
				}
			]
		];
		for (const [name, arrange] of cases) {
			arrange();
			const today = await drawn(false);
			const want = drawing(today.container);
			today.unmount();
			expect(fill, name).not.toHaveBeenCalled();

			const fromTree = await drawn(true);
			expect(drawing(fromTree.container), name).toBe(want);
			expect(fill, name).toHaveBeenCalled();
			fromTree.unmount();
			vi.mocked(fill).mockClear();
		}
	});

	it('what the two drawings hold: the header, the table facts, the toolbar and the grid', async () => {
		signedIn(['*:*']);
		for (const tree of [false, true]) {
			const view = await drawn(tree);
			expect(screen.getByRole('heading', { level: 1, name: 'یادداشت‌ها' }), `${tree}`).toBeInTheDocument();
			expect(screen.getByRole('link', { name: DAFTAR.back }), `${tree}`).toBeInTheDocument();
			expect(view.container.querySelector('p.meta'), `${tree}`).toHaveTextContent(DAFTAR.editable);
			expect(screen.getByRole('button', { name: DAFTAR.export }), `${tree}`).toBeInTheDocument();
			expect(screen.getByRole('button', { name: PATTERNS.create('یادداشت') }), `${tree}`).toBeInTheDocument();
			expect(screen.getByRole('searchbox', { name: PATTERNS.search }), `${tree}`).toHaveAttribute('id', 'daftar-search');
			view.unmount();
		}
	});

	it('with the switch on the route fills its document with the table and the row to open', async () => {
		signedIn(['*:*']);
		state.params = { table: 'users' };
		state.url = new URL('http://x/admin/daftar/t/users?by=id&v=u7');
		vi.mocked(daftar.getRow).mockResolvedValue({ key: 'u7', version: null, cells: { id: { state: 'value', value: 'u7' }, username: { state: 'masked' } } });

		const off = render(TablePage);
		expect(await screen.findByRole('dialog')).toHaveTextContent('u7');
		expect(fill).not.toHaveBeenCalled();
		off.unmount();

		localStorage.setItem(TREE_KEY, '1');
		render(TablePage);
		expect(await screen.findByRole('dialog')).toHaveTextContent('u7');
		expect(fill).toHaveBeenLastCalledWith(SCREENS['daftar-table'], { table: 'users', open: 'u7' });
		expect(daftar.getRow).toHaveBeenLastCalledWith('users', 'u7');
	});
});

describe.each([
	['the page', false],
	['its document', true]
])('Daftar query box: %s', (_, tree) => {
	beforeEach(() => (tree ? localStorage.setItem(TREE_KEY, '1') : localStorage.removeItem(TREE_KEY)));
	afterEach(() => localStorage.removeItem(TREE_KEY));

	it('has one without the right too', async () => {
		signedIn([]);
		render(QueryPage);
		await screen.findByRole('heading', { level: 1 });
		expect(document.querySelectorAll('h1')).toHaveLength(1);
	});

	it('has exactly one main heading', async () => {
		signedIn(['data:query']);
		render(QueryPage);
		await screen.findByRole('heading', { level: 1 });
		expect(document.querySelectorAll('h1')).toHaveLength(1);
	});

	it('is absent without data:query', async () => {
		signedIn(['note:read', 'data:reveal']);
		render(QueryPage);
		expect(await screen.findByText(DAFTAR.forbiddenText)).toBeInTheDocument();
		expect(screen.queryByLabelText(DAFTAR.query.sql)).not.toBeInTheDocument();
	});

	it('runs a query and shows rows, truncation and the event number', async () => {
		signedIn(['*:*']);
		vi.mocked(daftar.runQuery).mockResolvedValue({ columns: ['id', 'n'], rows: [['a', 1], ['b', 2]], truncated: true, elapsed_ms: 12, event_seq: 4321 });
		render(QueryPage);
		const box = await screen.findByLabelText(DAFTAR.query.sql);
		await fireEvent.input(box, { target: { value: 'SELECT id, n FROM t' } });
		await fireEvent.keyDown(box, { key: 'Enter', ctrlKey: true });
		expect(daftar.runQuery).toHaveBeenCalledWith('SELECT id, n FROM t');
		expect(await screen.findByTestId('event')).toHaveTextContent(DAFTAR.query.event(4321));
		expect(screen.getByTestId('summary')).toHaveTextContent(DAFTAR.query.summary(2, 12));
		expect(screen.getByText(DAFTAR.query.truncated)).toBeInTheDocument();
		const g = await screen.findByRole('grid', { name: DAFTAR.query.results });
		await waitFor(() => expect(within(g).getAllByRole('row')).toHaveLength(3));
	});

	it('shows the Persian message for a rejected or timed-out query', async () => {
		signedIn(['*:*']);
		vi.mocked(daftar.runQuery)
			.mockRejectedValueOnce(new Problem({ status: 422, title: 'x', detail: '', code: 'data.query_rejected' }))
			.mockRejectedValueOnce(new Problem({ status: 422, title: 'x', detail: '', code: 'data.query_timeout' }));
		render(QueryPage);
		const box = await screen.findByLabelText(DAFTAR.query.sql);
		await fireEvent.input(box, { target: { value: 'DELETE FROM t' } });
		await fireEvent.click(screen.getByRole('button', { name: DAFTAR.query.run }));
		expect(await screen.findByText(PROBLEMS['data.query_rejected'])).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: DAFTAR.query.run }));
		expect(await screen.findByText(PROBLEMS['data.query_timeout'])).toBeInTheDocument();
	});
});

describe('describeRecord (U9)', () => {
	it('describeRecord takes the schema of the Definition', () => {
		const def = MODULES[0].entities[0];
		const d = describeRecord(def, NOTE);
		expect(d.schema).toBe(def.schema);
		expect(d.labelPlural).toBe(def.label_plural);
		expect(d.titleColumn).toBe('data.title');
		expect(d.commands).toEqual({ create: 'note.create', update: 'note.update', delete: 'note.delete' });
		expect(d.fields).toBeUndefined();
		expect(d.columns.map((c) => c.key)).toEqual(NOTE.columns.map((c) => c.name));
	});

	it('describeRecord of a table without a record offers no command', () => {
		const d = describeRecord(undefined, EVENTS);
		expect(d.commands).toEqual({});
		expect(d.fields).toBeUndefined();
		expect(d.schema.properties).toEqual({ seq: { type: 'number', 'x-label': 'seq' } });
		const u = describeRecord(undefined, USERS);
		expect(Object.values(u.schema.properties ?? {}).map((p) => p.type)).toEqual(['string', 'string', 'string']);
	});
});
