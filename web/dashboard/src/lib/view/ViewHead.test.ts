import { fireEvent, render, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import * as entities from '$lib/api/entities';
import type { ViewNode } from '$lib/api/views';
import { PATTERNS } from '$lib/messages/patterns';
import { givenReads, type ReadProvider, type RecordsSource } from './reads';
import { screenTitle } from './screenState.svelte';
import ViewTree from './ViewTree.svelte';

vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/entities', async (original) => ({ ...(await original<object>()), updateEntity: vi.fn(), revisions: vi.fn() }));

const entity = { label: 'درخواست', labelPlural: 'درخواست‌ها', columns: [], titleColumn: 'name', schema: { type: 'object', properties: { name: { type: 'string', 'x-label': 'نام' } } } };
const source = (name?: string) => ({ entity, row: name === undefined ? undefined : { id: 'r1', version: 2, value: { name } } }) as unknown as RecordsSource;

/** A record page: the head and the record name one row. */
const draw = (records: ReadProvider['records'], key = 'r1') => {
	const bind = { from: 'entities.row', where: { type: 'shop_request', ...(key ? { key } : {}) } };
	const children: ViewNode[] = [
		{ id: 'h', type: 'view-head', props: { title: 'درخواست‌ها' }, bind },
		{ id: 'one', type: 'record-view', bind }
	];
	return render(ViewTree, { props: { root: { id: '', type: 'view', children }, reads: { ...givenReads({}), records } } });
};
const h1 = (c: HTMLElement) => [...c.querySelectorAll('h1')].map((h) => h.textContent!.trim());

afterEach(() => {
	vi.resetAllMocks();
	document.body.innerHTML = '';
});

describe("a record page's head", () => {
	it('keeps an empty place while the row is read, then has its name, read once', async () => {
		let come!: (s: RecordsSource) => void;
		const records = vi.fn(() => new Promise<RecordsSource>((r) => (come = r)));
		const { container } = draw(records);
		expect(container.querySelector('h1')).toHaveAttribute('aria-busy', 'true');
		expect(h1(container)).not.toContain('درخواست‌ها');
		come(source('خریدار'));
		await vi.waitFor(() => expect(h1(container)).toEqual(['خریدار']));
		expect(screenTitle.name).toBe('خریدار');
		expect(records).toHaveBeenCalledOnce();
	});

	it('has the words for a row with no name, a missing one, a failed read and a module that is off', async () => {
		const off = Object.assign(new Error('خاموش'), { off: true });
		for (const answer of [() => source(''), () => source(), () => Promise.reject(new Error('نشد')), () => Promise.reject(off)]) {
			const { container, unmount } = draw(vi.fn(async () => answer()));
			await vi.waitFor(() => expect(h1(container)).toEqual(['درخواست‌ها']));
			expect(screenTitle.name).toBeUndefined();
			unmount();
		}
	});

	it('has the words at once for a new record', () => {
		const { container } = draw(vi.fn(() => new Promise<RecordsSource>(() => {})), '');
		expect(h1(container)).toEqual(['درخواست‌ها']);
	});

	it('is renamed with the form that saved', async () => {
		vi.mocked(entities.revisions).mockResolvedValue([]);
		vi.mocked(entities.updateEntity).mockResolvedValue({ id: 'r1', version: 3, data: { name: 'نام تازه' } } as never);
		const { container } = draw(vi.fn(async () => source('خریدار')));
		await fireEvent.input(await within(container).findByLabelText('نام', { exact: false }), { target: { value: 'نام تازه' } });
		await fireEvent.click(within(container).getByRole('button', { name: PATTERNS.save }));
		await vi.waitFor(() => expect(h1(container)).toEqual(['نام تازه']));
		expect(screenTitle.name).toBe('نام تازه');
	});
});
