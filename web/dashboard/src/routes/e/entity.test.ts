import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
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

import * as api from '$lib/api/entities';
import * as modulesApi from '$lib/api/modules';
import { Problem } from '$lib/api';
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
	params.type = 'note';
	params.id = 'new';
	vi.mocked(modulesApi.modules).mockResolvedValue(mods as never);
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

	it('loads more with the cursor', async () => {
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
		await fireEvent.click(await screen.findByRole('button', { name: 'بیشتر' }));
		expect(await screen.findByText('ب')).toBeInTheDocument();
		expect(api.listEntities).toHaveBeenLastCalledWith('note', { q: '', after: 'c1' });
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
		await fireEvent.click(await screen.findByRole('button', { name: 'ذخیره' }));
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
