import { request } from './core';

/** A plan's limits: snake_case keys to non-negative integers (bytes, counts). */
export type Quotas = Record<string, number>;

/** Well-known quota keys the engine's capabilities read. */
export const QUOTA = {
	storageBytes: 'storage_bytes',
	maxFileBytes: 'max_file_bytes',
	shareLinks: 'share_links'
} as const;

export interface Plan {
	id: string;
	slug: string;
	name: string;
	description: string;
	/** Whole rials (a multiple of 10: whole toman). */
	price_rial: number;
	duration_days: number;
	quotas: Quotas;
	active: boolean;
	position: number;
	version: number;
	created_at: string;
	updated_at: string;
}

/** `plans.save` input: no `id` creates a plan; `id` + `version` edits one. */
export interface PlanInput {
	id?: string;
	version?: number;
	slug: string;
	name: string;
	description: string;
	price_rial: number;
	duration_days: number;
	quotas: Quotas;
	active: boolean;
	position: number;
}

export type PurchaseStatus = 'pending' | 'paid' | 'failed' | 'expired' | 'refunded';

export interface Purchase {
	id: string;
	at: string;
	/** The end user (an opaque id from end-user sign-in). */
	subject_id: string;
	plan_id: string;
	plan_name: string;
	amount_rial: number;
	duration_days: number;
	quotas: Quotas;
	status: PurchaseStatus;
	receipt_no: number | null;
	paid_at: string | null;
	ref_number: string | null;
	refund_rial: number | null;
	refunded_at: string | null;
	refund_note: string | null;
	einvoice_ref: string | null;
	starts_at: string | null;
	expires_at: string | null;
}

export interface Entitlement {
	id: string;
	plan_id: string;
	purchase_id: string;
	quotas: Quotas;
	starts_at: string;
	expires_at: string;
}

export const PLANS_PATH = '/v1/plans';

export const plans = () => request<{ items: Plan[] }>('GET', PLANS_PATH);
export const savePlan = (input: PlanInput) => request<Plan>('POST', PLANS_PATH, input);
export const purchases = (opts: { before?: string | null; paid?: boolean; limit?: number } = {}) => {
	const qs = new URLSearchParams({ limit: String(opts.limit ?? 50) });
	if (opts.before) qs.set('before', opts.before);
	if (opts.paid) qs.set('paid', '1');
	return request<{ items: Purchase[]; next: string | null }>('GET', `${PLANS_PATH}/purchases?${qs}`);
};
/** Records a refund made by hand (outside the gateway) and revokes the plan. */
export const refundPurchase = (id: string, amountRial: number, note: string) =>
	request<Purchase>('POST', `${PLANS_PATH}/purchases/${encodeURIComponent(id)}/refund`, {
		amount_rial: amountRial,
		note
	});
export const subjectEntitlements = (subject: string) =>
	request<{ items: Entitlement[]; purchases: Purchase[] }>(
		'GET',
		`${PLANS_PATH}/entitlements?subject=${encodeURIComponent(subject)}`
	);
