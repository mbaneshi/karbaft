import { describe, expect, it } from 'vitest';
import { allowed, buildMenu, currentEntry, groupMenu, isCurrent, routeMenus, type MenuContext, type MenuDecl } from './menu';
import type { EntityInfo, Group } from './types';
import { entityIcon, entitySection } from '../routes/e/menu';
import { AGENT } from './messages/agent';

const SCHEMAS = { page: { 'x-icon': 'file' }, post: { 'x-icon': 'article' }, faq_item: { 'x-icon': 'question' }, lead: { 'x-icon': 'address-book', 'x-section': 'audience' } } as Record<string, object>;

const ctx: MenuContext = {
	groups: [{ group: 'site', label: 'نام و شعار سایت' } as Group],
	entities: [{ type: 'note', label: 'یادداشت', label_plural: 'یادداشت‌ها' } as EntityInfo],
	perms: ['*:*'],
	controlRoom: true,
	currency: 'IRR'
};

describe('menu registry', () => {
	it('builds today\'s menu, in today\'s order, from the route files', () => {
		expect(buildMenu(routeMenus, ctx).map((e) => e.href)).toEqual([
			'/',
			'/guide',
			'/settings/site',
			'/languages',
			'/translations',
			'/e/note',
			'/inbox',
			'/agent',
			'/bazdid',
			'/overview',
			'/outbox',
			'/files',
			'/daftar',
			'/modules',
			'/end-users',
			'/fleet',
			'/usage',
			'/fleet/requests',
			'/wallet',
			'/plans',
			'/colleagues',
			'/account'
		]);
	});

	it('every top-level screen declares its menu entry in its own folder', () => {
		const pages = Object.keys(import.meta.glob('../routes/*/**/+page.svelte'));
		const folders = new Set(pages.map((p) => p.split('/')[2]));
		folders.delete('login'); // the sign-in page is outside the shell
		folders.delete('setup'); // so is the owner's first-password page
		const declared = new Set(Object.keys(routeMenus).map((p) => p.split('/')[2]));
		for (const f of folders) expect(declared, `routes/${f}/menu.ts`).toContain(f);
	});

	it('a new screen joins the menu by adding its file, with no shared edit', () => {
		const demo: MenuDecl = { label: 'نمونه', href: '/demo', order: 45 };
		const hrefs = buildMenu({ ...routeMenus, '../routes/demo/menu.ts': demo }, ctx).map((e) => e.href);
		expect(hrefs.indexOf('/demo')).toBe(hrefs.indexOf('/bazdid') + 1);
	});

	it('the rial-only screens wait for a site known to be rial, and never guess', () => {
		const rialOnly = ['/wallet', '/usage', '/plans'];
		const hrefs = (c: MenuContext) => buildMenu(routeMenus, c).map((e) => e.href);
		const withCharges: MenuContext = { ...ctx, entities: [...ctx.entities, { type: 'charges_building', label: 'x', label_plural: 'x' } as EntityInfo] };
		for (const h of [...rialOnly, '/charges']) expect(hrefs(withCharges), h).toContain(h);
		for (const currency of ['EUR', 'USD', '', undefined]) {
			const here = hrefs({ ...withCharges, currency });
			for (const h of [...rialOnly, '/charges']) expect(here, `${h} on ${currency}`).not.toContain(h);
			// What does not count in rial stays.
			expect(here).toContain('/modules');
		}
	});

	it('a locked module keeps its way to be bought only on a rial site', () => {
		const locked = [{ id: 'shop', label: 'فروشگاه' }];
		const hrefs = (c: MenuContext) => buildMenu(routeMenus, c).map((e) => e.href);
		expect(hrefs({ ...ctx, locked })).toContain('/modules#module-shop');
		expect(hrefs({ ...ctx, locked, currency: 'EUR' })).not.toContain('/modules#module-shop');
		expect(hrefs({ ...ctx, locked, currency: undefined })).not.toContain('/modules#module-shop');
	});

	it('shows the fleet page only on the control room, and only with fleet:read', () => {
		const hrefs = (c: MenuContext) => buildMenu(routeMenus, c).map((e) => e.href);
		expect(hrefs(ctx)).toContain('/fleet');
		expect(hrefs({ ...ctx, controlRoom: false })).not.toContain('/fleet');
		expect(hrefs({ ...ctx, controlRoom: undefined })).not.toContain('/fleet');
		expect(hrefs({ ...ctx, perms: ['page:*'] })).not.toContain('/fleet');
		expect(hrefs({ ...ctx, perms: ['fleet:read'] })).toContain('/fleet');
		// Making demos needs its own grant (owner only today).
		expect(hrefs({ ...ctx, perms: ['fleet:read'] })).not.toContain('/fleet/requests');
		expect(hrefs({ ...ctx, controlRoom: false })).not.toContain('/fleet/requests');
	});

	it('drops the assistant where it does not answer, keeping only the way to earlier conversations', () => {
		const entry = (c: MenuContext) => buildMenu(routeMenus, c).find((e) => e.href === '/agent');
		expect(entry({ ...ctx, assistant: false })).toBeUndefined();
		expect(entry({ ...ctx, assistant: false, pastChats: true })?.label).toBe(AGENT.past);
		expect(entry({ ...ctx, assistant: true })?.label).toBe(AGENT.nav);
	});

	it('no two static or control-room entries share an order', () => {
		const orders = buildMenu(routeMenus, { ...ctx, groups: [], entities: [] })
			.filter((e) => e.href !== '/')
			.map((e) => e.order);
		expect(new Set(orders).size).toBe(orders.length);
	});

	it('hides entries the user lacks the permission for', () => {
		const gated: MenuDecl = { label: 'داده', href: '/data', order: 90, permission: 'data:query' };
		const decls = { x: gated };
		expect(buildMenu(decls, { ...ctx, perms: ['page:write'] })).toEqual([]);
		expect(buildMenu(decls, { ...ctx, perms: ['data:*'] })).toHaveLength(1);
		expect(buildMenu(decls, { ...ctx, perms: ['data:query'] })).toHaveLength(1);
		expect(allowed([], undefined)).toBe(true);
	});

	it('groups the menu into sections, in section order, leaving empty ones out', () => {
		const full: MenuContext = {
			...ctx,
			groups: ['site', 'theme', 'chrome', 'brain', 'notify', 'shop'].map((g) => ({ group: g, label: g }) as Group),
			// Icon and section come from each entity's schema, as the server sends them.
			entities: Object.entries(SCHEMAS).map(([t, schema]) => ({ type: t, label: t, label_plural: t, schema }) as EntityInfo)
		};
		const sections = groupMenu(buildMenu(routeMenus, full)).map((s) => [s.id, s.items.map((e) => e.href)]);
		expect(sections).toEqual([
			['home', ['/', '/guide']],
			['site', ['/settings/site', '/settings/theme', '/settings/chrome', '/settings/shop', '/languages', '/translations']],
			['content', ['/e/page', '/e/post', '/e/faq_item', '/files']],
			['assistant', ['/inbox', '/agent', '/settings/brain']],
			['audience', ['/e/lead', '/bazdid', '/end-users']],
			['money', ['/usage', '/wallet', '/plans']],
			['control', ['/fleet', '/fleet/requests']],
			['system', ['/overview', '/outbox', '/settings/notify', '/daftar', '/modules', '/colleagues', '/account']]
		]);
		expect(groupMenu([{ label: 'x', href: '/x', order: 1 }]).map((s) => s.id)).toEqual(['system']);
		// Sections are named for what the owner is doing (founder, 2026-12-17).
		expect(groupMenu(buildMenu(routeMenus, full)).map((s) => s.label)).toEqual([
			'خانه', 'ظاهر سایت', 'نوشته‌ها و صفحه‌ها', 'دستیار', 'مشتری‌ها', 'درآمد و هزینه', 'کارگاه کاربافت', 'تنظیمات و ابزار'
		]);
	});

	it('gathers booking into one «نوبت‌دهی» section: the day view first, rare screens folded (#366)', () => {
		const ent = (type: string, schema: object) => ({ type, label: type, label_plural: type, schema }) as EntityInfo;
		const booking = { 'x-section': 'booking' };
		const entities = [
			ent('location', { ...booking, 'x-menu-order': 26, 'x-menu-advanced': true }),
			ent('service', { ...booking, 'x-menu-order': 24 }),
			ent('provider', { ...booking, 'x-menu-order': 23 }),
			ent('availability_rule', { ...booking, 'x-menu-order': 25 }),
			ent('booking', { ...booking, 'x-menu': false }),
			ent('booking_settings', { ...booking, 'x-menu': false })
		];
		const sections = groupMenu(buildMenu(routeMenus, { ...ctx, entities }));
		const s = sections.find((x) => x.id === 'booking');
		expect(s?.items.map((e) => [e.href, e.advanced === true])).toEqual([
			['/appointments', false],
			['/appointments/closed', false],
			['/e/provider', false],
			['/e/service', false],
			['/e/availability_rule', false],
			['/e/location', true],
			['/appointments/settings', true]
		]);
		// One list of bookings: the entity list is reached from the day view.
		const all = sections.flatMap((x) => x.items.map((e) => e.href));
		expect(all).not.toContain('/e/booking');
		expect(all).not.toContain('/e/booking_settings');
		expect(sections.map((x) => x.id).indexOf('booking')).toBe(1);
	});

	it('gathers the shop into one «فروشگاه» section; its screens stand in for the generic lists of its types', () => {
		const ent = (type: string, schema: object = {}) => ({ type, label: type, label_plural: type, schema }) as EntityInfo;
		const shop = [ent('shop_category'), ent('shop_product'), ent('shop_request', { 'x-section': 'audience' })];
		const sections = groupMenu(buildMenu(routeMenus, { ...ctx, entities: [...ctx.entities, ...shop] }));
		expect(sections.find((x) => x.id === 'shop')?.items.map((e) => e.href)).toEqual(['/shop', '/shop/categories', '/shop/requests']);
		expect(sections.find((x) => x.id === 'shop')?.label).toBe('فروشگاه');
		const all = sections.flatMap((x) => x.items.map((e) => e.href));
		for (const t of ['shop_category', 'shop_product', 'shop_request']) expect(all).not.toContain(`/e/${t}`);
		// Other types keep their generic list.
		expect(all).toContain('/e/note');
		// The shop module off (none of its types sent): no shop section at all.
		expect(groupMenu(buildMenu(routeMenus, ctx)).map((x) => x.id)).not.toContain('shop');
		// Only the types that are on get a screen.
		const some = buildMenu(routeMenus, { ...ctx, entities: [ent('shop_product')] }).map((e) => e.href);
		expect(some).toContain('/shop');
		expect(some).not.toContain('/shop/requests');
	});

	it('puts orders first in the shop, with their count only for who may ask it; how orders are paid is in sight', () => {
		const ent = (type: string) => ({ type, label: type, label_plural: type, schema: {} }) as EntityInfo;
		const entities = ['shop_product', 'shop_order', 'shop_payment_claim', 'shop_delivery_method', 'shop_settings'].map(ent);
		const at = (perms: string[]) => buildMenu(routeMenus, { ...ctx, perms, entities }).filter((e) => e.section === 'shop');
		const all = at(['*:*']);
		expect(all.map((e) => e.href)).toEqual(['/shop/orders', '/shop', '/shop/delivery', '/shop/settings']);
		expect(all[0].count).toBeDefined();
		expect(all[3].advanced).toBeFalsy();
		expect(at(['shop_order:read'])[0].count).toBeUndefined();
		expect(at(['shop_product:read']).map((e) => e.href)).not.toContain('/shop/orders');
		const hrefs = buildMenu(routeMenus, { ...ctx, perms: ['*:*'], entities }).map((e) => e.href);
		for (const e of entities) expect(hrefs).not.toContain(`/e/${e.type}`);
	});

	it('an entry leaves the menu only while the screen that replaces it is visible', () => {
		const list: MenuDecl = { label: 'فهرست', href: '/e/thing', order: 20 };
		const screen: MenuDecl = { label: 'صفحه', href: '/things', order: 21, permission: 'thing:read', replaces: ['/e/thing'] };
		const hrefs = (perms: string[]) => buildMenu({ a: list, b: screen }, { ...ctx, perms }).map((e) => e.href);
		expect(hrefs(['*:*'])).toEqual(['/things']);
		expect(hrefs(['page:read'])).toEqual(['/e/thing']);
	});

	it('the current entry is the deepest one holding the page', () => {
		const entries = [
			{ label: 'a', href: '/appointments', order: 22 },
			{ label: 'b', href: '/appointments/settings', order: 27 }
		];
		expect(currentEntry(entries, '/appointments/settings')?.href).toBe('/appointments/settings');
		expect(currentEntry(entries, '/appointments')?.href).toBe('/appointments');
		expect(currentEntry(entries, '/wallet')).toBeUndefined();
		// A product's form is under «کالاها»; a category's under «دسته‌های کالا».
		const shop = [
			{ label: 'p', href: '/shop', order: 34 },
			{ label: 'c', href: '/shop/categories', order: 35 }
		];
		expect(currentEntry(shop, '/shop/products/new')?.href).toBe('/shop');
		expect(currentEntry(shop, '/shop/categories/c1')?.href).toBe('/shop/categories');
	});

	it("takes an entity's icon and section from its schema, else a folder under content", () => {
		const e = (schema: object) => ({ type: 'deal', label: 'd', label_plural: 'd', title_field: 't', schema }) as EntityInfo;
		expect([entityIcon(e({ 'x-icon': 'chart' })), entitySection(e({ 'x-section': 'money' }))]).toEqual(['chart', 'money']);
		expect([entityIcon(e({})), entitySection(e({ 'x-section': 'nowhere' }))]).toEqual(['folder', 'content']);
	});

	it('lists one entry per address, even when two declarations name it (polish note 5)', () => {
		const faq = { label: 'پرسش‌های متداول', href: '/e/faq_item', order: 20 };
		expect(buildMenu({ a: faq, b: { ...faq } }, ctx)).toHaveLength(1);
	});

	it('marks the current entry by path prefix, not by a sibling name', () => {
		const e = { label: '', href: '/e/note', order: 0 };
		expect(isCurrent(e, '/e/note')).toBe(true);
		expect(isCurrent(e, '/e/note/7')).toBe(true);
		expect(isCurrent(e, '/e/notes')).toBe(false);
		const home = { label: '', href: '/', order: 0 };
		expect(isCurrent(home, '/')).toBe(true);
		expect(isCurrent(home, '')).toBe(true);
		expect(isCurrent(home, '/wallet')).toBe(false);
	});
});
