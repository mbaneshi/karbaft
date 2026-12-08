import { request } from './core';
import type { LedgerEntry, WalletStatus } from '$lib/types';

export interface TopupStart {
	intent_id: string;
	track_id: string;
	redirect_url: string;
}
/** Opens a wallet top-up payment; returns the gateway page to send the payer to. */
export const topup = (amountRial: number) =>
	request<TopupStart>('POST', '/v1/wallet/topup', { amount_rial: amountRial });

export const wallet = () => request<WalletStatus>('GET', '/v1/wallet');
export const walletLedger = (before?: number | null, limit = 50) => {
	const qs = new URLSearchParams({ limit: String(limit) });
	if (before) qs.set('before', String(before));
	return request<{ items: LedgerEntry[]; next: number | null }>('GET', `/v1/wallet/ledger?${qs}`);
};
