import { fireEvent, render, screen, within } from '@testing-library/svelte';
import type { Component } from 'svelte';
import { beforeAll, afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/core', async (orig) => ({ ...(await orig<typeof import('$lib/api/core')>()), request: vi.fn() }));

import { Problem } from '$lib/api';
import { chat } from '$lib/api/agent';
import { request } from '$lib/api/core';
import type { ViewNode } from '$lib/api/views';
import { LEAD_COLUMNS, memoryLoader } from '$lib/components/data/fixtures';
import { problemMessage } from '$lib/messages';
import { AGENT } from '$lib/messages/agent';
import { KIT } from '$lib/messages/kit';
import { settle } from '$lib/testing/drawing';
import answer from '../../../e2e/fixtures/answer.json';
import { bindsOf, loadAnswer, loadedReads, readOnly } from './answer';
import { ANSWER, entry } from './AnswerView.catalog';
import AnswerView from './AnswerView.svelte';
import { OVERVIEW } from './galleryReads';
import { bazdidItem, type Item, type ReadProvider, type RecordsSource } from './reads';
import { VIEWS } from './registry';
import { warmViews } from './registry';

// The views are asked for by address; here they are all in hand before anything is looked at.
beforeAll(async () => void (await warmViews()));

// jsdom has no ResizeObserver (Svelte's bind:clientWidth uses it); charts fall back to 640 px.
globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

/** The proof answer's view: three cards and a panel over one read, and a table over another. */
const PROOF = answer.view as unknown as ViewNode;

const root = (...children: ViewNode[]): ViewNode => ({ id: '', type: 'view', children });

const ITEM = bazdidItem(OVERVIEW);

/** A records source as `apiReads` answers one: its loaders, and everything a person could act with. */
function records(): RecordsSource {
	return {
		entity: { label: 'نوشته', labelPlural: 'نوشته‌ها', columns: [], schema: { type: 'object', properties: {} }, commands: { update: 'post.update' } },
		load: vi.fn(async () => ({ rows: [], next: null })),
		pageSize: 20,
		loadRow: vi.fn(),
		loadHistory: vi.fn(),
		reveal: vi.fn(),
		loadValue: vi.fn(),
		run: vi.fn(),
		link: vi.fn(),
		row: { id: 'r1', version: 1, value: {} }
	} as unknown as RecordsSource;
}

/** A provider made of spies, answering as the API would. */
function provider(over: Partial<ReadProvider> = {}): ReadProvider {
	return {
		item: vi.fn(async () => ITEM),
		records: vi.fn(async () => records()),
		items: vi.fn(async () => [] as Item[]),
		...over
	};
}

beforeEach(() => vi.mocked(request).mockReset());
afterEach(() => {
	vi.restoreAllMocks();
	document.body.innerHTML = '';
});

describe("an answer's reads", () => {
	it('each distinct read is listed once', () => {
		const asks = bindsOf(PROOF);
		expect(asks.map((a) => [a.kind, a.bind.from])).toEqual([
			['item', 'bazdid.overview'],
			['records', 'daftar.browse']
		]);
		expect(asks[0].bind.where).toEqual({ days: 30, compare: true });
		expect(new Set(asks.map((a) => a.key)).size).toBe(2);

		const card = (id: string, where: Record<string, unknown>): ViewNode => ({
			id,
			type: 'stat-card',
			props: { label: 'x', value: '{{item.visitors}}' },
			bind: { from: 'bazdid.overview', where }
		});
		// The order of the filters does not make a second read.
		expect(bindsOf(root(card('a', { days: 7, compare: true }), card('b', { compare: true, days: 7 })))).toHaveLength(1);
		// A different value does.
		expect(bindsOf(root(card('a', { days: 7 }), card('b', { days: 30 })))).toHaveLength(2);
		// A layout view with a bind asks for items, and its child for nothing.
		const repeat: ViewNode = {
			id: 'each',
			type: 'view-stack',
			bind: { from: 'site.posts', limit: 3 },
			children: [{ id: 'one', type: 'stat-card', props: { label: '{{item.title}}', value: '{{item.slug}}' } }]
		};
		expect(bindsOf(root(repeat)).map((a) => [a.kind, a.bind.from, a.bind.limit])).toEqual([['items', 'site.posts', 3]]);
		// A type with no renderer asks for nothing; a view without a bind neither.
		expect(bindsOf(root({ id: 'x', type: 'no-such', bind: { from: 'bazdid.overview' } }))).toEqual([]);
		expect(bindsOf(root({ id: 'x', type: 'stat-card', props: { label: 'x', value: 3 } }))).toEqual([]);
	});

	it('one request where several nodes share a read', async () => {
		const reads = provider();
		const loaded = await loadAnswer(PROOF, reads);
		expect(loaded.state).toBe('ready');
		expect(reads.item).toHaveBeenCalledTimes(1);
		expect(reads.item).toHaveBeenCalledWith({ from: 'bazdid.overview', where: { days: 30, compare: true } });
		expect(reads.records).toHaveBeenCalledTimes(1);
		expect(reads.records).toHaveBeenCalledWith({ from: 'daftar.browse', where: { table: 'site_post' } });
		expect(reads.items).not.toHaveBeenCalled();
	});

	it("an answer's loaders are read only", async () => {
		const reads = readOnly(provider());
		const source = await reads.records({ from: 'daftar.browse', where: { table: 'site_post' } });
		expect(Object.keys(source).sort()).toEqual(['entity', 'load', 'pageSize']);
		expect(typeof source.load).toBe('function');
		for (const acting of ['run', 'loadValue', 'reveal', 'revealSlot', 'loadRow', 'loadHistory', 'actions', 'row', 'link'] as const) {
			expect(source[acting], acting).toBeUndefined();
		}
		// The record's commands are not named either: nothing in an answer can run one.
		expect(source.entity.commands).toEqual({});
		expect(source.entity.labelPlural).toBe('نوشته‌ها');
		// A provider that answers at once is stripped at once.
		const direct = readOnly(provider({ records: () => records() })).records({ from: 'daftar.browse' });
		expect(direct instanceof Promise).toBe(false);
		expect((direct as RecordsSource).run).toBeUndefined();
		// Items and an item pass through as they are.
		expect(await readOnly(provider()).item({ from: 'bazdid.overview' })).toBe(ITEM);
		expect(await readOnly(provider()).items({ from: 'site.posts' })).toEqual([]);
		// What the whole answer is drawn with is read only too.
		const loaded = await loadAnswer(PROOF, readOnly(provider()));
		expect(loaded.state).toBe('ready');
		if (loaded.state !== 'ready') return;
		const drawn = loaded.reads.records({ from: 'daftar.browse', where: { table: 'site_post' } }) as RecordsSource;
		expect(drawn.run).toBeUndefined();
		expect(drawn.loadValue).toBeUndefined();
		expect(drawn.reveal).toBeUndefined();
	});

	it('a failed read fails the whole answer', async () => {
		const forbidden = new Problem({ status: 403, title: 'x', detail: 'x', code: 'auth.forbidden' });
		const refused = await loadAnswer(PROOF, provider({ records: vi.fn(async () => Promise.reject(forbidden)) }));
		expect(refused).toEqual({ state: 'failed', message: problemMessage(forbidden) });
		const broken = await loadAnswer(PROOF, provider({ item: vi.fn(async () => Promise.reject(new Error('boom'))) }));
		expect(broken).toEqual({ state: 'failed', message: AGENT.viewFailed });
		// A provider that throws, or has nothing for a read, fails the answer the same way.
		const thrown = await loadAnswer(
			PROOF,
			provider({
				records: () => {
					throw new Error('no table');
				}
			})
		);
		expect(thrown).toEqual({ state: 'failed', message: AGENT.viewFailed });
		const nothing = await loadAnswer(PROOF, provider({ item: () => undefined }));
		expect(nothing).toEqual({ state: 'failed', message: AGENT.viewFailed });
	});

	it('the loaded provider answers at once', async () => {
		const loaded = await loadAnswer(PROOF, provider());
		expect(loaded.state).toBe('ready');
		if (loaded.state !== 'ready') return;
		const got = loaded.reads.item({ from: 'bazdid.overview', where: { compare: true, days: 30 } });
		expect(got).toBe(ITEM);
		expect(got instanceof Promise).toBe(false);
		expect(loaded.reads.records({ from: 'daftar.browse', where: { table: 'site_post' } }) instanceof Promise).toBe(false);
		// What was not loaded is not answered.
		expect(() => loaded.reads.item({ from: 'bazdid.overview', where: { days: 7 } })).toThrow();
		const made = loadedReads(new Map());
		expect(() => made.items({ from: 'site.posts' })).toThrow();
	});

	it('a whole view with nothing to show is empty', async () => {
		const card: ViewNode = { id: 'a', type: 'stat-card', props: { label: 'x', value: '{{item.visitors}}' }, bind: { from: 'bazdid.overview' } };
		const table: ViewNode = { id: 't', type: 'data-table', props: { label: 'x' }, bind: { from: 'daftar.browse', where: { table: 'site_post' } } };
		const repeat: ViewNode = { id: 'each', type: 'view-stack', bind: { from: 'site.posts' }, children: [{ id: 'one', type: 'stat-card', props: { label: '{{item.title}}', value: '{{item.slug}}' } }] };
		const quiet = provider({ item: vi.fn(async () => ({ ...ITEM, visitors: 0, views: 0 })) });
		const empty = async (tree: ViewNode, reads: ReadProvider) => {
			const loaded = await loadAnswer(tree, reads);
			return loaded.state === 'ready' ? loaded.empty : undefined;
		};
		// No view and no visitor, and nothing else is read.
		expect(await empty(root(card), quiet)).toBe(true);
		expect(await empty(root(card), provider())).toBe(false);
		// A table draws its own rows and its own empty state: it is never counted empty.
		expect(await empty(root(card, table), quiet)).toBe(false);
		// A repeat with no item is empty; with one it is not.
		expect(await empty(root(repeat), provider())).toBe(true);
		expect(await empty(root(repeat), provider({ items: vi.fn(async () => [{ title: 'x', slug: 'x' }]) }))).toBe(false);
		expect(await empty(root(card, repeat), quiet)).toBe(true);
		// A view that reads nothing is not empty: it is words.
		expect(await empty(root({ id: 'g', type: 'view-grid', props: { label: 'x' } }), provider())).toBe(false);
	});
});

describe('the chat client', () => {
	it('asks for views only when told', async () => {
		vi.mocked(request).mockResolvedValue(answer);
		await chat('x', null, null, { views: true });
		expect(request).toHaveBeenLastCalledWith('POST', '/v1/agent/chat', { text: 'x', views: true });
		await chat('x', 'c2', null, { views: true });
		expect(request).toHaveBeenLastCalledWith('POST', '/v1/agent/chat', { text: 'x', conversation_id: 'c2', views: true });
		// Without the option, and with it off, the body is as it was: no `views` key.
		await chat('x', null, null);
		expect(request).toHaveBeenLastCalledWith('POST', '/v1/agent/chat', { text: 'x' });
		await chat('x', null, { type: 'page', id: 'p1' }, { views: false });
		expect(request).toHaveBeenLastCalledWith('POST', '/v1/agent/chat', { text: 'x', context: { type: 'page', id: 'p1' } });
	});
});

/** A records source whose list has rows, as a table of the gallery has. */
function rows(): RecordsSource {
	return { ...records(), entity: { ...records().entity, columns: LEAD_COLUMNS }, load: memoryLoader() };
}

/** A promise the test settles when it wants. */
function deferred<T>() {
	let resolve!: (v: T) => void;
	let reject!: (e: unknown) => void;
	const promise = new Promise<T>((res, rej) => {
		resolve = res;
		reject = rej;
	});
	return { promise, resolve, reject };
}

const cards = () => screen.queryAllByRole('article');
const busy = (el: Element) => el.querySelectorAll('[aria-busy="true"]');
const ONE_CARD = root({ id: 'a', type: 'stat-card', props: { label: 'بازدیدکنندگان', value: '{{item.visitors}}' }, bind: { from: 'bazdid.overview' } });

describe("the frame of an answer's view", () => {
	it('one waiting state for the whole view', async () => {
		const item = deferred<Item>();
		const reads = provider({ item: vi.fn(() => item.promise), records: vi.fn(async () => rows()) });
		const { container } = render(AnswerView, { props: { root: PROOF, reads } });
		await settle();
		// The table's read has answered and the cards' has not: still one skeleton, and nothing drawn.
		expect(busy(container)).toHaveLength(1);
		expect(screen.getByRole('status')).toHaveTextContent(KIT.loading);
		expect(cards()).toHaveLength(0);
		expect(screen.queryByRole('grid')).toBeNull();
		expect(screen.queryByText(AGENT.viewNow)).toBeNull();

		item.resolve(ITEM);
		await settle();
		expect(cards().map((c) => c.getAttribute('aria-label'))).toEqual(['بازدیدکنندگان', 'بازدید', 'نرخ پرش']);
		expect(screen.getByRole('region', { name: 'روند روزانه' })).toBeInTheDocument();
		expect(screen.getByRole('grid', { name: 'نوشته‌ها' })).toBeInTheDocument();
		// Nothing waits any more; only the table may, for its own rows.
		expect([...busy(container)].filter((el) => el.tagName !== 'TABLE')).toHaveLength(0);
		expect(screen.queryByRole('status')).toBeNull();
		expect(screen.getByText(AGENT.viewNow)).toBeInTheDocument();
		// Four nodes share the overview: it was read once, and the table once.
		expect(reads.item).toHaveBeenCalledTimes(1);
		expect(reads.records).toHaveBeenCalledTimes(1);
	});

	it('one failed state with a retry that reads again', async () => {
		const item = vi.fn<() => Promise<Item>>().mockRejectedValueOnce(new Error('down')).mockResolvedValue(ITEM);
		const reads = provider({ item, records: vi.fn(async () => rows()) });
		render(AnswerView, { props: { root: PROOF, reads } });
		await settle();
		const alerts = screen.getAllByRole('alert');
		expect(alerts).toHaveLength(1);
		expect(within(alerts[0]).getByText(AGENT.viewFailed)).toBeInTheDocument();
		expect(cards()).toHaveLength(0);
		expect(screen.queryByRole('grid')).toBeNull();
		expect(screen.queryByText(AGENT.viewNow)).toBeNull();

		await fireEvent.click(within(alerts[0]).getByRole('button', { name: KIT.retry }));
		await settle();
		expect(item).toHaveBeenCalledTimes(2);
		expect(screen.queryByRole('alert')).toBeNull();
		expect(cards()).toHaveLength(3);
		expect(screen.getByRole('grid', { name: 'نوشته‌ها' })).toBeInTheDocument();
	});

	it("a refused read shows the route's own words", async () => {
		const forbidden = new Problem({ status: 403, title: 'x', detail: 'x', code: 'auth.forbidden' });
		render(AnswerView, { props: { root: PROOF, reads: provider({ records: vi.fn(async () => Promise.reject(forbidden)) }) } });
		await settle();
		expect(within(screen.getByRole('alert')).getByText(problemMessage(forbidden))).toBeInTheDocument();
		expect(cards()).toHaveLength(0);
	});

	it('a whole view with nothing to show draws one empty state', async () => {
		const quiet = provider({ item: vi.fn(async () => ({ ...ITEM, visitors: 0, views: 0 })) });
		const tree = root(...(PROOF.children ?? []).filter((n) => n.type !== 'data-table'));
		render(AnswerView, { props: { root: tree, reads: quiet } });
		await settle();
		expect(screen.getAllByText(AGENT.viewEmptyTitle)).toHaveLength(1);
		expect(screen.getByText(AGENT.viewEmptyText)).toBeInTheDocument();
		expect(cards()).toHaveLength(0);
		expect(screen.queryByRole('region', { name: 'روند روزانه' })).toBeNull();
		expect(screen.queryByText(AGENT.viewNow)).toBeNull();
	});

	it('a drawing that throws shows the failed state', async () => {
		const Throws = (() => {
			throw new Error('a renderer broke');
		}) as unknown as Component;
		VIEWS['test-throws'] = { component: Throws, takes: 'none', adapt: () => ({}) };
		const quiet = vi.spyOn(console, 'error').mockImplementation(() => {});
		try {
			const beside = document.createElement('p');
			beside.textContent = 'پیام کناری';
			document.body.append(beside);
			const tree = root(...(ONE_CARD.children ?? []), { id: 'x', type: 'test-throws' });
			render(AnswerView, { props: { root: tree, reads: provider() } });
			await settle();
			expect(within(screen.getByRole('alert')).getByText(AGENT.viewFailed)).toBeInTheDocument();
			// Nothing of the broken drawing is left, and what is beside the frame stays.
			expect(cards()).toHaveLength(0);
			expect(screen.queryByText(AGENT.viewNow)).toBeNull();
			expect(screen.getByRole('region', { name: AGENT.viewLabel })).toBeInTheDocument();
			expect(screen.getByText('پیام کناری')).toBeInTheDocument();
		} finally {
			delete VIEWS['test-throws'];
			quiet.mockRestore();
		}
	});

	it('a text prop is drawn as text', async () => {
		// A tree a person could store; the assistant's is refused by the server.
		const markup = '<img src=x onerror=alert(1)>';
		const tree = root({ id: 'a', type: 'stat-card', props: { label: markup, value: '{{item.visitors}}' }, bind: { from: 'bazdid.overview' } }, { id: 't', type: 'data-table', props: { label: '<b>نوشته‌ها</b>' }, bind: { from: 'daftar.browse', where: { table: 'site_post' } } });
		const { container } = render(AnswerView, { props: { root: tree, reads: provider({ records: vi.fn(async () => rows()) }) } });
		await settle();
		// The characters are there as text, and no element was made of them.
		expect(screen.getByText(markup)).toBeInTheDocument();
		expect(screen.getByRole('article', { name: markup })).toBeInTheDocument();
		expect(screen.getByRole('grid', { name: '<b>نوشته‌ها</b>' })).toBeInTheDocument();
		expect(container.querySelector('img')).toBeNull();
		expect(container.querySelector('b')).toBeNull();
	});

	it('an older view reads only on request', async () => {
		const reads = provider({ records: vi.fn(async () => rows()) });
		render(AnswerView, { props: { root: PROOF, reads, open: false } });
		await settle();
		const show = screen.getByRole('button', { name: AGENT.viewShow });
		expect(screen.getByText(AGENT.viewOlder)).toBeInTheDocument();
		expect(reads.item).not.toHaveBeenCalled();
		expect(reads.records).not.toHaveBeenCalled();
		expect(cards()).toHaveLength(0);
		expect(screen.queryByText(AGENT.viewNow)).toBeNull();

		await fireEvent.click(show);
		await settle();
		expect(reads.item).toHaveBeenCalledTimes(1);
		expect(reads.records).toHaveBeenCalledTimes(1);
		expect(cards()).toHaveLength(3);
		expect(screen.queryByRole('button', { name: AGENT.viewShow })).toBeNull();
		expect(screen.queryByText(AGENT.viewOlder)).toBeNull();
		// The line about the figures is under a drawn view only.
		expect(screen.getByText(AGENT.viewNow)).toBeInTheDocument();
	});

	it('the frame is a named region', async () => {
		render(AnswerView, { props: { root: ONE_CARD, reads: provider() } });
		await settle();
		const frame = screen.getByRole('region', { name: AGENT.viewLabel });
		expect(within(frame).getAllByRole('article')).toHaveLength(1);
		// A screen that shows several gives each its own name.
		render(AnswerView, { props: { root: ONE_CARD, reads: provider(), label: 'نمای دوم' } });
		await settle();
		expect(screen.getByRole('region', { name: 'نمای دوم' })).toBeInTheDocument();
	});

	it('the frame hands the tree read-only loaders', async () => {
		const reads = provider({ records: vi.fn(async () => rows()) });
		const seen: RecordsSource[] = [];
		const table = VIEWS['data-table'];
		VIEWS['data-table'] = {
			...table,
			adapt(node, read) {
				if (read.state === 'records') seen.push(read.source);
				return table.adapt(node, read);
			}
		};
		try {
			render(AnswerView, { props: { root: PROOF, reads } });
			await settle();
		} finally {
			VIEWS['data-table'] = table;
		}
		expect(seen.length).toBeGreaterThan(0);
		for (const source of seen) {
			expect(Object.keys(source).sort()).toEqual(['entity', 'load', 'pageSize']);
			expect(source.entity.commands).toEqual({});
		}
		// Nothing in the frame edits, creates or reveals.
		const frame = screen.getByRole('region', { name: AGENT.viewLabel });
		const names = within(frame)
			.queryAllByRole('button')
			.map((b) => b.getAttribute('aria-label') ?? b.textContent ?? '');
		for (const name of names) expect(name).not.toMatch(/ویرایش|افزودن|حذف|نمایش نام|ذخیره/);
	});
});

describe('the catalog entry of the frame', () => {
	it('draws the tree the proof answer carries, in every state of the frame', async () => {
		// The gallery and the conversation's browser test show the same tree.
		expect(ANSWER).toEqual(PROOF);
		expect(entry.id).toBe('answer-view');
		expect(entry.fixtures.map((f) => f.id)).toEqual(['loaded', 'waiting', 'failed', 'empty', 'older']);
		// Each fixture has a name of its own: a page that shows several has no two regions alike.
		const labels = entry.fixtures.map((f) => f.props.label as string);
		expect(new Set(labels).size).toBe(labels.length);
		for (const e of entry.operations!.errors) expect(e.message, e.code).toMatch(/[\u0600-\u06FF]/);

		const drawn = (id: string) => {
			const f = entry.fixtures.find((x) => x.id === id)!;
			const { container } = render(AnswerView, { props: f.props as { root: ViewNode } });
			return container;
		};
		const loaded = drawn('loaded');
		const waiting = drawn('waiting');
		const failed = drawn('failed');
		const empty = drawn('empty');
		const older = drawn('older');
		await settle();
		expect(within(loaded).getAllByRole('article')).toHaveLength(3);
		expect(within(loaded).getByRole('grid', { name: 'نوشته‌ها' })).toBeInTheDocument();
		expect(within(loaded).getAllByRole('row')).toHaveLength(6);
		expect(busy(waiting)).toHaveLength(1);
		expect(within(failed).getByRole('alert')).toHaveTextContent(AGENT.viewFailed);
		expect(within(failed).getByRole('button', { name: KIT.retry })).toBeInTheDocument();
		expect(within(empty).getByText(AGENT.viewEmptyTitle)).toBeInTheDocument();
		expect(within(older).getByRole('button', { name: AGENT.viewShow })).toBeInTheDocument();
		for (const other of [waiting, failed, empty, older]) expect(within(other).queryAllByRole('article')).toHaveLength(0);
	});
});
