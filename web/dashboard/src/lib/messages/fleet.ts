import { faDigits } from '$lib/components/digits';

/** Copy for the customer-sites page (#190): what each host's agent last reported. */
export const FLEET = {
	nav: 'سایت‌های مشتری',
	title: 'سایت‌های مشتری',
	intro: 'هر سرور میزبان سایت‌های مشتری‌ها یک عامل دارد که وضعیت را گزارش می‌دهد. این‌جا آخرین گزارش هر سرور را می‌بینید.',
	empty: 'هنوز سروری گزارش نداده است.',
	emptyText: 'وقتی نخستین سرور گزارش بدهد، این‌جا نشان داده می‌شود.',
	lastReport: 'آخرین گزارش',
	lastHealthy: 'آخرین گزارش سالم',
	silent: 'بی‌خبر',
	neverHealthy: 'هیچ گزارش سالمی نرسیده است.',
	noReportYet: 'هنوز گزارشی نرسیده است.',
	disk: 'فضای آزاد دیسک',
	diskUnknown: 'نامعلوم',
	offsiteSent: 'آخرین ارسال بیرون از سرور',
	noSites: 'این سرور سایتی گزارش نکرده است.',
	cols: {
		site: 'سایت',
		domain: 'دامنه',
		version: 'نسخه',
		ready: 'آماده',
		backup: 'آخرین پشتیبان',
		offsite: 'آخرین نسخهٔ بیرون از سرور'
	},
	ready: 'آماده',
	notReady: 'آماده نیست',
	has: 'دارد',
	hasNot: 'ندارد',
	none: '—',
	/** Host-level badge text for an `error` kind; `null` when the kind is unknown (show it raw). */
	errorLabel(kind: string): string | null {
		const http = /^http (\d+)$/.exec(kind);
		if (http) return `خطای سرور ${faDigits(http[1])}`;
		return (
			{
				unreachable: 'دسترس‌ناپذیر',
				auth: 'امضا پذیرفته نشد (ساعت سرور را بررسی کنید)',
				decode: 'پاسخ نامعتبر',
				mismatch: 'سرور دیگری پاسخ داد',
				stored: 'گزارش ذخیره‌شده خوانده نشد'
			} as Record<string, string>
		)[kind] ?? null;
	}
};

/** "۵ دقیقه پیش" style age for a number of seconds. */
export function ageText(secs: number): string {
	const s = Math.max(0, Math.floor(secs));
	if (s < 60) return 'هم‌اکنون';
	const m = Math.floor(s / 60);
	if (m < 60) return `${faDigits(m)} دقیقه پیش`;
	const h = Math.floor(m / 60);
	if (h < 48) return `${faDigits(h)} ساعت پیش`;
	return `${faDigits(Math.floor(h / 24))} روز پیش`;
}

/** The leading kind of an `error` text (`http 502`, `auth`, ...), dropping any appended note. */
export function errorKind(error: string): string {
	const http = /^http \d+/.exec(error);
	if (http) return http[0];
	return error.split(/[\s:;,]/)[0];
}

const GIB = 1024 ** 3;
const MIB = 1024 ** 2;
/** Free disk in Persian digits; `null` (the agent could not read it) is unknown. A real 0 is a full disk. */
export function diskText(bytes: number | null): string {
	if (bytes === null) return FLEET.diskUnknown;
	const [n, unit] = bytes >= GIB ? [bytes / GIB, 'گیگابایت'] : [bytes / MIB, 'مگابایت'];
	return `${new Intl.NumberFormat('fa-IR', { maximumFractionDigits: 1 }).format(n)} ${unit}`;
}
