import { describe, expect, it } from 'vitest';
import { ICONS } from './components/icons';

/** The menu draws the regular weight: an icon without it leaves a gap before its word. */
const menus = import.meta.glob<string>('../routes/*/menu.ts', { query: '?raw', import: 'default', eager: true });

describe('menu icons', () => {
	it('all have the weight the menu draws', () => {
		const named = Object.values(menus).flatMap((m) => [...m.matchAll(/icon: '([a-z-]+)'/g)].map((x) => x[1]));
		expect(named.length).toBeGreaterThan(5);
		expect(named.filter((n) => !ICONS[n]?.weights.includes('regular'))).toEqual([]);
	});
});
