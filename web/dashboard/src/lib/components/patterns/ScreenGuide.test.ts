import { fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { buildMenu, routeMenus } from '$lib/menu';
import type { EntityInfo, Group } from '$lib/types';
import { GUIDES, guideFor } from '$lib/messages/guides';
import ScreenGuide from './ScreenGuide.svelte';

const text = { why: 'چرا این صفحه', example: 'یک نمونه', steps: ['گام یک', 'گام دو', 'گام سه'] as [string, string, string] };

afterEach(() => {
	vi.restoreAllMocks();
	localStorage.clear();
});

describe('screen guides', () => {
	it('finds a guide by address, and none for an unknown screen', () => {
		expect(guideFor('/e/lead')).toBe(GUIDES['/e/lead']);
		expect(guideFor('/')).toBeTruthy();
		expect(guideFor('/nope')).toBeNull();
		expect(guideFor('/e/page/p1')).toBeNull();
	});

	it('has a guide for every menu screen', () => {
		const entities = 'page post faq_item lead kb_source crm_business crm_contact crm_opportunity crm_activity shop_category shop_product shop_request location service provider provider_service resource_pool resource_unit service_requirement availability_rule availability_override booking booking_settings fleet_customer_site fleet_site_request'
			.split(' ')
			.map((type) => ({ type, label: type, label_plural: type, schema: {} }) as unknown as EntityInfo);
		const groups = ['site', 'theme', 'chrome', 'brain', 'notify'].map((group) => ({ group, label: group }) as Group);
		const entries = buildMenu(routeMenus, { entities, groups, perms: ['*:*'], controlRoom: true });
		expect(entries.filter((e) => !e.href.startsWith('/dev-kit') && !guideFor(e.href)).map((e) => e.href)).toEqual([]);
	});

	it('is one line until asked, then explains why, an example and three steps, and is gone once read', async () => {
		const first = render(ScreenGuide, { path: '/x', text });
		expect(screen.queryByText(text.why)).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: 'این صفحه چیست؟' }));
		expect(screen.getByText(text.why)).toBeTruthy();
		expect(screen.getByText(text.example)).toBeTruthy();
		expect(screen.getAllByRole('listitem')).toHaveLength(3);
		await fireEvent.click(screen.getByRole('button', { name: 'فهمیدم' }));
		expect(screen.queryByText(text.why)).toBeNull();
		first.unmount();
		render(ScreenGuide, { path: '/x', text });
		expect(screen.queryByText(text.why)).toBeNull();
		expect(screen.queryByRole('button')).toBeNull();
	});

	it('gives the focus back to the page when its button goes', async () => {
		const main = document.body.appendChild(Object.assign(document.createElement('main'), { id: 'main', tabIndex: -1 }));
		render(ScreenGuide, { path: '/f', text, folded: false });
		await fireEvent.click(screen.getByRole('button', { name: 'فهمیدم' }));
		expect(main).toHaveFocus();
		main.remove();
	});

	it('says how the list relates to the others, and does not repeat the line the header shows (#177)', () => {
		render(ScreenGuide, { path: '/z', folded: false, text: { ...text, related: 'به کسب‌وکار وصل است' }, shown: text.why });
		expect(screen.getByText('به کسب‌وکار وصل است')).toBeTruthy();
		expect(screen.queryByText(text.why)).toBeNull();
		expect(screen.getAllByRole('listitem')).toHaveLength(3);
	});

	it('carries the plain-language copy of the customer screens (#177)', () => {
		for (const path of ['/e/crm_business', '/e/crm_contact', '/e/crm_opportunity', '/e/crm_activity', '/crm']) {
			expect(GUIDES[path].related, path).toBeTruthy();
		}
		expect(GUIDES['/e/crm_business'].why).toContain('هر مشتری یا سرنخ یک کسب‌وکار است');
		expect(GUIDES['/end-users'].why).toContain('نه مدیران داشبورد');
	});

	it('still closes when the browser refuses storage', async () => {
		vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
			throw new Error('blocked');
		});
		render(ScreenGuide, { path: '/y', text, folded: false });
		await fireEvent.click(screen.getByRole('button', { name: 'فهمیدم' }));
		expect(screen.queryByText(text.why)).toBeNull();
	});
});
