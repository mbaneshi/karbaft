import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/overview', () => ({ siteOverview: vi.fn() }));
vi.mock('$lib/api/entities', async (orig) => {
	const real = await orig<typeof import('$lib/api/entities')>();
	return { ...real, listEntities: vi.fn(), createEntity: vi.fn(), updateEntity: vi.fn() };
});

import * as entities from '$lib/api/entities';
import * as mods from '$lib/api/modules';
import * as overview from '$lib/api/overview';
import type { ModuleInfo } from '$lib/types';
import { siteDefaultHint } from '../logic';
import Page from './+page.svelte';

const schema = {
	type: 'object',
	'x-order': ['key', 'online', 'horizon_days', 'closed_weekdays'],
	properties: {
		key: { enum: ['site'], 'x-labels': ['سایت'], 'x-label': 'ردیف' },
		online: { type: ['boolean', 'null'], 'x-label': 'رزرو آنلاین' },
		horizon_days: { type: ['integer', 'null'], minimum: 1, maximum: 365, 'x-label': 'چند روز جلوتر' },
		closed_weekdays: {
			type: ['array', 'null'],
			items: { type: 'string', enum: ['sat', 'fri'], 'x-labels': ['شنبه', 'جمعه'] },
			'x-label': 'روزهای تعطیل'
		}
	}
};
const module_ = {
	id: 'appointments',
	enabled: true,
	entities: [{ type: 'booking_settings', schema }]
} as unknown as ModuleInfo;

const smsOverview = (configured: boolean) =>
	({ services: { sms: { configured, providers: [] } } }) as unknown as Awaited<ReturnType<typeof overview.siteOverview>>;

beforeEach(() => {
	vi.mocked(overview.siteOverview).mockReset().mockResolvedValue(smsOverview(true));
	vi.mocked(mods.modules).mockResolvedValue([module_]);
	vi.mocked(entities.listEntities).mockReset().mockResolvedValue({ items: [], next: null });
	vi.mocked(entities.createEntity).mockReset().mockResolvedValue({ id: 'r1', version: 1 });
	vi.mocked(entities.updateEntity).mockReset().mockResolvedValue({ version: 2 });
});

describe('switches page', () => {
	it('switches_page_creates_the_row_once', async () => {
		render(Page);
		const save = await screen.findByRole('button', { name: 'ذخیره' });
		// Every empty switch says where its value comes from.
		expect(screen.getAllByText(/پیش‌فرض موتور/).length).toBeGreaterThanOrEqual(3);
		await fireEvent.click(save);
		await waitFor(() => expect(entities.createEntity).toHaveBeenCalledTimes(1));
		// Untouched switches stay empty: only the key is written.
		expect(entities.createEntity).toHaveBeenCalledWith('booking_settings', { key: 'site' });

		await fireEvent.click(screen.getByRole('switch', { name: 'رزرو آنلاین' }));
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledTimes(1));
		expect(entities.updateEntity).toHaveBeenCalledWith('booking_settings', 'r1', { key: 'site', online: false }, 1);
		expect(entities.createEntity).toHaveBeenCalledTimes(1);
	});

	it('updates the existing row instead of creating', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({
			items: [{ id: 'r7', version: 4, data: { key: 'site', horizon_days: 60 } }],
			next: null
		});
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: 'ذخیره' }));
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledWith('booking_settings', 'r7', { key: 'site', horizon_days: 60 }, 4));
		expect(entities.createEntity).not.toHaveBeenCalled();
	});
});

describe('row written with nulls (a pack seed)', () => {
	it('settings_null_fields_inherit_the_engine_defaults', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({
			items: [{ id: 'r9', version: 1, data: { key: 'site', online: null, horizon_days: null, closed_weekdays: null } }],
			next: null
		});
		render(Page);
		const save = await screen.findByRole('button', { name: 'ذخیره' });
		// null means "not set": the switch shows what is in force and says so.
		expect(screen.getByRole('switch', { name: 'رزرو آنلاین' })).toHaveAttribute('aria-checked', 'true');
		expect(screen.getAllByText(/پیش‌فرض موتور/).length).toBeGreaterThanOrEqual(3);
		expect(screen.queryByText('تنظیم شما')).toBeNull();
		expect(screen.queryAllByRole('button', { name: 'بازگشت به پیش‌فرض' })).toHaveLength(0);
		await fireEvent.click(save);
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledWith('booking_settings', 'r9', { key: 'site' }, 1));
	});
});

describe('switches the engine has no default for', () => {
	// The real schema has fields outside ENGINE_DEFAULTS (the low-slots alert, the
	// provider's label). A pack seed writes them as null, and a site without a row
	// has none of them: the form must still draw, and saving must not invent values.
	const wide = {
		...schema,
		'x-order': [...schema['x-order'], 'provider_label', 'low_slots_alert', 'low_slots_threshold'],
		properties: {
			...schema.properties,
			provider_label: { type: ['string', 'null'], maxLength: 40, 'x-widget': 'text', 'x-label': 'نام ارائه‌دهنده' },
			low_slots_alert: { type: ['boolean', 'null'], 'x-label': 'هشدار کم‌شدن نوبت خالی' },
			low_slots_threshold: { type: ['integer', 'null'], minimum: 1, maximum: 500, 'x-label': 'حد هشدار' }
		}
	};
	const wideModule = { id: 'appointments', enabled: true, entities: [{ type: 'booking_settings', schema: wide }] } as unknown as ModuleInfo;

	it('draws the form for a row a pack seeded with nulls, and saves only what was set', async () => {
		vi.mocked(mods.modules).mockResolvedValue([wideModule]);
		vi.mocked(entities.listEntities).mockResolvedValue({
			items: [
				{
					id: 'r3',
					version: 1,
					data: { key: 'site', online: true, horizon_days: null, closed_weekdays: null, provider_label: 'پزشک', low_slots_alert: null, low_slots_threshold: null }
				}
			],
			next: null
		});
		render(Page);
		const save = await screen.findByRole('button', { name: 'ذخیره' });
		expect(screen.getByRole('switch', { name: 'هشدار کم‌شدن نوبت خالی' })).toHaveAttribute('aria-checked', 'false');
		await fireEvent.click(save);
		await waitFor(() =>
			expect(entities.updateEntity).toHaveBeenCalledWith('booking_settings', 'r3', { key: 'site', online: true, provider_label: 'پزشک' }, 1)
		);
	});

	it('draws the form on a site with no row, and a switch turned on is saved', async () => {
		vi.mocked(mods.modules).mockResolvedValue([wideModule]);
		render(Page);
		const save = await screen.findByRole('button', { name: 'ذخیره' });
		await fireEvent.click(save);
		// Nothing typed: no empty label and no alert setting is written.
		await waitFor(() => expect(entities.createEntity).toHaveBeenCalledWith('booking_settings', { key: 'site' }));
		await fireEvent.click(screen.getByRole('switch', { name: 'هشدار کم‌شدن نوبت خالی' }));
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledWith('booking_settings', 'r1', { key: 'site', low_slots_alert: true }, 1));
	});
});

describe('clearing', () => {
	it('switches_page_clear_removes_the_override', async () => {
		vi.mocked(entities.listEntities).mockResolvedValue({
			items: [{ id: 'r7', version: 4, data: { key: 'site', online: false, horizon_days: 60 } }],
			next: null
		});
		render(Page);
		await screen.findByRole('button', { name: 'ذخیره' });
		expect(screen.getAllByRole('button', { name: 'بازگشت به پیش‌فرض' })).toHaveLength(2);
		await fireEvent.click(screen.getAllByRole('button', { name: 'بازگشت به پیش‌فرض' })[0]);
		await fireEvent.click(screen.getByRole('button', { name: 'ذخیره' }));
		await waitFor(() => expect(entities.updateEntity).toHaveBeenCalledWith('booking_settings', 'r7', { key: 'site', horizon_days: 60 }, 4));
	});
});

describe('site default hints', () => {
	it('site_default_hint_shows_inherited_value', () => {
		expect(siteDefaultHint('horizon_days', { horizon_days: 60 })).toBe('پیش‌فرض سایت: ۶۰');
		expect(siteDefaultHint('online', { online: false })).toBe('پیش‌فرض سایت: خاموش');
		// Nothing set on the site: the engine's own default is what is inherited.
		expect(siteDefaultHint('horizon_days', {})).toBe('پیش‌فرض سایت: ۳۰');
		expect(siteDefaultHint('closed_weekdays', {}, schema)).toBe('پیش‌فرض سایت: جمعه');
		expect(siteDefaultHint('nonsense', {})).toBeUndefined();
	});

	it('warns when the sms code is on and no sms service is set up', async () => {
		vi.mocked(overview.siteOverview).mockResolvedValue(smsOverview(false));
		render(Page);
		expect(await screen.findByRole('alert')).toHaveTextContent(/هیچ سرویس پیامکی/);
	});

	it('no sms warning when the code is off or sms is set up', async () => {
		vi.mocked(overview.siteOverview).mockResolvedValue(smsOverview(false));
		vi.mocked(entities.listEntities).mockResolvedValue({
			items: [{ id: 'r1', version: 1, data: { key: 'site', sms_code: false } }],
			next: null
		} as unknown as Awaited<ReturnType<typeof entities.listEntities>>);
		render(Page);
		await screen.findByRole('button', { name: 'ذخیره' });
		await waitFor(() => expect(overview.siteOverview).toHaveBeenCalled());
		expect(screen.queryByText(/هیچ سرویس پیامکی/)).toBeNull();
	});

	it('no sms warning when an sms service is set up', async () => {
		render(Page);
		await screen.findByRole('button', { name: 'ذخیره' });
		await waitFor(() => expect(overview.siteOverview).toHaveBeenCalled());
		expect(screen.queryByText(/هیچ سرویس پیامکی/)).toBeNull();
	});
});
