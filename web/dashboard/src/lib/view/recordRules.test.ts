import { describe, expect, it } from 'vitest';

const SOURCES = import.meta.glob(['/src/**/*.{svelte,ts}', '!/src/**/*.test.ts', '!/src/lib/view/recordRules.ts'], { query: '?raw', eager: true, import: 'default' }) as Record<string, string>;
const users = (mark: RegExp) =>
	Object.entries(SOURCES)
		.filter(([, source]) => mark.test(source))
		.map(([file]) => file.replace('/src/routes/', ''))
		.sort();

/**
 * Code of a page's own handed to a record view is not seen in its document, so
 * the pages that give some are named here: one more is a decision, not a habit.
 */
describe('record rules', () => {
	it('are set by one component, drawn by these pages alone', () => {
		expect(users(/setRecordRules\(/)).toEqual(['shop/DrawnRecord.svelte']);
		expect(users(/<DrawnRecord\b/)).toEqual(['shop/categories/[id]/+page.svelte', 'shop/delivery/[id]/+page.svelte', 'shop/products/[id]/+page.svelte', 'shop/settings/+page.svelte']);
	});
});
