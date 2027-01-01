import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const params = vi.hoisted(() => ({ type: 'note', id: 'new' }));
vi.mock('$app/state', () => ({ page: { params } }));
vi.mock('$app/paths', () => ({ base: '' }));
const goto = vi.hoisted(() => vi.fn());
vi.mock('$app/navigation', () => ({ goto }));
vi.mock('$lib/api/modules', async (orig) => ({
	...(await orig<typeof import('$lib/api/modules')>()),
	modules: vi.fn()
}));
vi.mock('$lib/api/site', () => ({ siteInfo: vi.fn() }));
vi.mock('$lib/api/auth', async (orig) => ({ ...(await orig<typeof import('$lib/api/auth')>()), me: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/documents', () => ({ documentHistory: vi.fn() }));
vi.mock('$lib/api/settings', async (orig) => ({ ...(await orig<typeof import('$lib/api/settings')>()), previewSite: vi.fn() }));
vi.mock('$lib/api/agent', async (orig) => ({
	...(await orig<typeof import('$lib/api/agent')>()),
	chat: vi.fn(),
	conversation: vi.fn(),
	changeset: vi.fn(),
	changesetPreview: vi.fn(),
	approveChangeset: vi.fn(),
	rejectChangeset: vi.fn()
}));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return {
		...real,
		listEntities: vi.fn(),
		getEntity: vi.fn(),
		createEntity: vi.fn(),
		updateEntity: vi.fn(),
		deleteEntity: vi.fn(),
		revisions: vi.fn()
	};
});

import * as siteApi from '$lib/api/site';
import * as authApi from '$lib/api/auth';
import * as api from '$lib/api/entities';
import * as commandsApi from '$lib/api/commands';
import * as documentsApi from '$lib/api/documents';
import * as modulesApi from '$lib/api/modules';
import * as settingsApi from '$lib/api/settings';
import * as agentApi from '$lib/api/agent';
import { Problem } from '$lib/api';
import { UI } from '$lib/messages/ui';
import ListPage from './[type]/+page.svelte';
import EditPage from './[type]/[id]/+page.svelte';

const mods = [
	{
		id: 'notes',
		version: '1',
		label: 'یادداشت',
		enabled: true,
		reason: null,
		settings: [],
		entities: [
			{
				type: 'note',
				label: 'یادداشت',
				label_plural: 'یادداشت‌ها',
				title_field: 'title',
				schema: { properties: { title: { type: 'string', 'x-label': 'عنوان' } } }
			}
		]
	}
];

afterEach(() => vi.unstubAllGlobals());

beforeEach(() => {
	vi.resetAllMocks();
	// Every editor asks who is signed in and what the site has.
	vi.mocked(authApi.me).mockResolvedValue({ sub: 'u1', username: 'admin', perms: ['*:*'] } as never);
	vi.mocked(siteApi.siteInfo).mockResolvedValue({ site_name: 'سایت', operator_name: 'x', bale_bot: false });
	params.type = 'note';
	params.id = 'new';
	vi.mocked(modulesApi.modules).mockResolvedValue(mods as never);
	vi.mocked(documentsApi.documentHistory).mockResolvedValue({ items: [] });
});

describe('entity list', () => {
	it('renders labels from module info', async () => {
		vi.mocked(api.listEntities).mockResolvedValue({
			items: [
				{ id: '1', version: 1, data: { title: 'کتاب اول' }, updated_at: '2026-12-06T10:00:00Z' },
				{ id: '2', version: 1, data: { title: 'کتاب دوم' }, updated_at: '2026-12-06T10:00:00Z' }
			],
			next: null
		});
		render(ListPage);
		expect(await screen.findByRole('heading', { name: 'یادداشت‌ها' })).toBeInTheDocument();
		expect(await screen.findByText('کتاب اول')).toBeInTheDocument();
		expect(screen.getByText('کتاب دوم')).toBeInTheDocument();
	});

	it('shows an x-ref field by the target title', async () => {
		const withRef = structuredClone(mods);
		withRef[0].entities[0].schema.properties = {
			title: { type: 'string', 'x-label': 'عنوان' },
			contact: { type: 'string', 'x-label': 'مخاطب', 'x-ref': 'contact' }
		} as never;
		vi.mocked(modulesApi.modules).mockResolvedValue(withRef as never);
		vi.mocked(api.listEntities).mockResolvedValue({
			items: [
				{ id: '1', version: 1, data: { title: 'تماس اول', contact: 'c1' }, updated_at: '2026-12-06T10:00:00Z' },
				{ id: '2', version: 1, data: { title: 'تماس دوم', contact: 'gone' }, updated_at: '2026-12-06T10:00:00Z' }
			],
			next: null,
			ref_titles: { c1: 'علی رضایی' }
		});
		render(ListPage);
		expect(await screen.findByRole('columnheader', { name: /مخاطب/ })).toBeInTheDocument();
		expect(await screen.findByText('علی رضایی')).toBeInTheDocument();
		expect(screen.getByText(UI.refRemoved)).toBeInTheDocument();
		expect(screen.queryByText('c1')).toBeNull();
	});

	it('pages with the cursor', async () => {
		vi.mocked(api.listEntities)
			.mockResolvedValueOnce({
				items: [{ id: '1', version: 1, data: { title: 'الف' }, updated_at: '2026-12-06T10:00:00Z' }],
				next: 'c1'
			})
			.mockResolvedValueOnce({
				items: [{ id: '2', version: 1, data: { title: 'ب' }, updated_at: '2026-12-06T10:00:00Z' }],
				next: null
			});
		render(ListPage);
		await screen.findByText('الف');
		await fireEvent.click(screen.getByRole('button', { name: 'صفحهٔ بعد' }));
		expect(await screen.findByText('ب')).toBeInTheDocument();
		expect(api.listEntities).toHaveBeenLastCalledWith('note', { q: undefined, after: 'c1', limit: 25 });
	});

	it('sorts by last change on the server', async () => {
		vi.mocked(api.listEntities).mockResolvedValue({
			items: [{ id: '1', version: 1, data: { title: 'الف' }, updated_at: '2026-12-06T10:00:00Z' }],
			next: null
		});
		render(ListPage);
		await screen.findByText('الف');
		await fireEvent.click(screen.getByRole('button', { name: /آخرین تغییر/ }));
		await waitFor(() =>
			expect(api.listEntities).toHaveBeenLastCalledWith('note', { q: undefined, after: undefined, limit: 25, sort: 'updated_at', desc: false })
		);
	});

	it('searches through the kit field', async () => {
		vi.mocked(api.listEntities).mockResolvedValue({ items: [], next: null });
		render(ListPage);
		const field = await screen.findByRole('searchbox', { name: 'جست‌وجو' });
		await fireEvent.input(field, { target: { value: 'کتاب' } });
		await fireEvent.submit(field.closest('form')!);
		await waitFor(() => expect(api.listEntities).toHaveBeenLastCalledWith('note', { q: 'کتاب', after: undefined, limit: 25 }));
		expect(await screen.findByText('نتیجه‌ای برای «کتاب» پیدا نشد')).toBeInTheDocument();
	});

	it('an empty list says so in Persian and offers «new»', async () => {
		vi.mocked(api.listEntities).mockResolvedValue({ items: [], next: null });
		render(ListPage);
		expect(await screen.findByText('هنوز یادداشتی نساخته‌اید')).toBeInTheDocument();
		// the header keeps «… تازه»; the empty list's one button invites the first one (#177)
		expect(screen.getByRole('button', { name: 'یادداشت تازه' })).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: 'اولین یادداشت را اضافه کنید' }));
		expect(goto).toHaveBeenCalledWith('/e/note/new');
	});

	it('shows a draft or published status when the schema has «published»', async () => {
		// The status column and the full editor, as on a phone (a wide screen opens a side panel).
		vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener() {}, removeEventListener() {} }));
		mods[0].entities[0].schema = {
			properties: { title: { type: 'string', 'x-label': 'عنوان' }, published: { type: 'boolean' } }
		} as never;
		vi.mocked(api.listEntities).mockResolvedValue({
			items: [
				{ id: '1', version: 1, data: { title: 'الف', published: true }, updated_at: '2026-12-06T10:00:00Z' },
				{ id: '2', version: 1, data: { title: 'ب', published: false }, updated_at: '2026-12-06T10:00:00Z' }
			],
			next: null
		});
		render(ListPage);
		expect(await screen.findByText('منتشرشده')).toBeInTheDocument();
		expect(screen.getByText('پیش‌نویس')).toBeInTheDocument();
		await fireEvent.click(screen.getByText('ب'));
		expect(goto).toHaveBeenCalledWith('/e/note/2');
		mods[0].entities[0].schema = { properties: { title: { type: 'string', 'x-label': 'عنوان' } } } as never;
	});
});

describe('entity edit', () => {
	it('creates a new entity', async () => {
		vi.mocked(api.createEntity).mockResolvedValue({ id: '9', version: 1 });
		render(EditPage);
		await fireEvent.input(await screen.findByLabelText('عنوان'), { target: { value: 'سلام' } });
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		await waitFor(() => expect(api.createEntity).toHaveBeenCalledWith('note', { title: 'سلام' }));
		expect(goto).toHaveBeenCalledWith('/e/note');
	});

	it('shows the conflict message on 409', async () => {
		params.id = '7';
		vi.mocked(api.getEntity).mockResolvedValue({ id: '7', version: 2, data: { title: 'x' } });
		vi.mocked(api.updateEntity).mockRejectedValue(
			new Problem({ status: 409, title: 'c', detail: 'c', code: 'entity.conflict', current_version: 3 })
		);
		render(EditPage);
		await fireEvent.input(await screen.findByLabelText('عنوان'), { target: { value: 'y' } });
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		expect(await screen.findByRole('alert')).toHaveTextContent(/تغییر کرده/);
		expect(screen.getByRole('button', { name: 'بارگذاری دوباره' })).toBeInTheDocument();
	});

	it('maps /data/<field> validation pointers to the field', async () => {
		vi.mocked(api.createEntity).mockRejectedValue(
			new Problem({
				status: 422,
				title: 'v',
				detail: 'v',
				code: 'validation.failed',
				error_codes: { '/data/title': 'minLength' }
			})
		);
		render(EditPage);
		await fireEvent.click(await screen.findByRole('button', { name: 'ذخیره' }));
		expect(await screen.findByText('کوتاه‌تر از حد مجاز است.')).toBeInTheDocument();
	});

	it('deletes after an in-page confirm', async () => {
		params.id = '7';
		vi.mocked(api.getEntity).mockResolvedValue({ id: '7', version: 2, data: { title: 'x' } });
		vi.mocked(api.deleteEntity).mockResolvedValue(undefined as never);
		render(EditPage);
		await fireEvent.click(await screen.findByRole('button', { name: 'حذف' }));
		expect(api.deleteEntity).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByRole('button', { name: 'بله، حذف شود' }));
		await waitFor(() => expect(api.deleteEntity).toHaveBeenCalledWith('note', '7', 2));
	});

	it('restore loads a revision into the form, unsaved, and save keeps the version check', async () => {
		params.id = '7';
		vi.mocked(api.getEntity).mockResolvedValue({ id: '7', version: 4, data: { title: 'الان' } });
		// Through the real client against the server's `{items}` shape, so the seam is pinned.
		const real = await vi.importActual<typeof import('$lib/api/entities')>('$lib/api/entities');
		vi.mocked(api.revisions).mockImplementation(real.revisions);
		vi.stubGlobal(
			'fetch',
			vi.fn().mockResolvedValue(
				new Response(
					JSON.stringify({
						items: [
							{ at: '2026-12-06T10:00:00Z', actor: 'a', event: 'updated', version: 3, data: { title: 'قبلی' } }
						]
					}),
					{ status: 200, headers: { 'content-type': 'application/json' } }
				)
			)
		);
		vi.mocked(api.updateEntity).mockResolvedValue({ version: 5 });
		render(EditPage);
		await fireEvent.click(await screen.findByRole('button', { name: 'بازگردانی' }));
		expect(screen.getByLabelText('عنوان')).toHaveValue('قبلی');
		expect(screen.getByText(/هنوز ذخیره نشده/)).toBeInTheDocument();
		expect(api.updateEntity).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		await waitFor(() =>
			expect(api.updateEntity).toHaveBeenCalledWith('note', '7', { title: 'قبلی' }, 4)
		);
	});

	it('still shows the form when the history request fails', async () => {
		params.id = '7';
		vi.mocked(api.getEntity).mockResolvedValue({ id: '7', version: 4, data: { title: 'الان' } });
		vi.mocked(api.revisions).mockRejectedValue(new Error('x'));
		render(EditPage);
		expect(await screen.findByLabelText('عنوان')).toHaveValue('الان');
	});
});

describe('list side panel and shortcuts', () => {
	const row = { id: '1', version: 3, data: { title: 'کتاب اول' }, updated_at: '2026-12-06T10:00:00Z' };
	const wide = (matches: boolean) => vi.stubGlobal('matchMedia', () => ({ matches, addEventListener() {}, removeEventListener() {} }));

	beforeEach(() => {
		vi.mocked(api.listEntities).mockResolvedValue({ items: [row], next: null });
		vi.mocked(api.getEntity).mockResolvedValue(row as never);
	});

	const openRow = async () => fireEvent.click(await screen.findByRole('gridcell', { name: 'کتاب اول' }));

	it('on a wide screen opens a row beside the list, and saving reloads the list', async () => {
		wide(true);
		vi.mocked(api.updateEntity).mockResolvedValue({ ...row, version: 4 } as never);
		render(ListPage);
		await openRow();
		const panel = await screen.findByRole('dialog');
		await waitFor(() => expect(within(panel).getByDisplayValue('کتاب اول')).toBeTruthy());
		expect(goto).not.toHaveBeenCalled();
		expect(within(panel).getByRole('link', { name: 'باز کردن کامل' })).toHaveAttribute('href', '/e/note/1');
		const reads = vi.mocked(api.listEntities).mock.calls.length;
		await fireEvent.input(within(panel).getByDisplayValue('کتاب اول'), { target: { value: 'کتاب یکم' } });
		await fireEvent.submit(panel.querySelector('form')!);
		await waitFor(() => expect(api.updateEntity).toHaveBeenCalledWith('note', '1', { title: 'کتاب یکم' }, 3));
		await waitFor(() => expect(vi.mocked(api.listEntities).mock.calls.length).toBeGreaterThan(reads));
	});

	it('on a phone opens the full editor', async () => {
		wide(false);
		render(ListPage);
		await openRow();
		expect(goto).toHaveBeenCalledWith('/e/note/1');
		expect(screen.queryByRole('dialog')).toBeNull();
	});

	it('focuses search with «/» and starts a new one with «n», on any layout, never while typing', async () => {
		wide(true);
		render(ListPage);
		const search = await screen.findByRole('searchbox');
		await fireEvent.keyDown(window, { code: 'Slash', key: 'ظ' });
		expect(document.activeElement).toBe(search);
		await fireEvent.keyDown(search, { code: 'KeyN', key: 'د' });
		expect(goto).not.toHaveBeenCalled();
		await fireEvent.keyDown(document.body, { code: 'KeyN', key: 'د', ctrlKey: true });
		expect(goto).not.toHaveBeenCalled();
		await fireEvent.keyDown(document.body, { code: 'KeyN', key: 'د' });
		expect(goto).toHaveBeenCalledWith('/e/note/new');
	});

	const panelWithTyping = async () => {
		wide(true);
		render(ListPage);
		await openRow();
		const panel = await screen.findByRole('dialog');
		await fireEvent.input(await within(panel).findByLabelText('عنوان'), { target: { value: 'متن تازه' } });
		return panel;
	};

	it('asks before closing over typed changes, and keeps them', async () => {
		const panel = await panelWithTyping();
		await fireEvent.click(within(panel).getByRole('button', { name: 'بستن' }));
		expect(within(panel).getByText('تغییرات ذخیره نشده‌اند.')).toBeTruthy();
		expect(within(panel).getByDisplayValue('متن تازه')).toBeTruthy();
		await fireEvent.click(within(panel).getByRole('link', { name: 'باز کردن کامل' }));
		expect(goto).not.toHaveBeenCalled();
		await fireEvent.click(within(panel).getByRole('button', { name: 'بستن بدون ذخیره' }));
		await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
	});

	it('offers to reload after a save conflict', async () => {
		vi.mocked(api.updateEntity).mockRejectedValue(new Problem({ status: 409, title: 'c', detail: 'c', code: 'entity.conflict', current_version: 4 }));
		const panel = await panelWithTyping();
		await fireEvent.submit(panel.querySelector('form')!);
		await fireEvent.click(await within(panel).findByRole('button', { name: 'بارگذاری دوباره' }));
		await waitFor(() => expect(api.getEntity).toHaveBeenCalledTimes(2));
	});

	it('reloads the rows after a save without rebuilding the table', async () => {
		vi.mocked(api.updateEntity).mockResolvedValue({ ...row, version: 4 } as never);
		const panel = await panelWithTyping();
		const grid = document.querySelector('table');
		const reads = vi.mocked(api.listEntities).mock.calls.length;
		await fireEvent.submit(panel.querySelector('form')!);
		await waitFor(() => expect(vi.mocked(api.listEntities).mock.calls.length).toBeGreaterThan(reads));
		await waitFor(() => expect(document.querySelector('table')).toBeTruthy());
		expect(document.querySelector('table')).toBe(grid);
	});
});

describe('page editor with live preview', () => {
	const pageMods = [
		{
			id: 'site',
			version: '1',
			label: 'سایت',
			enabled: true,
			reason: null,
			settings: [],
			entities: [
				{
					type: 'page',
					label: 'صفحه',
					label_plural: 'صفحه‌ها',
					title_field: 'title',
					schema: { properties: { slug: { type: 'string', 'x-label': 'نشانی' }, title: { type: 'string', 'x-label': 'عنوان' } } }
				}
			]
		}
	];
	const row = { id: 'p1', version: 2, data: { slug: 'home', title: 'خانه', doc: { sections: [] } } };
	const wide = (matches: boolean) => vi.stubGlobal('matchMedia', () => ({ matches, addEventListener() {}, removeEventListener() {} }));

	beforeEach(() => {
		params.type = 'page';
		params.id = 'p1';
		vi.mocked(modulesApi.modules).mockResolvedValue(pageMods as never);
		vi.mocked(api.getEntity).mockResolvedValue(row as never);
		vi.mocked(api.revisions).mockResolvedValue([] as never);
		vi.mocked(settingsApi.previewSite).mockResolvedValue({ html: '<p>x</p>', pages: [], colors: null });
	});

	it('shows the page as typed beside the form on a wide screen', async () => {
		wide(true);
		render(EditPage);
		const title = await screen.findByLabelText('عنوان');
		await waitFor(() => expect(settingsApi.previewSite).toHaveBeenCalled());
		expect(vi.mocked(settingsApi.previewSite).mock.calls.at(-1)![0]).toMatchObject({ draft_page: { slug: 'home', title: 'خانه' } });
		await fireEvent.input(title, { target: { value: 'خانهٔ تازه' } });
		await waitFor(() => expect(vi.mocked(settingsApi.previewSite).mock.calls.at(-1)![0]).toMatchObject({ draft_page: { title: 'خانهٔ تازه' } }));
	});

	it('gives other types no preview', async () => {
		wide(true);
		params.type = 'note';
		vi.mocked(modulesApi.modules).mockResolvedValue(mods as never);
		vi.mocked(api.getEntity).mockResolvedValue({ id: '1', version: 1, data: { title: 'x' } } as never);
		render(EditPage);
		await screen.findByLabelText('عنوان');
		await new Promise((r) => setTimeout(r, 450));
		expect(settingsApi.previewSite).not.toHaveBeenCalled();
	});

	it('on a narrow screen keeps the form and offers the preview in a sheet', async () => {
		wide(false);
		render(EditPage);
		await screen.findByLabelText('عنوان');
		await new Promise((r) => setTimeout(r, 450));
		expect(settingsApi.previewSite).not.toHaveBeenCalled();
		await fireEvent.click(screen.getByRole('button', { name: 'پیش‌نمایش' }));
		await waitFor(() => expect(settingsApi.previewSite).toHaveBeenCalled());
		expect(await screen.findByRole('dialog')).toBeTruthy();
	});

	/** The page editor opens on the conversation (#653); the tests below work the form. */
	const openForm = async () =>
		fireEvent.click(within(await screen.findByRole('group', { name: 'شیوهٔ ویرایش' })).getByRole('button', { name: 'فرم' }));

	it('saving a page sends page.change with operations, not the page', async () => {
		wide(false);
		const doc = { sections: [{ blocks: [{ id: 'hero', type: 'hero', props: { title: 'سلام' } }] }] };
		vi.mocked(api.getEntity).mockResolvedValue({ ...row, data: { ...row.data, doc } } as never);
		vi.mocked(commandsApi.runCommand).mockResolvedValue({ id: 'p1', version: 3 });
		render(EditPage);
		await openForm();
		const title = await screen.findByLabelText('عنوان');
		await fireEvent.input(title, { target: { value: 'خانهٔ تازه' } });
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		await waitFor(() => expect(commandsApi.runCommand).toHaveBeenCalled());
		expect(commandsApi.runCommand).toHaveBeenCalledWith('page.change', {
			page_id: 'p1',
			version: 2,
			ops: [],
			page: { title: 'خانهٔ تازه' }
		});
		expect(api.updateEntity).not.toHaveBeenCalled();
	});

	it('saving a restored revision sends the whole page', async () => {
		wide(false);
		const old = { slug: 'home', title: 'قدیمی', doc: { sections: [] } };
		vi.mocked(api.revisions).mockResolvedValue([{ at: '2026-12-06T10:00:00Z', actor: 'a', event: 'updated', version: 1, data: old }] as never);
		vi.mocked(api.updateEntity).mockResolvedValue({ version: 3 });
		render(EditPage);
		await openForm();
		// A page's old event-log list sits behind «تغییرات قدیمی‌تر» (S7-8).
		await fireEvent.click(await screen.findByRole('button', { name: 'تغییرات قدیمی‌تر' }));
		await fireEvent.click(await screen.findByRole('button', { name: 'بازگردانی' }));
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		await waitFor(() => expect(api.updateEntity).toHaveBeenCalledWith('page', 'p1', old, 2));
		expect(commandsApi.runCommand).not.toHaveBeenCalled();
	});

	it('a check error from page.change shows on its field', async () => {
		wide(false);
		vi.mocked(commandsApi.runCommand).mockRejectedValue(
			new Problem({ status: 422, title: 'v', detail: 'v', code: 'validation.failed', error_codes: { '/title': 'minLength' } })
		);
		render(EditPage);
		await openForm();
		await fireEvent.input(await screen.findByLabelText('عنوان'), { target: { value: 'ن' } });
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		expect(await screen.findByText('کوتاه‌تر از حد مجاز است.')).toBeInTheDocument();
	});
});

describe('page editor: conversation first', () => {
	const pageMods = [
		{
			id: 'site',
			version: '1',
			label: 'سایت',
			enabled: true,
			reason: null,
			settings: [],
			entities: [
				{
					type: 'page',
					label: 'صفحه',
					label_plural: 'صفحه‌ها',
					title_field: 'title',
					schema: { properties: { slug: { type: 'string', 'x-label': 'نشانی' }, title: { type: 'string', 'x-label': 'عنوان' } } }
				}
			]
		}
	];
	const row = { id: 'p1', version: 2, data: { slug: 'home', title: 'خانه', doc: { sections: [] } } };
	const after = { id: 'p1', version: 3, data: { slug: 'home', title: 'خانهٔ گرم', doc: { sections: [] } } };
	const cs = { id: 'cs1', status: 'proposed', summary: 'عنوان صفحه', stale: false, changes: [], settings: [], ops: [] };
	// A wide screen with a mouse: only the width answers yes, not the touch pointer.
	const wide = (matches: boolean) => vi.stubGlobal('matchMedia', (q: string) => ({ matches: matches && !q.includes('pointer'), addEventListener() {}, removeEventListener() {} }));

	beforeEach(() => {
		sessionStorage.clear();
		localStorage.clear();
		vi.mocked(siteApi.siteInfo).mockResolvedValue({ site_name: 'سایت', operator_name: 'x', bale_bot: false, assistant: true });
		vi.mocked(authApi.me).mockResolvedValue({ sub: 'u1', username: 'admin', perms: ['*:*'] } as never);
		params.type = 'page';
		params.id = 'p1';
		vi.mocked(modulesApi.modules).mockResolvedValue(pageMods as never);
		vi.mocked(api.getEntity).mockResolvedValue(row as never);
		vi.mocked(api.revisions).mockResolvedValue([] as never);
		vi.mocked(settingsApi.previewSite).mockResolvedValue({ html: '<p>draft</p>', pages: [], colors: null });
		vi.mocked(agentApi.chat).mockResolvedValue({ conversation_id: 'k1', reply: 'پیشنهاد دادم.', changeset_id: 'cs1' });
		vi.mocked(agentApi.changeset).mockResolvedValue(cs as never);
		vi.mocked(agentApi.changesetPreview).mockResolvedValue('<p>proposed</p>');
	});

	async function ask() {
		const box = await screen.findByRole('textbox', { name: 'پیام شما' });
		await fireEvent.input(box, { target: { value: 'عنوان را گرم‌تر کن' } });
		await fireEvent.keyDown(box, { key: 'Enter' });
	}

	it('offers «گفت‌وگو» first and «فرم» second, and a turn carries the page as its context', async () => {
		wide(true);
		render(EditPage);
		const ways = await screen.findByRole('group', { name: 'شیوهٔ ویرایش' });
		const [talk, form] = within(ways).getAllByRole('button');
		expect(talk).toHaveTextContent('گفت‌وگو');
		expect(talk).toHaveAttribute('aria-pressed', 'true');
		expect(form).toHaveTextContent('فرم');
		await ask();
		await waitFor(() => expect(agentApi.chat).toHaveBeenCalledWith('عنوان را گرم‌تر کن', null, { type: 'page', id: 'p1' }));
		expect(sessionStorage.getItem('page.conversation.p1')).toBe('k1');
		await fireEvent.click(form);
		expect(form).toHaveAttribute('aria-pressed', 'true');
		expect(screen.getByLabelText('عنوان')).toBeVisible();
	});

	it('shows the proposal in the preview frame; approve runs the changeset and reloads the saved page', async () => {
		wide(true);
		render(EditPage);
		await ask();
		await waitFor(() => expect(agentApi.changesetPreview).toHaveBeenCalledWith('cs1', 'p1', expect.anything()));
		const frame = (await screen.findByTitle(/پیش‌نمایش/)) as HTMLIFrameElement;
		await waitFor(() => expect(frame.srcdoc).toContain('proposed'));
		vi.mocked(api.getEntity).mockResolvedValue(after as never);
		vi.mocked(agentApi.approveChangeset).mockResolvedValue({ ...cs, status: 'approved' } as never);
		await fireEvent.click(screen.getByRole('button', { name: 'تأیید و انتشار' }));
		await waitFor(() => expect(agentApi.approveChangeset).toHaveBeenCalledWith('cs1'));
		await waitFor(() => expect((screen.getByLabelText('عنوان') as HTMLInputElement).value).toBe('خانهٔ گرم'));
		expect(screen.queryByRole('heading', { name: 'پیشنهاد دستیار' })).toBeNull();
	});

	it('reject drops the proposal and the draft preview comes back', async () => {
		wide(true);
		render(EditPage);
		await ask();
		await screen.findByRole('heading', { name: 'پیشنهاد دستیار' });
		vi.mocked(agentApi.rejectChangeset).mockResolvedValue({ ...cs, status: 'rejected' } as never);
		await fireEvent.click(screen.getByRole('button', { name: 'رد' }));
		await waitFor(() => expect(agentApi.rejectChangeset).toHaveBeenCalledWith('cs1'));
		await waitFor(() => expect(screen.queryByRole('heading', { name: 'پیشنهاد دستیار' })).toBeNull());
		expect(agentApi.approveChangeset).not.toHaveBeenCalled();
	});

	it('a stale proposal says so and stays', async () => {
		wide(true);
		render(EditPage);
		await ask();
		await screen.findByRole('heading', { name: 'پیشنهاد دستیار' });
		vi.mocked(agentApi.approveChangeset).mockRejectedValue(new Problem({ status: 409, title: 'x', detail: 'x', code: 'changeset.stale' }));
		await fireEvent.click(screen.getByRole('button', { name: 'تأیید و انتشار' }));
		expect(await screen.findByRole('alert')).toHaveTextContent('دوباره');
		expect(screen.getByRole('heading', { name: 'پیشنهاد دستیار' })).toBeTruthy();
	});

	it('on a phone the proposal opens in the sheet', async () => {
		wide(false);
		render(EditPage);
		await ask();
		await fireEvent.click(await screen.findByRole('button', { name: 'دیدن پیشنهاد' }));
		const dialog = await screen.findByRole('dialog');
		await waitFor(() => expect(within(dialog).getByRole('button', { name: 'تأیید و انتشار' })).toBeTruthy());
	});

	it('a new page has the form only', async () => {
		wide(true);
		params.id = 'new';
		render(EditPage);
		await screen.findByLabelText('عنوان');
		expect(screen.queryByRole('group', { name: 'شیوهٔ ویرایش' })).toBeNull();
	});
});

describe('page editor: without the assistant', () => {
	const mods = [
		{
			id: 'site',
			version: '1',
			label: 'سایت',
			enabled: true,
			reason: null,
			settings: [],
			entities: [
				{
					type: 'page',
					label: 'صفحه',
					label_plural: 'صفحه‌ها',
					title_field: 'title',
					schema: { properties: { slug: { type: 'string' }, title: { type: 'string' } } }
				}
			]
		}
	];
	const site = (perms: string[]) => {
		vi.mocked(siteApi.siteInfo).mockResolvedValue({ site_name: 'سایت', operator_name: 'x', bale_bot: false, assistant: false });
		vi.mocked(authApi.me).mockResolvedValue({ sub: 'u1', username: 'a', perms } as never);
	};

	beforeEach(() => {
		localStorage.clear();
		params.type = 'page';
		params.id = 'p1';
		vi.mocked(modulesApi.modules).mockResolvedValue(mods as never);
		vi.mocked(api.getEntity).mockResolvedValue({ id: 'p1', version: 2, data: { slug: 'home', title: 'خانه', doc: { sections: [] } } } as never);
		vi.mocked(api.revisions).mockResolvedValue([] as never);
		vi.mocked(settingsApi.previewSite).mockResolvedValue({ html: '<p>draft</p>', pages: [], colors: null });
	});

	it('opens on the form; the chat button says why, with the settings link and no input box', async () => {
		site(['*:*']);
		render(EditPage);
		const ways = await screen.findByRole('group', { name: 'شیوهٔ ویرایش' });
		const [talk, form] = within(ways).getAllByRole('button');
		expect(form).toHaveAttribute('aria-pressed', 'true');
		await fireEvent.click(talk);
		expect(screen.getByText(/دستیار در این سایت راه‌اندازی نشده/)).toBeVisible();
		expect(screen.getByRole('link', { name: 'تنظیمات هوش مصنوعی' })).toHaveAttribute('href', '/settings/ai');
		expect(screen.queryByRole('textbox', { name: 'پیام شما' })).toBeNull();
	});

	it('offers no settings link to a person who may not change settings', async () => {
		site(['page:write']);
		render(EditPage);
		const ways = await screen.findByRole('group', { name: 'شیوهٔ ویرایش' });
		await fireEvent.click(within(ways).getAllByRole('button')[0]);
		expect(screen.queryByRole('link', { name: 'تنظیمات هوش مصنوعی' })).toBeNull();
	});
});

describe('publishing from the header', () => {
	const mods = [
		{
			id: 'blog',
			version: '1',
			label: 'وبلاگ',
			enabled: true,
			reason: null,
			settings: [],
			entities: [
				{
					type: 'post',
					label: 'نوشته',
					label_plural: 'وبلاگ',
					title_field: 'title',
					schema: {
						properties: {
							title: { type: 'string', 'x-label': 'عنوان' },
							slug: { type: 'string', 'x-label': 'نشانی' },
							published: { type: 'boolean', 'x-label': 'منتشر شود' }
						}
					}
				}
			]
		}
	];
	let stored = { title: 'مالیات', slug: 'tax', published: false };
	let at = 1;

	function open(published: boolean, perms: string[] = ['*:*']) {
		stored = { title: 'مالیات', slug: 'tax', published };
		at = 1;
		vi.mocked(authApi.me).mockResolvedValue({ sub: 'u1', username: 'a', perms } as never);
		return render(EditPage);
	}

	beforeEach(() => {
		params.type = 'post';
		params.id = 'n1';
		vi.mocked(modulesApi.modules).mockResolvedValue(mods as never);
		vi.mocked(api.revisions).mockResolvedValue([] as never);
		vi.mocked(api.getEntity).mockImplementation(async () => ({ id: 'n1', version: at, data: { ...stored } }) as never);
		vi.mocked(api.updateEntity).mockReset();
		vi.mocked(api.updateEntity).mockImplementation(async (_t, _i, data) => {
			stored = data as typeof stored;
			at += 1;
			return { id: 'n1', version: at } as never;
		});
	});

	it('publishes a draft by changing only «published», and links the public page', async () => {
		open(false);
		await fireEvent.click(await screen.findByRole('button', { name: 'انتشار' }));
		await waitFor(() => expect(api.updateEntity).toHaveBeenCalledWith('post', 'n1', { title: 'مالیات', slug: 'tax', published: true }, 1));
		expect(await screen.findByRole('link', { name: 'دیدن در سایت' })).toHaveAttribute('href', '/blog/tax');
		expect(screen.getByRole('button', { name: 'برداشتن از انتشار' })).toBeEnabled();
	});

	it('asks before unpublishing', async () => {
		open(true);
		await fireEvent.click(await screen.findByRole('button', { name: 'برداشتن از انتشار' }));
		expect(api.updateEntity).not.toHaveBeenCalled();
		const dialog = await screen.findByRole('dialog');
		await fireEvent.click(within(dialog).getByRole('button', { name: 'برداشتن از انتشار' }));
		await waitFor(() => expect(api.updateEntity).toHaveBeenCalledWith('post', 'n1', { title: 'مالیات', slug: 'tax', published: false }, 1));
	});

	it('saves unsaved changes together with publishing, and the next save keeps it published', async () => {
		open(false);
		await fireEvent.input(await screen.findByRole('textbox', { name: 'عنوان' }), { target: { value: 'مالیات ۱۴۰۵' } });
		await fireEvent.click(await screen.findByRole('button', { name: 'ذخیره و انتشار' }));
		await waitFor(() => expect(api.updateEntity).toHaveBeenCalledTimes(1));
		expect(stored).toEqual({ title: 'مالیات ۱۴۰۵', slug: 'tax', published: true });
		await screen.findByRole('button', { name: 'برداشتن از انتشار' });
		expect(screen.getByRole('switch', { name: 'منتشر شود' })).toBeChecked();
	});

	it('offers no button to a person who may not update the record', async () => {
		open(false, ['post:read']);
		await screen.findByRole('textbox', { name: 'عنوان' });
		expect(screen.queryByRole('button', { name: 'انتشار' })).toBeNull();
	});
});

describe('the post editor’s save button', () => {
	const mods = [
		{
			id: 'blog',
			version: '1',
			label: 'وبلاگ',
			enabled: true,
			reason: null,
			settings: [],
			entities: [
				{
					type: 'post',
					label: 'نوشته',
					label_plural: 'وبلاگ',
					title_field: 'title',
					// The order is the real post's (`site/post.rs`).
					schema: { 'x-order': ['title', 'slug'], properties: { title: { type: 'string', 'x-label': 'عنوان' }, slug: { type: 'string', 'x-label': 'نشانی' } } }
				}
			]
		}
	];
	beforeEach(() => {
		params.type = 'post';
		params.id = 'n1';
		vi.mocked(modulesApi.modules).mockResolvedValue(mods as never);
		vi.mocked(api.getEntity).mockResolvedValue({ id: 'n1', version: 1, data: { title: 'الف', slug: 'a' } } as never);
		vi.mocked(api.revisions).mockResolvedValue([] as never);
		vi.mocked(api.updateEntity).mockResolvedValue({ id: 'n1', version: 2 } as never);
	});

	it('is off until something changes, and off again once saved', async () => {
		render(EditPage);
		const save = await screen.findByRole('button', { name: 'ذخیره' });
		await waitFor(() => expect(save).toBeDisabled());
		await fireEvent.input(screen.getByRole('textbox', { name: 'عنوان' }), { target: { value: 'ب' } });
		expect(save).toBeEnabled();
		await fireEvent.click(save);
		await waitFor(() => expect(api.updateEntity).toHaveBeenCalledTimes(1));
		await waitFor(() => expect(save).toBeDisabled());
	});

	it('is on for a new record; pressing it shows each error under its field and focuses the first', async () => {
		params.id = 'new';
		vi.mocked(api.createEntity).mockRejectedValue(
			new Problem({ status: 422, title: 'v', detail: 'v', code: 'validation.failed', error_codes: { '/data/title': 'required', '/data/slug': 'minLength' } })
		);
		render(EditPage);
		const save = await screen.findByRole('button', { name: 'ذخیره' });
		expect(save).toBeEnabled();
		await fireEvent.click(save);
		const title = screen.getByRole('textbox', { name: 'عنوان' });
		await waitFor(() => expect(title).toHaveFocus());
		expect(title).toHaveAccessibleDescription(/.+/);
		expect(screen.getByRole('textbox', { name: 'نشانی' })).toHaveAccessibleDescription(/کوتاه‌تر/);
	});
});

describe('a new service', () => {
	const services = [
		{ ...mods[0], entities: [{ type: 'service', label: 'خدمت', label_plural: 'خدمات', title_field: 'name', schema: { type: 'object', properties: { name: { type: 'string', 'x-label': 'نام' }, needs_provider: { type: 'boolean', default: true, 'x-label': 'نیازمند پزشک' } } } }] }
	];

	async function create(data: Record<string, unknown>) {
		params.type = 'service';
		params.id = 'new';
		goto.mockClear();
		vi.mocked(modulesApi.modules).mockResolvedValue(services as never);
		vi.mocked(api.createEntity).mockResolvedValue({ id: 's1', version: 1 } as never);
		render(EditPage);
		await fireEvent.input(await screen.findByLabelText(/^نام/), { target: { value: 'کشیدن دندان' } });
		if (data.needs_provider === false) {
			// The owner of a machine-only service switches it off.
			await fireEvent.click(screen.getByRole('switch', { name: /نیازمند پزشک/ }));
		}
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
	}

	it('stays on the service, which nobody offers yet', async () => {
		await create({ name: 'کشیدن دندان', needs_provider: true });
		await waitFor(() => expect(goto).toHaveBeenCalledWith('/e/service/s1?unoffered=1'));
	});

	it('goes to the list when the service needs no person', async () => {
		await create({ name: 'تصویربرداری', needs_provider: false });
		await waitFor(() => expect(goto).toHaveBeenCalledWith('/e/service'));
	});

	it('starts a switch the server leaves on as on, and sends it so', async () => {
		await create({ name: 'کشیدن دندان' });
		await waitFor(() => expect(api.createEntity).toHaveBeenCalled());
		expect(vi.mocked(api.createEntity).mock.lastCall?.[1]).toMatchObject({ needs_provider: true });
	});
});

describe('a module that may be read and not changed', () => {
	const ended = mods.map((m) => ({
		...m,
		enabled: false,
		locked: { feature: 'module:notes', unit: 'feature:module:notes', trial_available: false, ended_at: '2026-12-20T08:00:00.000Z', readable: true }
	}));

	it('lists the rows with no way to add or edit', async () => {
		vi.mocked(modulesApi.modules).mockResolvedValue(ended as never);
		vi.mocked(api.listEntities).mockResolvedValue({ items: [{ id: '1', version: 1, data: { title: 'ردیف قدیمی' } }], next: null });
		render(ListPage);
		expect(await screen.findByText('ردیف قدیمی')).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: /ساخت|تازه|ویرایش/ })).toBeNull();
	});

	it('shows one record as text, with no form to save', async () => {
		params.id = '1';
		vi.mocked(modulesApi.modules).mockResolvedValue(ended as never);
		vi.mocked(api.getEntity).mockResolvedValue({ id: '1', version: 1, data: { title: 'ردیف قدیمی' } });
		render(EditPage);
		expect(await screen.findByText('عنوان')).toBeInTheDocument();
		expect(screen.getAllByText('ردیف قدیمی').length).toBeGreaterThan(0);
		expect(screen.queryByRole('textbox')).toBeNull();
		expect(screen.queryByRole('button', { name: /ذخیره|حذف/ })).toBeNull();
		params.id = 'new';
	});
});

describe('heading order after publishing a page', () => {
	const sitePage = {
		type: 'page',
		label: 'صفحه',
		label_plural: 'صفحه‌ها',
		title_field: 'title',
		schema: { properties: { title: { type: 'string', 'x-label': 'عنوان' }, slug: { type: 'string', 'x-label': 'نشانی' }, published: { type: 'boolean' } } }
	};

	async function publish(html: string) {
		params.type = 'page';
		params.id = '5';
		vi.mocked(modulesApi.modules).mockResolvedValue([{ ...mods[0], entities: [sitePage] }] as never);
		vi.mocked(api.getEntity).mockResolvedValue({ id: '5', version: 1, data: { title: 'خانه', slug: 'about', published: false } });
		vi.mocked(commandsApi.runCommand).mockResolvedValue({ version: 2 } as never);
		vi.mocked(api.revisions).mockResolvedValue({ items: [] } as never);
		vi.mocked(settingsApi.previewSite).mockResolvedValue({ html, pages: [], colors: null });
		render(EditPage);
		await fireEvent.click(await screen.findByRole('button', { name: 'انتشار' }));
		await screen.findByText(/منتشر شد/);
	}

	it('tells the publisher of a skipped level', async () => {
		await publish('<h1>a</h1><h3>b</h3>');
		expect(await screen.findByText(/ترتیب تیترها/)).toBeInTheDocument();
		expect(settingsApi.previewSite).toHaveBeenCalledWith({ page: 'about' });
	});

	it('says nothing when the headings are in order', async () => {
		await publish('<h1>a</h1><h2>b</h2>');
		await waitFor(() => expect(settingsApi.previewSite).toHaveBeenCalled());
		expect(screen.queryByText(/تیتر/)).toBeNull();
	});
});
