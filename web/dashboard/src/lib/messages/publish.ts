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
	keep: 'منتشر بماند'
} as const, EN, PT);
