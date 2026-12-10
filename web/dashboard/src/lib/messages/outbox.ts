/** Copy for the failed-sends page (H0-9): outgoing SMS and Bale messages that failed after retries. */
export const OUTBOX = {
	nav: 'ارسال‌های ناموفق',
	title: 'ارسال‌های ناموفق',
	intro:
		'پیامک‌هایی که سایت برای کاربرانش می‌فرستد (مثل کد ورود) و پیام‌های بله‌ای که برای شما می‌فرستد، اگر پس از چند بار تلاش نرسند این‌جا می‌آیند. «ارسال دوباره» همان پیام را دوباره می‌فرستد. متن پیام‌ها برای حفظ حریم خصوصی نشان داده نمی‌شود.',
	total: (n: number) => `${n.toLocaleString('fa-IR')} ارسال ناموفق`,
	empty: 'همهٔ پیامک‌ها و پیام‌های بله رسیدند.',
	emptyText: 'اگر پیامی پس از چند بار تلاش نرسد، این‌جا می‌آید.',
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
