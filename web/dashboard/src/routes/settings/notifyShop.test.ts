import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$app/state', () => ({ page: { url: new URL('http://site.test/admin/settings/notify'), params: { group: 'notify' } } }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/settings', async (orig) => {
	const real = await orig<typeof import('$lib/api/settings')>();
	return { ...real, schema: vi.fn(), getSettings: vi.fn() };
});
vi.mock('$lib/api/site', async (orig) => {
	const real = await orig<typeof import('$lib/api/site')>();
	return { ...real, siteInfo: vi.fn() };
});

import * as mods from '$lib/api/modules';
import * as settings from '$lib/api/settings';
import * as site from '$lib/api/site';
import { GUIDES, GUIDE_UI, NOTIFY_SHOP_GUIDE } from '$lib/messages/guides';
import { SETTINGS } from '$lib/messages/settings';
import fixture from '../../../e2e/fixtures/settings.json';
import Page from './[group]/+page.svelte';

beforeEach(() => {
	vi.resetAllMocks();
	localStorage.clear();
	vi.mocked(settings.schema).mockResolvedValue(fixture.schema as never);
	vi.mocked(settings.getSettings).mockResolvedValue({ value: {}, version: 1 } as never);
	vi.mocked(site.siteInfo).mockResolvedValue({ site_name: 'نمونه', operator_name: 'x', bale_bot: true });
});

describe('the notifications page', () => {
	it('keeps its own words on a site without the shop', async () => {
		vi.mocked(mods.modules).mockResolvedValue([]);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: GUIDE_UI.what }));
		expect(await screen.findByText(GUIDES['/settings/notify'].example)).toBeInTheDocument();
		await waitFor(() => expect(mods.modules).toHaveBeenCalled());
		expect(screen.getByText(SETTINGS.description.notify)).toBeInTheDocument();
		expect(screen.queryByText(SETTINGS.notifyShop)).toBeNull();
		expect(screen.queryByText(NOTIFY_SHOP_GUIDE.example)).toBeNull();
	});

	it('speaks of orders where the shop is on', async () => {
		vi.mocked(mods.modules).mockResolvedValue([{ id: 'shop', enabled: true, entities: [{ type: 'shop_product' }] } as never]);
		render(Page);
		expect(await screen.findByText(SETTINGS.notifyShop)).toBeInTheDocument();
		await fireEvent.click(await screen.findByRole('button', { name: GUIDE_UI.what }));
		expect(screen.getByText(NOTIFY_SHOP_GUIDE.example)).toBeInTheDocument();
		expect(screen.queryByText(GUIDES['/settings/notify'].example)).toBeNull();
	});
});
