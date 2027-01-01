import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const url = vi.hoisted(() => ({ current: new URL('http://x/admin/wallet') }));
vi.mock('$app/state', () => ({
	page: {
		get url() {
			return url.current;
		}
	}
}));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/api/modules', () => ({ modules: vi.fn() }));
vi.mock('$lib/api/wallet', async (orig) => {
	const real = await orig<typeof import('$lib/api/wallet')>();
	return { ...real, topup: vi.fn() };
});
vi.mock('$lib/wallet', async (orig) => {
	const real = await orig<typeof import('$lib/wallet')>();
	return { ...real, goToGateway: vi.fn() };
});

import { goto } from '$app/navigation';
import * as mods from '$lib/api/modules';
import * as api from '$lib/api/wallet';
import { Problem } from '$lib/api';
import * as wallet from '$lib/wallet';
import type { ModuleInfo } from '$lib/types';
import { WALLET } from '$lib/wallet';
import Page from './+page.svelte';

/** A kit field's label (a required field adds a marker after the text). */
const field = (t: string) => new RegExp(`^${t.replace(/[()]/g, '\\$&')}`);

beforeEach(() => {
	vi.resetAllMocks();
	url.current = new URL('http://x/admin/wallet');
	sessionStorage.clear();
});

/** The page is drawn from its document: the form stands a moment later. */
async function show() {
	render(Page);
	await screen.findByLabelText(field(WALLET.amount));
}

async function pay(amount: string) {
	await fireEvent.input(screen.getByLabelText(field(WALLET.amount)), { target: { value: amount } });
	await fireEvent.submit(screen.getByRole('button', { name: WALLET.submit }).closest('form')!);
}

describe('wallet page', () => {
	it('opens a top-up and sends the owner to the gateway', async () => {
		vi.mocked(api.topup).mockResolvedValue({
			intent_id: 'i1',
			track_id: '42',
			redirect_url: 'https://gateway.zibal.ir/start/42'
		});
		await show();
		await pay('250000');
		await waitFor(() => expect(api.topup).toHaveBeenCalledWith(250000));
		await waitFor(() =>
			expect(wallet.goToGateway).toHaveBeenCalledWith('https://gateway.zibal.ir/start/42')
		);
	});

	it('refuses an amount under the minimum without calling the server', async () => {
		await show();
		await pay('500');
		expect(api.topup).not.toHaveBeenCalled();
		expect(screen.getByRole('alert')).toHaveTextContent(WALLET.tooLow);
	});

	it('shows the server reason when the gateway is down', async () => {
		vi.mocked(api.topup).mockRejectedValue(
			new Problem({ status: 503, title: 'x', detail: 'x', code: 'payment.unavailable' })
		);
		await show();
		await pay('250000');
		await waitFor(() =>
			expect(screen.getByRole('alert')).toHaveTextContent('درگاه پرداخت فعلاً در دسترس نیست')
		);
		expect(wallet.goToGateway).not.toHaveBeenCalled();
	});

	it('reports the result after the gateway sends the owner back', async () => {
		url.current = new URL('http://x/admin/wallet?topup=ok');
		await show();
		expect(screen.getByRole('status')).toHaveTextContent(WALLET.status.ok);
	});

	it('reports a failed payment', async () => {
		url.current = new URL('http://x/admin/wallet?topup=failed');
		await show();
		expect(screen.getByRole('status')).toHaveTextContent(WALLET.status.failed);
	});
});

describe('a top-up for a locked feature', () => {
	const at = (query: string) => (url.current = new URL(`http://x/admin/wallet${query}`));
	const KEY = 'karb.unlock.return';
	const known = () => vi.mocked(mods.modules).mockResolvedValue([{ id: 'shop' } as ModuleInfo]);
	const gateway = () =>
		vi.mocked(api.topup).mockResolvedValue({ intent_id: 'i1', track_id: '42', redirect_url: 'https://gw/42' });

	it('fills in the amount and keeps the feature while the owner pays', async () => {
		at('?amount=50000&for=shop');
		gateway();
		await show();
		await fireEvent.submit(screen.getByRole('button', { name: WALLET.submit }).closest('form')!);
		await waitFor(() => expect(wallet.goToGateway).toHaveBeenCalled());
		expect(api.topup).toHaveBeenCalledWith(50000);
		expect(sessionStorage.getItem(KEY)).toBe('shop');
	});

	it.each(['500', '900000000', '-5', '1e6', 'x'])('ignores the amount %s from the address', async (bad) => {
		at(`?amount=${bad}`);
		await show();
		expect(screen.getByLabelText(field(WALLET.amount))).toHaveValue('');
	});

	it('keeps nothing that is not a module id, and forgets an older one', async () => {
		sessionStorage.setItem(KEY, 'shop');
		at('?for=https://evil.example');
		gateway();
		await show();
		await pay('250000');
		await waitFor(() => expect(wallet.goToGateway).toHaveBeenCalled());
		expect(sessionStorage.getItem(KEY)).toBeNull();
	});

	it('goes back to the feature when the server confirmed the payment', async () => {
		sessionStorage.setItem(KEY, 'shop');
		at('?topup=ok');
		known();
		await show();
		await waitFor(() => expect(goto).toHaveBeenCalledWith('/admin/modules?unlock=shop', { replaceState: true }));
		expect(sessionStorage.getItem(KEY)).toBeNull();
	});

	it.each(['failed', 'pending', 'mismatch', 'unknown'])('stays on a %s payment, with a way back', async (status) => {
		sessionStorage.setItem(KEY, 'shop');
		at(`?topup=${status}`);
		known();
		await show();
		expect(await screen.findByRole('link', { name: WALLET.backToFeature })).toHaveAttribute('href', '/admin/modules?unlock=shop');
		expect(screen.getByRole('status')).toHaveTextContent(WALLET.status[status]);
		expect(goto).not.toHaveBeenCalled();
	});

	it('goes nowhere for a feature the server does not list', async () => {
		sessionStorage.setItem(KEY, 'gone');
		at('?topup=ok');
		known();
		await show();
		await waitFor(() => expect(mods.modules).toHaveBeenCalled());
		expect(goto).not.toHaveBeenCalled();
		expect(screen.queryByRole('link', { name: WALLET.backToFeature })).toBeNull();
	});
});
