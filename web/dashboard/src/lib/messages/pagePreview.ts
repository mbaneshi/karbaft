export const PAGE_PREVIEW = {
	title: 'پیش‌نمایش صفحه',
	width: 'عرض پیش‌نمایش',
	phone: 'گوشی',
	desktop: 'رایانه',
	loading: 'در حال کشیدن صفحه…',
	failed: 'پیش‌نمایش در دسترس نیست؛ ویرایش شما همچنان بالا می‌ماند.',
	open: 'پیش‌نمایش'
} as const;

/** Said to screen readers after a block moves. */
export const movedTo = (name: string, n: string) => `«${name}» به جای ${n} رفت.`;
