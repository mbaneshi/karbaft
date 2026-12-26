import { bilingual } from '$lib/i18n';
import { PAGE_PREVIEW as EN_PAGE_PREVIEW, movedTo as EN_movedTo } from './en/pagePreview';
import { PAGE_PREVIEW as PT_PAGE_PREVIEW, movedTo as PT_movedTo } from './pt/pagePreview';

export const PAGE_PREVIEW = bilingual({
	title: 'پیش‌نمایش صفحه',
	width: 'عرض پیش‌نمایش',
	phone: 'گوشی',
	desktop: 'رایانه',
	loading: 'در حال کشیدن صفحه…',
	failed: 'پیش‌نمایش در دسترس نیست؛ ویرایش شما همچنان بالا می‌ماند.',
	incomplete: 'یک بخش هنوز کامل نیست؛ پیش‌نمایش پس از کامل شدنش به‌روز می‌شود.',
	badField: (n: string, block: string, field: string) => `در بخش ${n}، «${block}»، خانهٔ «${field}» درست نیست.`,
	more: (n: string) => `و ${n} مورد دیگر.`,
	stale: 'تصویر زیر پیش از این تغییر است.',
	open: 'پیش‌نمایش'
} as const, EN_PAGE_PREVIEW, PT_PAGE_PREVIEW);

/** Said to screen readers after a block moves. */
export const movedTo = bilingual((name: string, n: string) => `«${name}» به جای ${n} رفت.`, EN_movedTo, PT_movedTo);
