import { describe, expect, it } from 'vitest';
import { CATALOG, fixtureAttrs, fixtureView, type CatalogEntry, type Fixture } from './catalog';
import * as kit from './index';
import served from '../../../e2e/fixtures/views.json';
import type { ViewDefinition } from '$lib/api/views';
import { VIEWS } from '$lib/view/registry';

/**
 * Kit components with no catalog entry yet, each with its reason.
 * This list may only shrink: a new kit component ships with its entry.
 */
const PENDING: Record<string, string> = {
	PageHeader:
		"renders the screen's one h1 (and its screen guide). Every gallery page already renders a PageHeader as its own title, so a fixture would put a second h1 on the page; the component has no prop to render a lower heading, and adding one would change what real screens can render"
};

describe('the kit and the catalog (FD-27)', () => {
	const described = new Set<unknown>(CATALOG.map((e) => e.component));
	const components = Object.entries(kit).filter(([, v]) => typeof v === 'function');

	it('every kit component has a catalog entry, or a stated reason why not yet', () => {
		expect(components.length).toBeGreaterThan(20);
		for (const [name, component] of components) {
			if (name in PENDING) continue;
			expect(described.has(component), `${name} is exported by the kit and has no *.catalog.ts`).toBe(true);
		}
	});

	it('the pending list holds only kit components that still lack an entry', () => {
		const byName = new Map(components);
		for (const name of Object.keys(PENDING)) {
			expect(byName.has(name), `${name} is not a kit component`).toBe(true);
			expect(described.has(byName.get(name)), `${name} has an entry now: take it out of PENDING`).toBe(false);
		}
	});
});

describe('fixtures: story and overlay (#618)', () => {
	const fixtures = CATALOG.flatMap((e) => e.fixtures.map((f) => [e, f] as const));
	const plain: Fixture = { id: 'a', label: 'الف', props: { x: 1 } };
	const fake = { component: function Real() {} } as unknown as CatalogEntry;
	const Story = function Story() {} as unknown as NonNullable<Fixture['story']>;

	it('a plain fixture renders the component, with only data-fixture on its section', () => {
		expect(fixtureView(fake, plain)).toBe(fake.component);
		expect(fixtureAttrs(plain)).toEqual({ 'data-fixture': 'a' });
	});

	it('a story replaces the component in the gallery, not in the entry', () => {
		expect(fixtureView(fake, { ...plain, story: Story })).toBe(Story);
		expect(fixtureAttrs({ ...plain, story: Story })).toEqual({ 'data-fixture': 'a' });
	});

	it('an overlay fixture is marked with how it opens; press by default', () => {
		expect(fixtureAttrs({ ...plain, story: Story, overlay: true })).toEqual({ 'data-fixture': 'a', 'data-overlay': 'press' });
		expect(fixtureAttrs({ ...plain, story: Story, overlay: true, opensOn: 'focus' })).toEqual({ 'data-fixture': 'a', 'data-overlay': 'focus' });
	});

	it('every overlay fixture has a story, and only overlays say how they open', () => {
		for (const [e, f] of fixtures) {
			if (f.overlay) expect(f.story, `${e.id}/${f.id} is an overlay with no story`).toBeTypeOf('function');
			if (f.opensOn) expect(f.overlay, `${e.id}/${f.id} has opensOn but is no overlay`).toBe(true);
		}
	});

	it('fixture ids are unique within each entry', () => {
		for (const e of CATALOG) expect(new Set(e.fixtures.map((f) => f.id)).size, e.id).toBe(e.fixtures.length);
	});
});

/** The props a read supplies, per view type: not in a view node (the adapters'). */
const FROM_READ: Record<string, string[]> = {
	'list-detail': ['entity', 'load', 'loadRow', 'loadHistory', 'reveal', 'loadValue', 'run', 'link'],
	'entity-form': ['entity', 'run', 'id', 'version', 'value', 'title'],
	'data-table': ['columns', 'load', 'reveal']
};

/** Plain data: no function, no snippet. */
function plainProps(props: Record<string, unknown>, drop: string[]): Record<string, unknown> {
	return Object.fromEntries(Object.entries(props).filter(([k, v]) => typeof v !== 'function' && !drop.includes(k)));
}

describe('one catalogue for the public site and the dashboard (U10)', () => {
	const defs = served.views as unknown as ViewDefinition[];

	it('every view definition has one catalog entry and a renderer', () => {
		expect(defs.length).toBe(22);
		for (const v of defs) {
			const entries = CATALOG.filter((e) => e.definition === v.type);
			expect(entries.length, v.type).toBe(1);
			expect(entries[0].id).toBe(v.type);
			expect(VIEWS[v.type], v.type).toBeTruthy();
		}
		expect(Object.keys(VIEWS).sort()).toEqual(defs.map((v) => v.type).sort());
		for (const e of CATALOG) {
			if (e.definition) expect(defs.some((v) => v.type === e.definition), e.id).toBe(true);
			expect(!!e.props !== !!e.definition, `${e.id}: props or definition, never both or neither`).toBe(true);
		}
	});

	it('each view fixture equals its gallery fixture', () => {
		for (const e of CATALOG.filter((x) => x.definition)) {
			const v = defs.find((d) => d.type === e.definition)!;
			expect(v.fixtures.map((f) => f.id), e.id).toEqual(e.fixtures.map((f) => f.id));
			for (const f of v.fixtures) {
				const g = e.fixtures.find((x) => x.id === f.id)!;
				if (e.component === CATALOG.find((x) => x.id === 'view-stack')?.component) {
					expect(g.props.node, `${e.id} ${f.id}`).toEqual(f.node);
					continue;
				}
				expect(f.node.props ?? {}, `${e.id} ${f.id}`).toEqual(plainProps(g.props, FROM_READ[e.id] ?? []));
			}
		}
	});
});
