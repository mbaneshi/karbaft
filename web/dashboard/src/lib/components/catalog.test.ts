import { describe, expect, it } from 'vitest';
import { CATALOG } from './catalog';
import * as kit from './index';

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
