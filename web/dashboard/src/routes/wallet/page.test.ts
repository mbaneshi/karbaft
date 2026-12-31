import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
vi.mock('$app/state', async () => await import('$lib/testing/page.svelte'));
vi.mock('$app/navigation', () => ({ goto: vi.fn() }));
vi.mock('$lib/wallet', async (orig) => ({ ...(await orig<typeof import('$lib/wallet')>()), goToGateway: vi.fn() }));
import { goto } from '$app/navigation';
import { NETWORK_ERROR } from '$lib/api';
import { forgetModules } from '$lib/api/modules';
import { page } from '$lib/testing/page.svelte';
import { goToGateway, MAX_TOPUP_RIAL, MIN_TOPUP_RIAL, WALLET } from '$lib/wallet';
import Page from './+page.svelte';

/**
 * The wallet as today's page shows it, held before it is drawn from a document: what is said, and what happens
 * while a payment is being opened. The network answers; only the leaving for the gateway is replaced. The way
 * to a locked feature and back is held in `wallet.test.ts`.
 */
let topup: () => Response | Promise<Response>;
let modules: () => Response | Promise<Response>;
let asked: unknown[];
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
const started = () => json({ intent_id: 'i1', track_id: '42', redirect_url: 'https://gw/42' });

beforeEach(() => {
	forgetModules();
	sessionStorage.clear();
	page.url = new URL('http://x/admin/wallet');
	[topup, modules, asked] = [started, () => json([{ id: 'shop' }]), []];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
			const path = new URL(String(input), 'http://site.test').pathname;
			if (path === '/v1/modules') return modules();
			if (path !== '/v1/wallet/topup') throw new Error(`not expected: ${path}`);
			asked.push(JSON.parse(String(init!.body)));
			return topup();
		})
	);
});
afterEach(() => {
	cleanup();
	vi.unstubAllGlobals();
	vi.clearAllMocks();
});
const amount = () => screen.getByLabelText(WALLET.amount, { exact: false });
const button = () => screen.getByRole('button', { name: new RegExp(WALLET.submit) });
async function pay(rial: number | string) {
	await fireEvent.input(amount(), { target: { value: String(rial) } });
	await fireEvent.click(button());
}

describe('the form', () => {
	it('says the least and the most, and that one comes back here', () => {
		render(Page);
		expect(screen.getByRole('heading', { level: 1 }).textContent).toContain(WALLET.title);
		expect(screen.getByRole('heading', { level: 2, name: WALLET.topupTitle })).toBeTruthy();
		expect(screen.getByText(WALLET.hint)).toBeTruthy();
		expect(screen.queryByRole('status')).toBeNull();
	});

	it.each([
		['nothing', '', WALLET.tooLow],
		['one rial too little', MIN_TOPUP_RIAL - 1, WALLET.tooLow],
		['one rial too much', MAX_TOPUP_RIAL + 1, WALLET.tooHigh]
	])('asks for no payment for %s, and says why', async (_, rial, why) => {
		render(Page);
		await pay(rial);
		expect((await screen.findByRole('alert')).textContent).toContain(why);
		expect(asked).toEqual([]);
	});

	it.each([MIN_TOPUP_RIAL, MAX_TOPUP_RIAL])('takes the bounds themselves (%i)', async (rial) => {
		render(Page);
		await pay(rial);
		await waitFor(() => expect(goToGateway).toHaveBeenCalledWith('https://gw/42'));
		expect(asked).toEqual([{ amount_rial: rial }]);
	});

	it('is locked while the payment is opened, and free again when that fails, with the amount kept', async () => {
		let fail!: (e: unknown) => void;
		topup = () => new Promise((_, no) => (fail = no));
		render(Page);
		await pay(250_000);
		await waitFor(() => expect(button()).toBeDisabled());
		fail(new TypeError('offline'));
		expect((await screen.findByRole('alert')).textContent).toContain(NETWORK_ERROR);
		expect(button()).toBeEnabled();
		expect((amount() as HTMLInputElement).value.replace(/\D/g, '') || (amount() as HTMLInputElement).value).toMatch(/250|۲۵۰/);
	});
});

it('an unknown word from the gateway is told as unknown, and the result stays when the features cannot be read', async () => {
	sessionStorage.setItem('karb.unlock.return', 'shop');
	page.url = new URL('http://x/admin/wallet?topup=ok');
	modules = () => json({ title: 'no', status: 500, code: 'internal', detail: '' }, 500);
	const { unmount } = render(Page);
	expect(screen.getByRole('status').textContent).toContain(WALLET.status.ok);
	await new Promise((done) => setTimeout(done, 20));
	expect(goto).not.toHaveBeenCalled();
	unmount();
	page.url = new URL('http://x/admin/wallet?topup=whatever');
	render(Page);
	expect(screen.getByRole('status').textContent).toContain(WALLET.status.unknown);
});

it('nobody is sent to the gateway who has left the page while the payment was opened', async () => {
	let answer!: (r: Response) => void;
	topup = () => new Promise((ok) => (answer = ok));
	render(Page);
	await pay(250_000);
	await waitFor(() => expect(asked).toHaveLength(1));
	cleanup();
	answer(started());
	await new Promise((done) => setTimeout(done, 20));
	expect(goToGateway).not.toHaveBeenCalled();
});
