import { describe, expect, it } from 'vitest';
import { lintAll, lintCss, svelteStyles } from '../../../scripts/style-lint.mjs';

const whys = (css: string) => lintCss(css).map((f: { why: string }) => f.why);

describe('style lint (no hard-coded colour, size or radius)', () => {
	it('flags colour literals, literal radii and font sizes, the touch size and stand-ins', () => {
		expect(whys('a { color: #fff; }')[0]).toMatch(/colour literal/);
		expect(whys('a { background: rgb(0 0 0 / 0.5); }')[0]).toMatch(/colour literal/);
		expect(whys('a { border: 1px solid white; }')[0]).toMatch(/named colour/);
		expect(whys('a { border-radius: 4px; }')[0]).toMatch(/radius/);
		expect(whys('a { font-size: 13px; }')[0]).toMatch(/font size/);
		expect(whys('a { min-block-size: 44px; }')[0]).toMatch(/touch/);
		expect(whys('a { color: var(--kit-color-text-muted); }')[0]).toMatch(/stand-in/);
	});

	it('accepts tokens and geometric values', () => {
		expect(
			whys(`a {
				color: var(--color-text-default);
				background: color-mix(in srgb, var(--tone) 13%, var(--color-surface-raised));
				border-radius: 50%;
				border-top-left-radius: calc(var(--radius-control) - 2px);
				font-size: var(--font-size-sm);
				white-space: nowrap;
				min-block-size: var(--size-touch);
			}`)
		).toEqual([]);
	});

	it('reads style blocks and attributes of Svelte files with line numbers', () => {
		const parts = svelteStyles('<div style="color: red"></div>\n<style>\n.a { color: blue; }\n</style>');
		expect(parts.map((p: { line: number }) => p.line).sort()).toEqual([1, 2]);
	});

	it('the dashboard source is clean', () => {
		expect(lintAll()).toEqual([]);
	});
});
