import { afterEach, describe, expect, it, vi } from 'vitest';
import { wallet, walletLedger } from './wallet';

afterEach(() => vi.unstubAllGlobals());

const READ = {
	wallet: { mode: 'prepaid', balance_rial: 9, held_rial: 2, available_rial: 7, prices_source: 'config', ai_hold_rial: 3, min_charge_rial: 1, ai_markup_percent: 0 },
	holds: [],
	totals: [],
	ai_models: [],
	units: [{ capability: 'sms', unit: 'message', rial_per_unit: 900 }]
};
const FEATURE = { capability: 'feature:module:x', unit: '30d', rial_per_unit: 5 };

function stub(answer: (url: string) => [number, unknown]) {
	const urls: string[] = [];
	vi.stubGlobal(
		'fetch',
		vi.fn(async (url: string) => {
			urls.push(url);
			const [status, body] = answer(url);
			return new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
		})
	);
	return urls;
}

const served = (features: [number, unknown]) => stub((url) => (url.endsWith('_features') ? features : [200, READ]));

describe('the wallet over the kernel reads', () => {
	it('puts the two reads together', async () => {
		served([200, { features: [FEATURE] }]);
		const w = await wallet();
		expect(w.balance_rial).toBe(9);
		expect(w.prices_source).toBe('config');
		expect(w.prices).toEqual({ ai_hold_rial: 3, min_charge_rial: 1, ai_markup_percent: 0, ai_models: [], units: [...READ.units, FEATURE] });
	});

	it('shows no feature price to someone who may not buy', async () => {
		served([403, { status: 403, title: 'forbidden', detail: 'no' }]);
		expect((await wallet()).prices.units).toEqual(READ.units);
	});

	it('any other failure is a failure', async () => {
		served([500, { status: 500, title: 'x', detail: 'x' }]);
		await expect(wallet()).rejects.toThrow();
	});

	it('reads a ledger page', async () => {
		const urls = stub(() => [200, { page: { next: 4 }, entries: [] }]);
		expect(await walletLedger(7)).toEqual({ items: [], next: 4 });
		expect(urls).toEqual(['/v1/reads/kernel.wallet_ledger?limit=50&before=7']);
	});
});
