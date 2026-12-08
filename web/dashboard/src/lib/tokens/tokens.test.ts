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

	it('emits the dashboard CSS, its TS module and the customer default CSS', () => {
		const out = outputs();
		expect(Object.keys(out).sort()).toEqual([
			'crates/server/assets/tokens/customer-default.css',
			'web/dashboard/src/lib/tokens/tokens.css',
			'web/dashboard/src/lib/tokens/tokens.ts'
		]);
	});

	it('the dashboard manifest keeps today\'s colours', () => {
		expect(modes.light['color.surface.inverse']).toBe('#16235a');
		expect(modes.light['color.surface.page']).toBe('#f6f7fb');
		expect(cssVar('color.state.danger')).toBe('var(--color-state-danger)');
		expect(Object.keys(vars).every((k) => k in modes.light)).toBe(true);
	});
});
