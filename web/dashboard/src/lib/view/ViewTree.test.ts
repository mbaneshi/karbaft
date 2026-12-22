import { render } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { CATALOG } from '$lib/components/catalog';
import type { ViewDefinition, ViewNode } from '$lib/api/views';
import served from '../../../e2e/fixtures/views.json';
import { apiReads } from './apiReads';
import { galleryReads } from './galleryReads';
import { givenReads, type ReadProvider, type RecordsSource } from './reads';
import ViewTree from './ViewTree.svelte';

// jsdom has no ResizeObserver (Svelte's bind:clientWidth uses it); charts fall back to 640 px.
globalThis.ResizeObserver ??= class {
	observe() {}
	unobserve() {}
	disconnect() {}
} as unknown as typeof ResizeObserver;

const VIEW_DEFS = served.views as unknown as ViewDefinition[];

const root = (...children: ViewNode[]): ViewNode => ({ id: '', type: 'view', children });

/** Lets loaders and promises settle. */
async function settle() {
	for (let i = 0; i < 5; i++) {
		await new Promise((r) => setTimeout(r, 10));
		await tick();
	}
}

/**
 * The drawing without Svelte's block markers, with the ids `$props.id()`
 * makes (`c1`, `c2`, …, a count over the whole test) numbered in order of
 * appearance.
 */
function html(el: HTMLElement): string {
	const seen = new Map<string, number>();
	// The markers are comments: they are removed as nodes from a copy of the
	// tree, so no markup is stripped by pattern.
	const copy = el.cloneNode(true) as HTMLElement;
	const walker = document.createTreeWalker(copy, NodeFilter.SHOW_COMMENT);
	const comments: Node[] = [];
	while (walker.nextNode()) comments.push(walker.currentNode);
	for (const c of comments) c.parentNode?.removeChild(c);
	return copy.innerHTML.replace(/(["\s#])c(\d+)(?=[-"\s])/g, (_, before: string, n: string) => {
		if (!seen.has(n)) seen.set(n, seen.size + 1);
		return `${before}id${seen.get(n)}`;
	});
}

afterEach(() => {
	vi.restoreAllMocks();
	document.body.innerHTML = '';
});

describe('ViewTree', () => {
	it('renders each fixture through its registered component', async () => {
		expect(VIEW_DEFS.length).toBe(10);
		for (const def of VIEW_DEFS) {
			const entry = CATALOG.find((e) => e.id === def.type);
			expect(entry, def.type).toBeTruthy();
			for (const f of def.fixtures) {
				const gallery = entry!.fixtures.find((g) => g.id === f.id);
				expect(gallery, `${def.type} ${f.id}`).toBeTruthy();
				const a = render(entry!.component, { props: gallery!.props });
				await settle();
				const want = html(a.container);
				a.unmount();
				document.body.innerHTML = '';
				const b = render(ViewTree, { props: { root: root(f.node), reads: galleryReads } });
				await settle();
				const got = html(b.container);
				b.unmount();
				document.body.innerHTML = '';
				expect(got, `${def.type} ${f.id}`).toBe(want);
			}
		}
	});

	it('an unknown type renders nothing and logs', () => {
		const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
		const { container } = render(ViewTree, { props: { root: root({ id: 'x', type: 'no-such' }), reads: galleryReads } });
		expect(html(container).trim()).toBe('');
		expect(warn).toHaveBeenCalledWith('view: unknown type', 'no-such');
	});

	it("a path takes the item's field", () => {
		const reads: ReadProvider = { ...galleryReads, item: () => ({ visitors: 7 }) };
		const node: ViewNode = {
			id: 'v',
			type: 'stat-card',
			props: { label: 'بازدیدکنندگان', value: '{{item.visitors}}', compare: false },
			bind: { from: 'bazdid.overview' }
		};
		const { container } = render(ViewTree, { props: { root: root(node), reads } });
		expect(container.textContent).toContain('۷');
	});

	it('givenReads answers at once from what the screen loaded', () => {
		const bind = { from: 'bazdid.overview' };
		const item = { visitors: 7 };
		const got = givenReads({ item }).item(bind);
		expect(got).toBe(item);
		expect(got instanceof Promise).toBe(false);
		expect(givenReads({}).item(bind)).toBeUndefined();
		const records = { entity: { label: 'x', labelPlural: 'x', columns: [], schema: { type: 'object', properties: {} }, commands: {} }, load: async () => ({ rows: [], next: null }) } as RecordsSource;
		expect(givenReads({ records }).records({ from: 'daftar.browse' })).toBe(records);
		expect(() => givenReads({}).records({ from: 'daftar.browse' })).toThrow('screen: no records given');
		expect(givenReads({ item }).items({ from: 'site.posts' })).toEqual([]);
		// the number is there in the first frame: nothing was fetched
		const node: ViewNode = {
			id: 'v',
			type: 'stat-card',
			props: { label: 'بازدیدکنندگان', value: '{{item.visitors}}', compare: false },
			bind
		};
		const { container } = render(ViewTree, { props: { root: root(node), reads: givenReads({ item }) } });
		expect(container.querySelector('[aria-busy="true"]')).toBeNull();
		expect(container.querySelector('article.stat')).toHaveTextContent('۷');
	});

	it('a repeat draws its child once per item', () => {
		const items = [{ title: 'یک' }, { title: 'دو' }, { title: 'سه' }];
		const reads: ReadProvider = { ...galleryReads, items: () => items };
		const node: ViewNode = {
			id: 'p',
			type: 'view-stack',
			bind: { from: 'site.posts', limit: 3 },
			children: [{ id: 'c', type: 'stat-card', props: { label: '{{item.title}}', value: 1, compare: false } }]
		};
		const { container } = render(ViewTree, { props: { root: root(node), reads } });
		const text = container.textContent ?? '';
		const at = items.map((i) => text.indexOf(i.title));
		expect(at.every((x) => x >= 0)).toBe(true);
		expect([...at].sort((x, y) => x - y)).toEqual(at);
	});

	it("a pending read shows the component's own loading state", () => {
		const reads: ReadProvider = { ...galleryReads, item: () => new Promise(() => {}) };
		const node: ViewNode = { id: 'r', type: 'report-panel', props: { title: 'گزارش', data: '{{item.visitors}}' }, bind: { from: 'bazdid.overview' } };
		const { container } = render(ViewTree, { props: { root: root(node), reads } });
		expect(container.querySelector('[aria-busy="true"]')).not.toBeNull();
	});

	it('a pending records read shows an accessible loading state', () => {
		const reads: ReadProvider = { ...galleryReads, records: () => new Promise(() => {}) };
		for (const type of ['list-detail', 'entity-form']) {
			const node: ViewNode = { id: type, type, bind: { from: 'daftar.browse', where: { table: 'sales' } } };
			const { container, unmount } = render(ViewTree, { props: { root: root(node), reads } });
			expect(container.querySelector('[aria-busy="true"]'), type).not.toBeNull();
			unmount();
		}
	});

	it('a failed repeat shows the error instead of drawing one child without an item', async () => {
		const reads: ReadProvider = { ...galleryReads, items: () => Promise.reject(new Error('فهرست خوانده نشد')) };
		const node: ViewNode = {
			id: 'failed-repeat',
			type: 'view-stack',
			bind: { from: 'site.posts', limit: 3 },
			children: [{ id: 'child', type: 'stat-card', props: { label: 'نباید دیده شود', value: 1, compare: false } }]
		};
		const { container } = render(ViewTree, { props: { root: root(node), reads } });
		await settle();
		expect(container.querySelector('[role="alert"]')).toHaveTextContent('فهرست خوانده نشد');
		expect(container).not.toHaveTextContent('نباید دیده شود');
	});

	it('shows a failed read instead of silently omitting the node', async () => {
		const reads: ReadProvider = { ...galleryReads, item: () => Promise.reject(new Error('خواندن داده نشد')) };
		const node: ViewNode = {
			id: 'failed',
			type: 'stat-card',
			props: { label: 'بازدیدکنندگان', value: '{{item.visitors}}', compare: false },
			bind: { from: 'bazdid.overview' }
		};
		const { container } = render(ViewTree, { props: { root: root(node), reads } });
		await settle();
		expect(container.querySelector('[role="alert"]')).toHaveTextContent('خواندن داده نشد');
	});

	it('apiReads calls the existing routes', async () => {
		const urls: string[] = [];
		const answer = (url: string): unknown => {
			if (url.startsWith('/v1/bazdid/overview'))
				return { range: { from: 'a', to: 'b' }, totals: { visitors: 1, views: 2, avg_seconds: 3, bounce_rate: 0 }, trend: [], previous: null };
			if (url === '/v1/daftar/tables')
				return { tables: [{ name: 't', class: 'entity', editable: false, entity_type: null, rows: 0, columns: [] }], hidden: [] };
			if (url === '/v1/auth/me') return { sub: 'u', username: 'u', perms: [] };
			if (url.startsWith('/v1/daftar/tables/t/rows')) return { rows: [], next: null };
			if (url.startsWith('/v1/sources/site.posts')) return { items: [{ title: 'x' }] };
			throw new Error(url);
		};
		vi.stubGlobal(
			'fetch',
			vi.fn(async (url: string) => {
				urls.push(url);
				return new Response(JSON.stringify(answer(url)), { status: 200, headers: { 'content-type': 'application/json' } });
			})
		);
		const reads = apiReads();
		const item = await reads.item({ from: 'bazdid.overview', where: { days: 14 } });
		expect(item?.visitors).toBe(1);
		expect(urls[0]).toMatch(/^\/v1\/bazdid\/overview\?from=\d{4}-\d{2}-\d{2}&to=\d{4}-\d{2}-\d{2}$/);
		const src = await reads.records({ from: 'daftar.browse', where: { table: 't' } });
		await src.load({ limit: 50, filters: [], columns: [] }, '');
		expect(urls.some((u) => u.startsWith('/v1/daftar/tables/t/rows'))).toBe(true);
		const items = await reads.items({ from: 'site.posts', limit: 3 });
		expect(items).toEqual([{ title: 'x' }]);
		expect(urls).toContain('/v1/sources/site.posts?limit=3');
		const known = [/^\/v1\/bazdid\/overview\?/, /^\/v1\/daftar\/tables$/, /^\/v1\/auth\/me$/, /^\/v1\/daftar\/tables\/t\/rows/, /^\/v1\/sources\/site\.posts/];
		for (const u of urls) expect(known.some((k) => k.test(u)), u).toBe(true);
		vi.unstubAllGlobals();
	});
});
