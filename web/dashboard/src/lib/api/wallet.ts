import { Problem, request } from './core';
import type { LedgerEntry, PriceList, WalletStatus } from '$lib/types';

export interface TopupStart {
	intent_id: string;
	track_id: string;
	redirect_url: string;
}
/** Opens a wallet top-up payment; returns the gateway page to send the payer to. */
export const topup = (amountRial: number) =>
	request<TopupStart>('POST', '/v1/wallet/topup', { amount_rial: amountRial });

/** The read `kernel.wallet`, as the server answers it. */
export interface WalletRead {
	wallet: Pick<WalletStatus, 'mode' | 'balance_rial' | 'held_rial' | 'available_rial' | 'prices_source'> &
		Pick<PriceList, 'ai_hold_rial' | 'min_charge_rial' | 'ai_markup_percent'>;
	holds: WalletStatus['holds'];
	totals: WalletStatus['totals'];
	ai_models: PriceList['ai_models'];
	units: PriceList['units'];
}

/** A feature's price is for someone who may buy it; for anyone else there is none to show. */
const featurePrices = () =>
	request<{ features: PriceList['units'] }>('GET', '/v1/reads/kernel.wallet_features').then(
		(r) => r.features,
		(e) => {
			if (e instanceof Problem && e.status === 403) return [];
			throw e;
		}
	);

export async function wallet(): Promise<WalletStatus> {
	const [read, features] = await Promise.all([request<WalletRead>('GET', '/v1/reads/kernel.wallet'), featurePrices()]);
	const { mode, balance_rial, held_rial, available_rial, prices_source, ...ai } = read.wallet;
	return {
		mode,
		balance_rial,
		held_rial,
		available_rial,
		holds: read.holds,
		totals: read.totals,
		prices: { ...ai, ai_models: read.ai_models, units: [...read.units, ...features] },
		prices_source
	};
}

export async function walletLedger(before?: number | null, limit = 50): Promise<{ items: LedgerEntry[]; next: number | null }> {
	const qs = new URLSearchParams({ limit: String(limit) });
	if (before) qs.set('before', String(before));
	const read = await request<{ page: { next: number | null }; entries: LedgerEntry[] }>('GET', `/v1/reads/kernel.wallet_ledger?${qs}`);
	return { items: read.entries, next: read.page.next };
}
