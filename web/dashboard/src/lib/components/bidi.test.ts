import { describe, expect, it } from 'vitest';

/**
 * The bidi rule is applied one way (#108): Latin identifiers, code and table
 * names in these screens go through `<Ltr>` (or `ltrText` for plain
 * strings), never a hand-written `<code>` or `dir="ltr"` span. Only form
 * controls whose content is Latin (the SQL box) set `dir="ltr"` themselves.
 */
const files = import.meta.glob(
	[
		'/src/routes/{e,agent,daftar,outbox,usage,wallet,account,login,studio}/**/*.svelte',
		'/src/lib/ChangesetCard.svelte',
		'/src/lib/Revisions.svelte'
	],
	{ query: '?raw', import: 'default', eager: true }
) as Record<string, string>;

describe('bidi rule', () => {
	it('covers the screens', () => {
		expect(Object.keys(files).length).toBeGreaterThan(8);
	});

	for (const [path, src] of Object.entries(files)) {
		it(`${path} isolates Latin text through Ltr`, () => {
			const markup = src.replace(/<script[\s\S]*?<\/script>|<style[\s\S]*?<\/style>/g, '');
			expect(markup, 'use <Ltr code text=…> instead of <code>').not.toMatch(/<code[\s>]/);
			for (const m of markup.matchAll(/<([a-z]+)\b[^>]*\bdir="ltr"/g)) {
				expect(['textarea', 'input'], `dir="ltr" on <${m[1]}>: use <Ltr>`).toContain(m[1]);
			}
		});
	}
});
