import { MAX_TOPUP_RIAL, MIN_TOPUP_RIAL } from '../../walletLimits';

/** English twin of ../../wallet.ts (same shape). */
export const WALLET = {
	nav: 'Wallet',
	title: 'Wallet',
	topupTitle: 'Add credit',
	amount: 'Amount (rial)',
	hint: `Minimum ${MIN_TOPUP_RIAL.toLocaleString('en-US')} and maximum ${MAX_TOPUP_RIAL.toLocaleString('en-US')} rial. After paying at the Zibal gateway you return to this page.`,
	submit: 'Pay',
	tooLow: `The amount must be at least ${MIN_TOPUP_RIAL.toLocaleString('en-US')} rial.`,
	tooHigh: `The amount must be at most ${MAX_TOPUP_RIAL.toLocaleString('en-US')} rial.`,
	thenFeature: 'Once the payment is confirmed you go back to the feature.',
	backToFeature: 'Back to the feature',
	status: {
		ok: 'The payment was confirmed and the wallet credit went up.',
		failed: 'The payment did not go through or was cancelled. Nothing was charged.',
		mismatch: 'The amount paid did not match the amount requested; no credit was added. Contact support.',
		pending: 'The result of the payment is not clear yet; it will be checked again automatically in a few minutes.',
		unknown: 'This payment was not recognised.'
	} as Record<string, string>
};
