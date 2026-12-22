import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/core', async (orig) => ({ ...(await orig<typeof import('$lib/api/core')>()), request: vi.fn() }));

import { Problem } from '$lib/api';
import { chat } from '$lib/api/agent';
import { request } from '$lib/api/core';
import type { ViewNode } from '$lib/api/views';
import { problemMessage } from '$lib/messages';
import { AGENT } from '$lib/messages/agent';
import answer from '../../../e2e/fixtures/answer.json';
import { bindsOf, loadAnswer, loadedReads, readOnly } from './answer';
import { OVERVIEW } from './galleryReads';
import { bazdidItem, type Item, type ReadProvider, type RecordsSource } from './reads';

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
afterEach(() => vi.restoreAllMocks());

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
