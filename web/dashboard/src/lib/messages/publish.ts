import { faDigits } from '$lib/components/digits';
import { bilingual } from '$lib/i18n';
import { PUBLISH as EN } from './en/publish';
import { PUBLISH as PT } from './pt/publish';

/** Copy for publishing from a record's header. */
export const PUBLISH = bilingual({
	publish: 'انتشار',
	saveAndPublish: 'ذخیره و انتشار',
	unpublish: 'برداشتن از انتشار',
	saveFirst: 'اول تغییرها را ذخیره کنید.',
	published: 'منتشر شد.',
	see: 'دیدن در سایت',
	unpublished: 'از انتشار برداشته شد.',
	confirmTitle: 'از انتشار برداشته شود؟',
	confirmText: 'بازدیدکنندگان دیگر آن را نمی‌بینند. متن و تنظیم‌ها پاک نمی‌شود.',
	keep: 'منتشر بماند',
	headingSkip: (from: number, to: number) =>
		`ترتیب تیترها: بعد از تیتر سطح ${faDigits(from)} یک‌باره تیتر سطح ${faDigits(to)} آمده است.`,
	headingMains: (count: number) => `این صفحه ${faDigits(count)} تیتر اصلی دارد؛ بهتر است یکی باشد.`
} as const, EN, PT);
