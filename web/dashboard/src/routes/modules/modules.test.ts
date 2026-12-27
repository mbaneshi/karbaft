import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const url = vi.hoisted(() => ({ current: new URL('http://x/admin/modules') }));
vi.mock('$app/state', () => ({
	page: {
		get url() {
			return url.current;
		}
	}
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/auth', () => ({ me: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/commands', () => ({ runCommand: vi.fn() }));
vi.mock('$lib/api/wallet', () => ({ wallet: vi.fn() }));

import { goto } from '$app/navigation';
import * as auth from '$lib/api/auth';
import type { Me } from '$lib/api/auth';
import * as mods from '$lib/api/modules';
import * as cmds from '$lib/api/commands';
import * as money from '$lib/api/wallet';
import { Problem } from '$lib/api';
import { jalaliDate } from '$lib/jalali';
import { KIT } from '$lib/messages/kit';
import { MODULES } from '$lib/messages/modules';
import { MAX_TOPUP_RIAL, MIN_TOPUP_RIAL } from '$lib/walletLimits';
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
	url.current = new URL('http://x/admin/modules');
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

	it('says a module that arrived with an update is new and off, not that a service is missing', async () => {
		vi.mocked(mods.modules).mockResolvedValue([{ ...mod('seo', 'سئو', false), reason: 'new' }]);
		render(Page);
		expect(await screen.findByText(MODULES.fresh)).toBeInTheDocument();
		expect(screen.queryByText(MODULES.auto)).toBeNull();
	});

	it('says what a part waits for instead of saying it is on', async () => {
		vi.mocked(mods.modules).mockResolvedValue([{ ...mod('journeys', 'مسیرها', true), waits_for: 'مجوزها' }]);
		render(Page);
		expect(await screen.findByText(MODULES.waits('مجوزها'))).toBeInTheDocument();
		expect(screen.queryByText(KIT.on)).toBeNull();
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
		expect(await screen.findByText(MODULES.ending('فروشگاه', jalaliDate(expires_at)))).toBeInTheDocument();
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

	const shopAt = (available_rial: number, rial: number) => {
		const locked = { feature: 'module:shop', unit: 'feature:module:shop', trial_available: false };
		vi.mocked(mods.modules).mockResolvedValue([{ ...mod('shop', 'فروشگاه', false), locked }]);
		vi.mocked(money.wallet).mockResolvedValue({
			available_rial,
			prices: { units: [{ capability: locked.unit, unit: '30d', rial_per_unit: rial }] }
		} as WalletStatus);
	};
	const unlock = async () => fireEvent.click(await screen.findByRole('button', { name: MODULES.unlock }));

	it('says what is missing and opens the top-up with that amount', async () => {
		shopAt(20_000, 70_000);
		render(Page);
		await unlock();
		expect(await screen.findByText(MODULES.offer(70_000, 30))).toBeInTheDocument();
		expect(screen.getByText(MODULES.balance(20_000))).toBeInTheDocument();
		expect(screen.getByText(MODULES.missing(50_000))).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: MODULES.confirm })).toBeNull();
		await fireEvent.click(screen.getByRole('button', { name: MODULES.topup }));
		expect(goto).toHaveBeenCalledWith('/admin/wallet?amount=50000&for=shop');
	});

	it.each([
		[69_000, 70_000, MIN_TOPUP_RIAL, MODULES.minTopup(MIN_TOPUP_RIAL)],
		[0, MAX_TOPUP_RIAL + 5, MAX_TOPUP_RIAL, MODULES.maxTopup(MAX_TOPUP_RIAL)]
	])('keeps the filled amount inside the top-up limits (%i of %i)', async (have, price, filled, why) => {
		shopAt(have, price);
		render(Page);
		await unlock();
		expect(await screen.findByText(why)).toBeInTheDocument();
		await fireEvent.click(screen.getByRole('button', { name: MODULES.topup }));
		expect(goto).toHaveBeenCalledWith(`/admin/wallet?amount=${filled}&for=shop`);
	});

	it('gives the numbers without the button to someone who may not top up', async () => {
		signedIn('modules:read', 'wallet:read', 'entitlement:purchase');
		shopAt(20_000, 70_000);
		render(Page);
		await unlock();
		expect(await screen.findByText(MODULES.missing(50_000))).toBeInTheDocument();
		expect(screen.getByText(MODULES.noTopupRight)).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: MODULES.topup })).toBeNull();
	});

	it('shows the shortfall when the balance fell before the purchase', async () => {
		shopAt(70_000, 70_000);
		vi.mocked(cmds.runCommand).mockImplementation(async () => {
			shopAt(20_000, 70_000);
			throw new Problem({ status: 422, title: '', detail: '', code: 'validation.failed', error_codes: { '/feature': 'insufficient_funds' } });
		});
		render(Page);
		await unlock();
		await fireEvent.click(await screen.findByRole('button', { name: MODULES.confirm }));
		expect(await screen.findByText(MODULES.missing(50_000))).toBeInTheDocument();
		expect(screen.queryByRole('alert')).toBeNull();
	});

	it('opens the sheet of the feature the owner came back to, without buying', async () => {
		url.current = new URL('http://x/admin/modules?unlock=shop');
		shopAt(70_000, 70_000);
		render(Page);
		expect(await screen.findByRole('button', { name: MODULES.confirm })).toBeInTheDocument();
		expect(goto).toHaveBeenCalledWith('/admin/modules', { replaceState: true, keepFocus: true, noScroll: true });
		expect(cmds.runCommand).not.toHaveBeenCalled();
	});

	it('opens no sheet on return for someone who may not spend', async () => {
		signedIn('modules:read', 'wallet:read');
		url.current = new URL('http://x/admin/modules?unlock=shop');
		shopAt(70_000, 70_000);
		render(Page);
		await screen.findByText(MODULES.locked('فروشگاه', MODULES.about.shop));
		expect(screen.queryByRole('dialog')).toBeNull();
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

describe('a paid period that ended', () => {
	const ended = { feature: 'module:shop', unit: 'feature:module:shop', trial_available: false, ended_at: '2026-12-20T08:00:00.000Z', readable: true };
	const shop = (extra: Partial<ModuleInfo> = {}): ModuleInfo => ({
		...mod('shop', 'فروشگاه', false),
		entities: [{ type: 'shop_category', label: 'دسته', label_plural: 'دسته‌ها' }] as ModuleInfo['entities'],
		locked: ended,
		...extra
	});
	const priced = (units: { capability: string; unit: string; rial_per_unit: number }[]) =>
		vi.mocked(money.wallet).mockResolvedValue({ available_rial: 0, prices: { units } } as unknown as WalletStatus);
	const line = () => MODULES.ended('فروشگاه', jalaliDate(ended.ended_at));

	it('says when, offers renewal instead of a first activation, and leads to the rows', async () => {
		vi.mocked(mods.modules).mockResolvedValue([shop()]);
		priced([{ capability: ended.unit, unit: '30d', rial_per_unit: 700 }]);
		render(Page);
		expect(await screen.findByText(line())).toBeInTheDocument();
		expect(screen.getByRole('button', { name: MODULES.renew })).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: MODULES.unlock })).toBeNull();
		expect(screen.getByRole('link', { name: MODULES.view('دسته‌ها') })).toHaveAttribute('href', '/admin/e/shop_category');
	});

	it('shows no dead button when the renewal has no price now', async () => {
		vi.mocked(mods.modules).mockResolvedValue([shop()]);
		priced([]);
		render(Page);
		expect(await screen.findByText(MODULES.cannotRenew)).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: MODULES.renew })).toBeNull();
	});

	it('tells everyone the date, and an amount to nobody who may not spend', async () => {
		signedIn('modules:read');
		vi.mocked(mods.modules).mockResolvedValue([shop()]);
		render(Page);
		expect(await screen.findByText(line())).toBeInTheDocument();
		expect(screen.queryByRole('button', { name: MODULES.renew })).toBeNull();
		expect(money.wallet).not.toHaveBeenCalled();
	});

	it('is not said of a module that was never bought', async () => {
		vi.mocked(mods.modules).mockResolvedValue([shop({ locked: { feature: 'module:shop', unit: ended.unit, trial_available: false } })]);
		render(Page);
		expect(await screen.findByRole('button', { name: MODULES.unlock })).toBeInTheDocument();
		expect(screen.queryByRole('link', { name: MODULES.view('دسته‌ها') })).toBeNull();
	});
});

describe('a paid module', () => {
	it('says until when it is open, the date without a time', async () => {
		const paid_until = '2027-01-21T08:00:00.000Z';
		vi.mocked(mods.modules).mockResolvedValue([{ ...mod('shop', 'فروشگاه', true), paid_until }]);
		render(Page);
		expect(await screen.findByText(MODULES.until('فروشگاه', jalaliDate(paid_until)))).toBeInTheDocument();
		expect(jalaliDate(paid_until)).not.toContain(':');
	});
});
