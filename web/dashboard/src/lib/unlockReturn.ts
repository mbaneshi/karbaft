/**
 * The way from a locked feature's sheet to the wallet and back. Only a module
 * id travels; the return path is fixed and built from it here.
 */
import { MAX_TOPUP_RIAL, MIN_TOPUP_RIAL } from './walletLimits';

const KEY = 'karb.unlock.return';

/** `raw` if it has the shape of a module id, else nothing. */
export const featureId = (raw: string | null): string | null => (raw && /^[a-z][a-z0-9_]*$/.test(raw) ? raw : null);

/** The features page with that feature's sheet open (under the dashboard base). */
export const featurePath = (id: string) => `/modules?unlock=${id}`;

/** The wallet's top-up form for a shortfall, its amount kept inside the server's limits. */
export const topupPath = (id: string, missing: number) =>
	`/wallet?amount=${Math.min(Math.max(missing, MIN_TOPUP_RIAL), MAX_TOPUP_RIAL)}&for=${id}`;

/** An amount from the address bar, only when the server would take it. */
export function prefillAmount(raw: string | null): number | null {
	const n = raw && /^\d+$/.test(raw) ? Number(raw) : NaN;
	return n >= MIN_TOPUP_RIAL && n <= MAX_TOPUP_RIAL ? n : null;
}

/** Kept in this tab while the payer is at the gateway; `null` forgets it. */
export function rememberFeature(id: string | null): void {
	try {
		if (id) sessionStorage.setItem(KEY, id);
		else sessionStorage.removeItem(KEY);
	} catch {
		/* no storage: the payer stays on the wallet page */
	}
}

export function rememberedFeature(): string | null {
	try {
		return featureId(sessionStorage.getItem(KEY));
	} catch {
		return null;
	}
}
