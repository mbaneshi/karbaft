import type { WalletStatus } from '../src/lib/types';

/** A wallet as the two reads answer it: `kernel.wallet` and `kernel.wallet_features`. */
export function walletReads(w: WalletStatus) {
	const { mode, balance_rial, held_rial, available_rial, holds, totals, prices, prices_source } = w;
	const { ai_models, units, ...ai } = prices;
	const feature = (u: { capability: string }) => u.capability.startsWith('feature:');
	return {
		wallet: {
			wallet: { mode, balance_rial, held_rial, available_rial, prices_source, ...ai },
			holds,
			totals,
			ai_models,
			units: units.filter((u) => !feature(u))
		},
		features: { features: units.filter(feature) }
	};
}
