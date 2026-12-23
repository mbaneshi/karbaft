import { describe, expect, it } from 'vitest';
import { buildMenu, routeMenus, type MenuContext } from './menu';
import ROLES from './roles.json';

/**
 * Every screen a narrower role is offered, and so every screen it is not: a
 * new menu entry without a permission fails here. `roles.json` is checked
 * against the server's lists by `crates/server/tests/roles.rs`.
 */
const types = ['page', 'post', 'faq_item', 'lead', 'booking', 'service', 'crm_contact', 'crm_opportunity', 'crm_outreach_draft', 'shop_product', 'shop_category', 'shop_request'];
const entities = types.map((type) => ({ type, label: type, label_plural: type }));
const menuFor = (perms: string[]) =>
	buildMenu(routeMenus, { groups: [], entities, perms, controlRoom: true, modules: ['mcp'] } as unknown as MenuContext)
		.map((e) => e.href)
		.sort();

describe('the two roles', () => {
	it('offers a secretary requests, customers, appointments and orders', () => {
		expect(menuFor(ROLES.secretary)).toEqual(
			['/', '/guide', '/inbox', '/account', '/appointments', '/crm', '/end-users', '/e/lead', '/e/booking', '/e/service', '/e/crm_contact', '/e/crm_opportunity', '/sales', '/shop', '/shop/categories', '/shop/requests', '/e/faq_item'].sort()
		);
	});

	it('offers a writer pages, posts and pictures', () => {
		expect(menuFor(ROLES.writer)).toEqual(['/', '/guide', '/inbox', '/account', '/files', '/e/page', '/e/post', '/e/faq_item'].sort());
	});

	it('offers a role with one permission only that entry beside everyone\'s own', () => {
		expect(menuFor(['faq_item:read'])).toEqual(['/', '/guide', '/inbox', '/account', '/e/faq_item'].sort());
	});
});
