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
vi.mock('$lib/api/wallet', async (orig) => {
	const real = await orig<typeof import('$lib/api/wallet')>();
	return { ...real, topup: vi.fn() };
});
vi.mock('$lib/wallet', async (orig) => {
	const real = await orig<typeof import('$lib/wallet')>();
	return { ...real, goToGateway: vi.fn() };
});

import * as api from '$lib/api/wallet';
import { Problem } from '$lib/api';
import * as wallet from '$lib/wallet';
import { WALLET } from '$lib/wallet';
import Page from './+page.svelte';

/** A kit field's label (a required field adds a marker after the text). */
const field = (t: string) => new RegExp(`^${t.replace(/[()]/g, '\\$&')}`);

beforeEach(() => {
	vi.resetAllMocks();
	url.current = new URL('http://x/admin/wallet');
});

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
		render(Page);
		await pay('250000');
		await waitFor(() => expect(api.topup).toHaveBeenCalledWith(250000));
		await waitFor(() =>
			expect(wallet.goToGateway).toHaveBeenCalledWith('https://gateway.zibal.ir/start/42')
		);
	});

	it('refuses an amount under the minimum without calling the server', async () => {
		render(Page);
		await pay('500');
		expect(api.topup).not.toHaveBeenCalled();
		expect(screen.getByRole('alert')).toHaveTextContent(WALLET.tooLow);
	});

	it('shows the server reason when the gateway is down', async () => {
		vi.mocked(api.topup).mockRejectedValue(
			new Problem({ status: 503, title: 'x', detail: 'x', code: 'payment.unavailable' })
		);
		render(Page);
		await pay('250000');
		await waitFor(() =>
			expect(screen.getByRole('alert')).toHaveTextContent('درگاه پرداخت فعلاً در دسترس نیست')
		);
		expect(wallet.goToGateway).not.toHaveBeenCalled();
	});

	it('reports the result after the gateway sends the owner back', () => {
		url.current = new URL('http://x/admin/wallet?topup=ok');
		render(Page);
		expect(screen.getByRole('status')).toHaveTextContent(WALLET.status.ok);
	});

	it('reports a failed payment', () => {
		url.current = new URL('http://x/admin/wallet?topup=failed');
		render(Page);
		expect(screen.getByRole('status')).toHaveTextContent(WALLET.status.failed);
	});
});
