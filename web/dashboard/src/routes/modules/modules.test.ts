import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/wallet', () => ({ wallet: vi.fn() }));

import * as auth from '$lib/api/auth';
import type { Me } from '$lib/api/auth';
import * as mods from '$lib/api/modules';
import * as cmds from '$lib/api/commands';
import * as money from '$lib/api/wallet';
import { Problem } from '$lib/api';
import { jalali } from '$lib/jalali';
import { MODULES } from '$lib/messages/modules';
import type { ModuleInfo, WalletStatus } from '$lib/types';
import Page from './+page.svelte';

const mod = (id: string, label: string, enabled: boolean): ModuleInfo => ({
	id,
	label,
	enabled,
	version: '0.1.0',
	reason: null,
	entities: [],
	settings: []
});

const signedIn = (...perms: string[]) => vi.mocked(auth.me).mockResolvedValue({ perms } as Me);

beforeEach(() => {
	vi.resetAllMocks();
	signedIn('*:*');
});

describe('site features page (#366)', () => {
	it('lists the switchable modules, never the kernel, and the control room only where it is on', async () => {
		vi.mocked(mods.modules).mockResolvedValue([
			mod('site', 'سایت', true),
			mod('leads', 'سرنخ‌ها', true),
			mod('crm', 'مشتریان', false),
			mod('fleet', 'ناوگان', false)
		]);
		render(Page);
		expect(await screen.findByRole('switch', { name: 'سرنخ‌ها' })).toHaveAttribute('aria-checked', 'true');
		expect(screen.getByRole('switch', { name: 'مشتریان' })).toHaveAttribute('aria-checked', 'false');
		expect(screen.queryByRole('switch', { name: 'سایت' })).toBeNull();
		expect(screen.queryByRole('switch', { name: 'ناوگان' })).toBeNull();
		expect(screen.getByText(MODULES.about.crm)).toBeInTheDocument();
	});

	it('shows a locked feature with one sentence, and unlocks it from the wallet', async () => {
		const locked = { feature: 'module:shop', unit: 'feature:module:shop', trial_available: false };
		vi.mocked(mods.modules).mockResolvedValue([{ ...mod('shop', 'فروشگاه', false), locked }]);
		// A made-up amount.
		vi.mocked(money.wallet).mockResolvedValue({
			available_rial: 1000,
			prices: { units: [{ capability: locked.unit, unit: '30d', rial_per_unit: 700 }] }
		} as WalletStatus);
		vi.mocked(cmds.runCommand).mockResolvedValue({});
		const reload = vi.fn();
		render(Page, { reload });
		expect(await screen.findByText(MODULES.locked('فروشگاه', MODULES.about.shop))).toBeInTheDocument();
		expect(screen.queryByRole('switch')).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: MODULES.unlock }));
		await fireEvent.click(await screen.findByRole('button', { name: MODULES.confirm }));
		expect(cmds.runCommand).toHaveBeenCalledWith('entitlement.purchase', { feature: 'module:shop', unit: '30d', amount_rial: 700 });
		await waitFor(() => expect(reload).toHaveBeenCalled());
	});

	it.each([
		['appointments', 'نوبت‌دهی', '/e/location'],
		['shop', 'فروشگاه', '/e/shop_category']
	])('says what %s needs filled in before paying, then lands on that screen', async (id, label, path) => {
		const locked = { feature: `module:${id}`, unit: `feature:module:${id}`, trial_available: false };
		vi.mocked(mods.modules).mockResolvedValue([{ ...mod(id, label, false), locked, setup: { path } }]);
		vi.mocked(money.wallet).mockResolvedValue({
			available_rial: 1000,
			prices: { units: [{ capability: locked.unit, unit: '30d', rial_per_unit: 700 }] }
		} as WalletStatus);
		vi.mocked(cmds.runCommand).mockResolvedValue({});
		const reload = vi.fn();
		const land = vi.fn();
		render(Page, { reload, land });
		await fireEvent.click(await screen.findByRole('button', { name: MODULES.unlock }));
		expect(await screen.findByText(MODULES.needs[id])).toBeInTheDocument();
		expect(cmds.runCommand).not.toHaveBeenCalled();
		await fireEvent.click(await screen.findByRole('button', { name: MODULES.confirm }));
		await waitFor(() => expect(land).toHaveBeenCalledWith(`/admin${path}`));
		expect(reload).not.toHaveBeenCalled();
	});

	it('takes no payment for a list only the operator can load', async () => {
		const locked = { feature: 'module:licenses', unit: 'feature:module:licenses', trial_available: false };
		vi.mocked(mods.modules).mockResolvedValue([{ ...mod('licenses', 'مجوزها', false), locked, setup: { path: null } }]);
		vi.mocked(money.wallet).mockResolvedValue({
			available_rial: 1000,
			prices: { units: [{ capability: locked.unit, unit: '30d', rial_per_unit: 700 }] }
		} as WalletStatus);
		render(Page);
		await fireEvent.click(await screen.findByRole('button', { name: MODULES.unlock }));
		expect(await screen.findByText(MODULES.notLoaded)).toBeInTheDocument();
		await screen.findByText(MODULES.offer(700, 30));
		expect(screen.queryByRole('button', { name: MODULES.confirm })).toBeNull();
		expect(screen.queryByRole('button', { name: MODULES.topup })).toBeNull();
		expect(screen.queryByRole('link', { name: MODULES.topup })).toBeNull();
	});

	it('renews a held feature that is about to end', async () => {
		const expires_at = '2027-01-21T08:00:00.000Z';
		const renewable = { feature: 'module:shop', unit: 'feature:module:shop', expires_at };
		vi.mocked(mods.modules).mockResolvedValue([{ ...mod('shop', 'فروشگاه', true), renewable }]);
		vi.mocked(money.wallet).mockResolvedValue({
			available_rial: 1000,
			prices: { units: [{ capability: renewable.unit, unit: '30d', rial_per_unit: 700 }] }
		} as WalletStatus);
		vi.mocked(cmds.runCommand).mockResolvedValue({});
		const reload = vi.fn();
		render(Page, { reload });
		expect(await screen.findByText(MODULES.ending('فروشگاه', jalali(expires_at)))).toBeInTheDocument();
		expect(screen.getByRole('switch')).toBeInTheDocument();
		await fireEvent.click(await screen.findByRole('button', { name: MODULES.renew }));
		await fireEvent.click(await screen.findByRole('button', { name: MODULES.confirm }));
		expect(cmds.runCommand).toHaveBeenCalledWith('entitlement.purchase', { feature: 'module:shop', unit: '30d', amount_rial: 700 });
		await waitFor(() => expect(reload).toHaveBeenCalled());
	});

	it('shows the new price when the one shown is no longer the offer', async () => {
		const locked = { feature: 'module:shop', unit: 'feature:module:shop', trial_available: false };
		vi.mocked(mods.modules).mockResolvedValue([{ ...mod('shop', 'فروشگاه', false), locked }]);
		const at = (rial: number) =>
			({ available_rial: 1000, prices: { units: [{ capability: locked.unit, unit: '30d', rial_per_unit: rial }] } }) as WalletStatus;
		vi.mocked(money.wallet).mockResolvedValueOnce(at(700)).mockResolvedValue(at(800));
		vi.mocked(cmds.runCommand).mockRejectedValue(
			new Problem({ status: 422, title: '', detail: '', code: 'validation.failed', error_codes: { '/amount_rial': 'price_changed' } })
		);
		const reload = vi.fn();
		render(Page, { reload });
		await fireEvent.click(await screen.findByRole('button', { name: MODULES.unlock }));
		await fireEvent.click(await screen.findByRole('button', { name: MODULES.confirm }));
		expect(await screen.findByRole('alert')).toHaveTextContent(MODULES.priceChanged);
		expect(await screen.findByText(MODULES.offer(800, 30))).toBeInTheDocument();
		expect(reload).not.toHaveBeenCalled();
	});

	it('offers no unlock to someone who may not spend from the wallet', async () => {
		signedIn('modules:read', 'wallet:read');
		const locked = { feature: 'module:shop', unit: 'feature:module:shop', trial_available: false };
		vi.mocked(mods.modules).mockResolvedValue([{ ...mod('shop', 'فروشگاه', false), locked }]);
		render(Page);
		expect(await screen.findByText(MODULES.locked('فروشگاه', MODULES.about.shop))).toBeInTheDocument();
		await waitFor(() => expect(auth.me).toHaveBeenCalled());
		expect(screen.queryByRole('button', { name: MODULES.unlock })).toBeNull();
		expect(money.wallet).not.toHaveBeenCalled();
	});

	it('switches a module through the command, then reloads for the new menu', async () => {
		vi.mocked(mods.modules).mockResolvedValue([mod('crm', 'مشتریان', false)]);
		vi.mocked(cmds.runCommand).mockResolvedValue({ module: 'crm', enabled: true });
		const reload = vi.fn();
		render(Page, { reload });
		await fireEvent.click(await screen.findByRole('switch', { name: 'مشتریان' }));
		expect(cmds.runCommand).toHaveBeenCalledWith('modules.set_enabled', { module: 'crm', enabled: true });
		await waitFor(() => expect(reload).toHaveBeenCalled());
		expect(screen.getByRole('status')).toHaveTextContent(MODULES.switched('مشتریان', true));
	});
});
