/** Copy for the failed-messages page (H0-9). */
export const OUTBOX = {
	nav: 'پیام‌های ارسال‌نشده',
	title: 'پیام‌های ارسال‌نشده',
	intro:
		'پیام‌هایی که پس از چند بار تلاش فرستاده نشدند. متن پیام‌ها برای حفظ حریم خصوصی این‌جا نشان داده نمی‌شود.',
	total: (n: number) => `${n.toLocaleString('fa-IR')} پیام ارسال‌نشده`,
	empty: 'همه‌ی پیام‌ها فرستاده شده‌اند.',
	emptyText: 'اگر پیامی پس از چند بار تلاش فرستاده نشود، این‌جا می‌آید.',
	channel: 'کانال',
	recipient: 'گیرنده',
	created: 'زمان ثبت',
	failed: 'زمان آخرین تلاش',
	attempts: 'تلاش‌ها',
	error: 'جزئیات خطا',
	retry: 'ارسال دوباره',
	retried: 'پیام دوباره در صف ارسال قرار گرفت.',
	expired: 'متن پیام طبق سیاست نگهداری پاک شده و ارسال دوباره ممکن نیست.',
	channels: {
		bale: 'بله'
	} as Record<string, string>
};

/** Persian copy for the root error code of a refused retry. */
export const OUTBOX_RETRY_ERRORS: Record<string, string> = {
	'outbox.not_failed': 'این پیام دیگر ناموفق نیست.',
	'outbox.body_removed': 'متن پیام طبق سیاست نگهداری پاک شده و ارسال دوباره ممکن نیست.'
};
