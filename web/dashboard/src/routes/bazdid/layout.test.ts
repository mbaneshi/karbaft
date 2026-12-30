import { describe, expect, it } from 'vitest';
import source from '$lib/view/ViewTabs.svelte?raw';

// Brand v1.0: accent.default is saffron, a fill that fails as a thin line on
// ivory (1.70:1). The active-tab underline is a line, so it reads accent.edge.
describe('bazdid section tabs', () => {
	it('underline the active tab with accent.edge, never accent.default', () => {
		const rule = /\[aria-current='page'\]\s*\{([^}]*)\}/.exec(source)?.[1] ?? '';
		expect(rule).toContain('var(--color-accent-edge)');
		expect(source).not.toContain('--color-accent-default');
	});
});
