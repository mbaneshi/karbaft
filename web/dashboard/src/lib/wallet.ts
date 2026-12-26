import { bilingual } from '$lib/i18n';
import { WALLET as EN_WALLET } from './messages/en/wallet';
import { WALLET as PT_WALLET } from './messages/pt/wallet';
import { MAX_TOPUP_RIAL, MIN_TOPUP_RIAL } from './walletLimits';

/** The smallest and largest top-up the server accepts, in rial. */
export { MAX_TOPUP_RIAL, MIN_TOPUP_RIAL };

/** Leaves the dashboard for the payment gateway (a full page load). */
export function goToGateway(url: string) {
	window.location.assign(url);
}

export const WALLET = bilingual({
	nav: 'کیف پول',
	title: 'کیف پول',
	topupTitle: 'افزایش اعتبار',
	amount: 'مبلغ (ریال)',
	hint: `کمینه ${MIN_TOPUP_RIAL.toLocaleString('fa-IR')} و بیشینه ${MAX_TOPUP_RIAL.toLocaleString('fa-IR')} ریال. پس از پرداخت در درگاه زیبال به همین صفحه بازمی‌گردید.`,
	submit: 'پرداخت',
	tooLow: `مبلغ باید دست‌کم ${MIN_TOPUP_RIAL.toLocaleString('fa-IR')} ریال باشد.`,
	tooHigh: `مبلغ باید حداکثر ${MAX_TOPUP_RIAL.toLocaleString('fa-IR')} ریال باشد.`,
	thenFeature: 'پس از تأیید پرداخت، به همان امکان برمی‌گردید.',
	backToFeature: 'بازگشت به امکان',
	status: {
		ok: 'پرداخت تأیید شد و اعتبار کیف پول افزایش یافت.',
		failed: 'پرداخت انجام نشد یا لغو شد. مبلغی کسر نشده است.',
		mismatch: 'مبلغ پرداخت‌شده با مبلغ درخواست یکی نبود؛ اعتباری افزوده نشد. با پشتیبانی تماس بگیرید.',
		pending: 'نتیجه‌ی پرداخت هنوز روشن نیست؛ چند دقیقه‌ی دیگر خودکار بررسی می‌شود.',
		unknown: 'این پرداخت شناخته نشد.'
	} as Record<string, string>
}, EN_WALLET, PT_WALLET);
