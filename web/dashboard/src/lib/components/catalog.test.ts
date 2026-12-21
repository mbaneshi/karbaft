import { describe, expect, it } from 'vitest';
import { CATALOG } from './catalog';
import * as kit from './index';
import served from '../../../e2e/fixtures/views.json';
import type { ViewDefinition } from '$lib/api/views';
import { VIEWS } from '$lib/view/registry';

/**
 * Kit components with no catalog entry yet, each with its reason. A fixture
 * is plain props, so these wait for the fixture format to grow (#618).
 * This list may only shrink: a new kit component ships with its entry.
 */
const PENDING: Record<string, string> = {
	Dialog: 'visible only while open, over the whole page; a fixture cannot hold an open overlay yet',
	Sheet: 'as Dialog',
	Tooltip: 'needs a trigger that spreads the props it is handed, and shows only on hover or focus',
	Toaster: 'shows the toast store, not props',
	LanguageSwitch: 'reads and sets the language of the whole page',
	PageHeader: "renders the screen's h1, and a gallery page already has one"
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


/** The props a read supplies, per view type: not in a view node (the adapters'). */
const FROM_READ: Record<string, string[]> = {
	'list-detail': ['entity', 'load', 'loadRow', 'loadHistory', 'reveal', 'loadValue', 'run', 'link'],
	'entity-form': ['entity', 'run', 'id', 'version', 'value', 'title'],
	'data-table': ['columns', 'load', 'reveal']
};

/** Plain data: no function, no snippet. */
function plain(props: Record<string, unknown>, drop: string[]): Record<string, unknown> {
	return Object.fromEntries(Object.entries(props).filter(([k, v]) => typeof v !== 'function' && !drop.includes(k)));
}

describe('one catalogue for the public site and the dashboard (U10)', () => {
	const defs = served.views as unknown as ViewDefinition[];

	it('every view definition has one catalog entry and a renderer', () => {
		expect(defs.length).toBe(10);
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
				expect(f.node.props ?? {}, `${e.id} ${f.id}`).toEqual(plain(g.props, FROM_READ[e.id] ?? []));
			}
		}
	});
});
