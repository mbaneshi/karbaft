import { describe, expect, it } from 'vitest';
import { build, flatten, outputs, resolveValue, toCss } from '../../../scripts/tokens.mjs';
import { cssVar, modes, vars } from './tokens';

describe('token generator', () => {
	it('resolves references through the primitive tier', () => {
		const prim = flatten({ color: { $type: 'color', a: { $value: '#ABCDEF' } } });
		expect(resolveValue('{color.a}', [prim])).toBe('#ABCDEF');
		expect(() => resolveValue('{color.nope}', [prim])).toThrow(/unknown token/);
		expect(toCss('dimension', { value: 0.5, unit: 'rem' })).toBe('0.5rem');
		expect(toCss('fontFamily', ['Vazirmatn', 'sans-serif'])).toBe("'Vazirmatn', sans-serif");
	});

	it('refuses a manifest that overrides an unknown semantic token', () => {
		const prim = { color: { $type: 'color', a: { $value: '#000000' } } };
		const sem = { color: { $type: 'color', text: { $value: '{color.a}' } } };
		const bad = { name: 'x', modes: { light: { color: { nope: { $value: '{color.a}' } } } } };
		expect(() => build(prim, sem, bad)).toThrow(/unknown semantic token color.nope/);
	});

	it('emits the dashboard CSS, its TS module, its JSON for the Rust gate and the site static CSS', () => {
		const out = outputs();
		expect(Object.keys(out).sort()).toEqual([
			'crates/server/assets/tokens/dashboard.json',
			'crates/server/assets/tokens/site.css',
			'themes/default/static/icons-more.svg',
			'themes/default/static/icons.svg',
			'web/dashboard/src/lib/components/icons.ts',
			'web/dashboard/src/lib/tokens/tokens.css',
			'web/dashboard/src/lib/tokens/tokens.ts'
		]);
		// Dark mode on the attribute the frame sets (PR #100 ruling 3).
		expect(out['web/dashboard/src/lib/tokens/tokens.css']).toContain(":root[data-mode='dark'] {");
		// The site CSS holds only roles the Rust derivation does not own.
		expect(out['crates/server/assets/tokens/site.css']).not.toMatch(/--color-|--radius-|--space-/);
	});

	it('has a complete dark mode', () => {
		expect(Object.keys(modes.dark).sort()).toEqual(Object.keys(modes.light).sort());
		expect(modes.dark['color.surface.page']).not.toBe(modes.light['color.surface.page']);
	});

	it('the dashboard manifest carries brand v1.0 colours', () => {
		expect(modes.light['color.surface.inverse']).toBe('#006b70');
		expect(modes.light['color.surface.page']).toBe('#fff8ed');
		expect(modes.dark['color.surface.page']).toBe('#0a181d');
		expect(cssVar('color.state.danger')).toBe('var(--color-state-danger)');
		expect(Object.keys(vars).every((k) => k in modes.light)).toBe(true);
	});
});
