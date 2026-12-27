import { describe, expect, it } from 'vitest';
import { buildMenu, routeMenus } from '$lib/menu';
import fixture from '../../../e2e/fixtures/settings.json';
import type { EntityInfo, Group } from '$lib/types';
import { cssName, frameDoc, themeVars } from './preview';

describe('menu icons (#107)', () => {
	it('every entry has its own icon', () => {
		const groups = fixture.schema.groups as unknown as Group[];
		const schemas = { page: { 'x-icon': 'file' }, post: { 'x-icon': 'article' }, faq_item: { 'x-icon': 'question' }, lead: { 'x-icon': 'address-book', 'x-section': 'audience' } } as Record<string, object>;
		const entities = Object.entries(schemas).map(([type, schema]) => ({ type, label: type, label_plural: type, schema })) as EntityInfo[];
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

describe('preview frame document (note 31)', () => {
	const page = '<!doctype html>\n<html lang="fa" dir="rtl">\n<head>\n<meta charset="utf-8"></head><body><a href="/x">x</a></body></html>';

	it('forces the colour mode on <html> and aims links at a refused new tab', () => {
		const doc = frameDoc(page, 'dark');
		expect(doc).toContain('<html data-color-mode="dark" lang="fa" dir="rtl">');
		expect(doc).toContain('<head><base target="_blank">');
		expect(doc.indexOf('<base')).toBeLessThan(doc.indexOf('<meta'));
	});

	it('keeps the mode a pinned site carries', () => {
		const pinned = page.replace('<html lang="fa"', '<html data-color-mode="dark" lang="fa"');
		const doc = frameDoc(pinned, 'light');
		expect(doc).toContain('<html data-color-mode="dark" lang="fa" dir="rtl">');
		expect(doc).not.toContain('data-color-mode="light"');
	});

	it('takes the page\'s scripts out (the sandbox runs none)', () => {
		const doc = frameDoc('<html><head><script data-site-mode>try{}catch(e){}</script></head><body><p>x</p><SCRIPT src="/s.js"></SCRIPT></body></html>', 'light');
		expect(doc).not.toMatch(/<script/i);
		expect(doc).toContain('<p>x</p>');
	});

	it('copes with a document without a head', () => {
		expect(frameDoc('<p>x</p>', 'light')).toBe('<base target="_blank"><p>x</p>');
	});
});
