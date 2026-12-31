import { beforeAll, expect, it } from 'vitest';
import type { ViewNode } from '$lib/api/views';
import { SCREENS } from '$lib/screens';
import { readRange } from './range';
import { REPORTS } from './reports';
import { warmViews } from '$lib/view/registry';

// Some tests look right after drawing: every view's code is here first, whichever test runs first.
beforeAll(async () => void (await warmViews()));

const bound = (n: ViewNode): string[] => [...(n.bind ? [n.bind.from] : []), ...(n.children ?? []).flatMap(bound)];
const routes = import.meta.glob('./*/+page.svelte', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
const hosted = Object.values(routes).flatMap((code) => /<ReportScreen screen="([^"]+)"/.exec(code)?.[1] ?? []) as (keyof typeof SCREENS)[];

// The host hands a document only the words it declares, so a misspelt name would
// leave a hole and say nothing: here it is found.
it('every word a report document declares is given by one of its reads, and by one only', () => {
	expect(hosted.length).toBeGreaterThanOrEqual(5);
	for (const screen of hosted) {
		const doc = SCREENS[screen];
		const reads = [...new Set(bound(doc.root))];
		const given = reads.flatMap((r) => Object.keys(REPORTS[r].args(null, readRange(new URLSearchParams()), false)));
		for (const name of Object.keys(doc.arguments)) expect(given.filter((g) => g === name), `${screen}: ${name}`).toHaveLength(1);
	}
});
