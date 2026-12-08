import { describe, expect, it } from 'vitest';
import { buildMenu, routeMenus } from '$lib/menu';
import fixture from '../../../e2e/fixtures/settings.json';
import type { EntityInfo, Group } from '$lib/types';
import { cssName, themeVars } from './preview';

describe('menu icons (#107)', () => {
	it('every entry has its own icon', () => {
		const groups = fixture.schema.groups as unknown as Group[];
		const entities = ['page', 'post', 'faq_item', 'lead'].map((type) => ({ type, label: type, label_plural: type })) as EntityInfo[];
		const menu = buildMenu(routeMenus, { groups, entities, perms: ['*:*'] }).filter((e) => !e.href.startsWith('/dev-kit'));
		const icons = menu.map((e) => e.icon);
		expect(icons.every(Boolean)).toBe(true);
		expect(new Set(icons).size).toBe(icons.length);
		expect(icons).not.toContain('table');
		expect(icons.filter((i) => i === 'settings')).toEqual([]);
	});
});

describe('theme preview tokens', () => {
	it('maps token names the way the Rust css_name does', () => {
		expect(cssName('color.text.brand')).toBe('--color-text-brand');
		expect(cssName('font.heading-weight')).toBe('--font-heading-weight');
	});

	it('scopes one mode of the server answer, unchanged', () => {
		const d = fixture.derive.firouzeh;
		const css = themeVars(d, 'dark');
		expect(css).toContain(`--color-surface-page: ${d.modes.dark['color.surface.page']}`);
		expect(css).toContain(`--radius-control: ${d.statics['radius.control']}`);
		expect(css.startsWith('color-scheme: dark')).toBe(true);
	});
});
