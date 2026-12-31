import { fireEvent, render, within } from '@testing-library/svelte';
import { beforeAll, afterEach, describe, expect, it, vi } from 'vitest';
import * as entities from '$lib/api/entities';
import type { ViewNode } from '$lib/api/views';
import { KIT } from '$lib/messages/kit';
import { PATTERNS } from '$lib/messages/patterns';
import { givenReads, onceRows, type ReadProvider, type RecordsSource } from './reads';
import ViewTree from './ViewTree.svelte';
import { warmViews } from './registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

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
		expect(records).toHaveBeenCalledOnce();
	});

	it('has the words for a row with no name, a missing one, a failed read and a module that is off', async () => {
		const off = Object.assign(new Error('خاموش'), { off: true });
		for (const answer of [() => source(''), () => source(), () => Promise.reject(new Error('نشد')), () => Promise.reject(off)]) {
			const { container, unmount } = draw(vi.fn(async () => answer()));
			await vi.waitFor(() => expect(h1(container)).toEqual(['درخواست‌ها']));
			unmount();
		}
	});

	it('never names one record by the name saved on another', async () => {
		vi.mocked(entities.revisions).mockResolvedValue([]);
		vi.mocked(entities.updateEntity).mockResolvedValue({ id: 'r1', version: 3, data: { name: 'نام تازه' } } as never);
		const tree = (key: string): ViewNode => {
			const bind = { from: 'entities.row', where: { type: 'shop_request', key } };
			return { id: '', type: 'view', children: [{ id: 'h', type: 'view-head', props: { title: 'درخواست‌ها' }, bind }, { id: 'one', type: 'record-view', bind }] };
		};
		const records: ReadProvider['records'] = async (b) =>
			({ entity, row: { id: String(b.where?.key), version: 2, value: { name: b.where?.key === 'r1' ? 'اول' : 'دوم' } } }) as unknown as RecordsSource;
		const reads = { ...givenReads({}), records };
		const { container, rerender } = render(ViewTree, { props: { root: tree('r1'), reads } });
		await fireEvent.input(await within(container).findByLabelText('نام', { exact: false }), { target: { value: 'نام تازه' } });
		await fireEvent.click(within(container).getByRole('button', { name: PATTERNS.save }));
		await vi.waitFor(() => expect(h1(container)).toEqual(['نام تازه']));
		await rerender({ root: tree('r2'), reads });
		await vi.waitFor(() => expect(h1(container)).toEqual(['دوم']));
	});

	it('takes a newer row over a name saved before it was changed elsewhere', async () => {
		vi.mocked(entities.revisions).mockResolvedValue([]);
		vi.mocked(entities.updateEntity).mockResolvedValue({ id: 'r1', version: 3, data: { name: 'نام من' } } as never);
		const tree = (key: string): ViewNode => {
			const bind = { from: 'entities.row', where: { type: 'shop_request', key } };
			return { id: '', type: 'view', children: [{ id: 'h', type: 'view-head', props: { title: 'درخواست‌ها' }, bind }, { id: 'one', type: 'record-view', bind }] };
		};
		let others = { version: 2, name: 'اول' };
		const records: ReadProvider['records'] = async (b) =>
			({ entity, row: { id: String(b.where?.key), version: b.where?.key === 'r1' ? others.version : 1, value: { name: b.where?.key === 'r1' ? others.name : 'دوم' } } }) as unknown as RecordsSource;
		const reads = { ...givenReads({}), records };
		const { container, rerender } = render(ViewTree, { props: { root: tree('r1'), reads } });
		await fireEvent.input(await within(container).findByLabelText('نام', { exact: false }), { target: { value: 'نام من' } });
		await fireEvent.click(within(container).getByRole('button', { name: PATTERNS.save }));
		await vi.waitFor(() => expect(h1(container)).toEqual(['نام من']));
		await rerender({ root: tree('r2'), reads });
		await vi.waitFor(() => expect(h1(container)).toEqual(['دوم']));
		others = { version: 4, name: 'نام دیگری' };
		await rerender({ root: tree('r1'), reads });
		await vi.waitFor(() => expect(h1(container)).toEqual(['نام دیگری']));
	});

	it('takes the name too when the record is asked for again', async () => {
		const records = vi.fn<ReadProvider['records']>().mockReturnValueOnce(Promise.reject(new Error('نشد'))).mockResolvedValue(source('خریدار'));
		const { container } = draw(records);
		await fireEvent.click(await within(container).findByRole('button', { name: /دوباره/ }));
		await vi.waitFor(() => expect(h1(container)).toEqual(['خریدار']));
		expect(records).toHaveBeenCalledTimes(2);
	});

	it('reads again after a read that failed', async () => {
		const records = vi.fn<ReadProvider['records']>().mockReturnValueOnce(Promise.reject(new Error('نشد'))).mockResolvedValue(source('خریدار'));
		const once = onceRows({ ...givenReads({}), records });
		const bind = { from: 'entities.row', where: { type: 'shop_request', key: 'r1' } };
		await expect(once.records(bind)).rejects.toThrow('نشد');
		await expect(once.records(bind)).resolves.toMatchObject(source('خریدار'));
		expect(records).toHaveBeenCalledTimes(2);
	});

	it('keeps its words above «no access»', async () => {
		const { container } = draw(vi.fn(async () => Promise.reject(Object.assign(new Error('نه'), { status: 403 }))));
		await vi.waitFor(() => expect(container.textContent).toContain(KIT.noAccess));
		expect(h1(container)).toEqual(['درخواست‌ها']);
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
	});
});
