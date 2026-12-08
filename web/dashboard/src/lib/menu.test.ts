import { describe, expect, it } from 'vitest';
import { allowed, buildMenu, isCurrent, routeMenus, type MenuContext, type MenuDecl } from './menu';
import type { EntityInfo, Group } from './types';

const ctx: MenuContext = {
	groups: [{ group: 'site', label: 'تنظیمات سایت' } as Group],
	entities: [{ type: 'note', label: 'یادداشت', label_plural: 'یادداشت‌ها' } as EntityInfo],
	perms: ['*:*']
};

describe('menu registry', () => {
	it('builds today\'s menu, in today\'s order, from the route files', () => {
		expect(buildMenu(routeMenus, ctx).map((e) => e.href)).toEqual([
			'/settings/site',
			'/e/note',
			'/agent',
			'/bazdid',
			'/outbox',
			'/files',
			'/daftar',
			'/end-users',
			'/usage',
			'/wallet',
			'/plans',
			'/account'
		]);
	});

	it('every top-level screen declares its menu entry in its own folder', () => {
		const pages = Object.keys(import.meta.glob('../routes/*/**/+page.svelte'));
		const folders = new Set(pages.map((p) => p.split('/')[2]));
		folders.delete('login'); // the sign-in page is outside the shell
		const declared = new Set(Object.keys(routeMenus).map((p) => p.split('/')[2]));
		for (const f of folders) expect(declared, `routes/${f}/menu.ts`).toContain(f);
	});

	it('a new screen joins the menu by adding its file, with no shared edit', () => {
		const demo: MenuDecl = { label: 'نمونه', href: '/demo', order: 45 };
		const hrefs = buildMenu({ ...routeMenus, '../routes/demo/menu.ts': demo }, ctx).map((e) => e.href);
		expect(hrefs.indexOf('/demo')).toBe(hrefs.indexOf('/bazdid') + 1);
	});

	it('hides entries the user lacks the permission for', () => {
		const gated: MenuDecl = { label: 'داده', href: '/data', order: 90, permission: 'data:query' };
		const decls = { x: gated };
		expect(buildMenu(decls, { ...ctx, perms: ['page:write'] })).toEqual([]);
		expect(buildMenu(decls, { ...ctx, perms: ['data:*'] })).toHaveLength(1);
		expect(buildMenu(decls, { ...ctx, perms: ['data:query'] })).toHaveLength(1);
		expect(allowed([], undefined)).toBe(true);
	});

	it('marks the current entry by path prefix, not by a sibling name', () => {
		const e = { label: '', href: '/e/note', order: 0 };
		expect(isCurrent(e, '/e/note')).toBe(true);
		expect(isCurrent(e, '/e/note/7')).toBe(true);
		expect(isCurrent(e, '/e/notes')).toBe(false);
	});
});
