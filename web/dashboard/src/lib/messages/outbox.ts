import { bilingual } from '$lib/i18n';
import { OUTBOX as EN_OUTBOX, OUTBOX_RETRY_ERRORS as EN_OUTBOX_RETRY_ERRORS } from './en/outbox';
import { OUTBOX as PT_OUTBOX, OUTBOX_RETRY_ERRORS as PT_OUTBOX_RETRY_ERRORS } from './pt/outbox';

/** Copy for the failed-sends page (H0-9): outgoing SMS and Bale messages that failed after retries. */
export const OUTBOX = bilingual({
	nav: 'ارسال‌های ناموفق',
	title: 'ارسال‌های ناموفق',
	intro:
		'پیامک‌هایی که سایت برای کاربرانش می‌فرستد (مثل یادآوری نوبت) و پیام‌های بله‌ای که برای شما می‌فرستد، اگر پس از چند بار تلاش نرسند این‌جا می‌آیند. «ارسال دوباره» همان پیام را دوباره می‌فرستد. متن پیام‌ها برای حفظ حریم خصوصی نشان داده نمی‌شود.',
	total: (n: number) => `${n.toLocaleString('fa-IR')} ارسال ناموفق`,
	undelivered: (n: number) => `${n.toLocaleString('fa-IR')} پیامک در ۷ روز گذشته فرستاده شد ولی به گوشی نرسید`,
	notArrived: 'به گوشی نرسید',
	notKnown: 'معلوم نیست رسیده یا نه',
	/** Above "send again" on such a message. */
	askFirst: 'جوابی نیامد و شاید رسیده باشد. پیش از ارسال دوباره بپرسید، وگرنه شاید دو بار برسد.',
	/** Beside such a message, in place of "send again". */
	noResend: 'خودکار دوباره فرستاده نمی‌شود. اگر مهم است، زنگ بزنید.',
	empty: 'هیچ ارسال ناموفقی نیست.',
	waitingTitle: 'ارسال ناموفقی ثبت نشده، اما هنوز همه نرسیده‌اند.',
	waiting: (n: string, since: string) => `${n} پیام هنوز فرستاده نشده و دوباره تلاش می‌شود (قدیمی‌ترین از ${since}).`,
	emptyText: 'اگر پیامی پس از چند بار تلاش نرسد، این‌جا می‌آید.',
	channel: 'کانال',
	recipient: 'گیرنده',
	created: 'زمان ثبت',
	failed: 'زمان آخرین تلاش',
	attempts: 'تلاش‌ها',
	error: 'جزئیات خطا',
	reason: 'علت',
	retry: 'ارسال دوباره',
	retried: 'پیام دوباره در صف ارسال قرار گرفت.',
	expired: 'متن پیام طبق سیاست نگهداری پاک شده و ارسال دوباره ممکن نیست.',
	channels: {
		bale: 'بله',
		sms: 'پیامک'
	} as Record<string, string>
}, EN_OUTBOX, PT_OUTBOX);

/** Persian copy for the root error code of a refused retry. */
export const OUTBOX_RETRY_ERRORS: Record<string, string> = bilingual({
	'outbox.not_failed': 'این پیام دیگر ناموفق نیست.',
	'outbox.body_removed': 'متن پیام طبق سیاست نگهداری پاک شده و ارسال دوباره ممکن نیست.',
	'do_not_contact': 'گیرنده گفته تماس نگیرید؛ این پیام دوباره فرستاده نمی‌شود.',
	'unreadable_no': 'پرونده‌ای خوانده نمی‌شود و شاید در آن نوشته باشد «تماس نگیرید». تا درست نشود، این پیام دوباره فرستاده نمی‌شود.'
}, EN_OUTBOX_RETRY_ERRORS, PT_OUTBOX_RETRY_ERRORS);
