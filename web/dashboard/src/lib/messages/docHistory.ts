import { bilingual } from '$lib/i18n';
import { DOC_HISTORY as EN_DOC_HISTORY } from './en/docHistory';
import { DOC_HISTORY as PT_DOC_HISTORY } from './pt/docHistory';

/** Copy for the version history of a page and the site theme (stage 7, #725). */
export const DOC_HISTORY = bilingual({
	title: 'نسخه‌ها',
	intro: 'هر ذخیره یک نسخه می‌سازد. نسخهٔ نگه‌داشته‌شده با پاک‌سازی روزانه حذف نمی‌شود.',
	empty: 'هنوز نسخه‌ای ثبت نشده است.',
	version: (n: string) => `نسخهٔ ${n}`,
	current: 'نسخهٔ فعلی',
	kept: 'نگه‌داشته‌شده',
	view: 'مشاهده',
	revert: 'بازگرداندن این نسخه',
	revertTitle: 'این نسخه بازگردانده شود؟',
	revertText: 'نسخهٔ فعلی از بین نمی‌رود؛ بازگرداندن یک نسخهٔ تازه می‌سازد و می‌توانید دوباره برگردید.',
	revertConfirm: 'بله، بازگردان',
	cancel: 'انصراف',
	reverted: 'نسخه بازگردانده شد.',
	keep: 'نگه داشتن این نسخه',
	unkeep: 'رها کردن این نسخه',
	kept_toast: 'این نسخه نگه داشته شد.',
	unkept_toast: 'این نسخه دیگر نگه داشته نمی‌شود.',
	stale: 'این صفحه در این فاصله تغییر کرده است؛ صفحه را دوباره باز کنید.',
	older: 'تغییرات قدیمی‌تر',
	olderHide: 'پنهان کردن تغییرات قدیمی‌تر',
	more: 'نسخه‌های بیشتر',
	close: 'بستن',
	viewing: (n: string) => `مشاهدهٔ نسخهٔ ${n} (فقط‌خواندنی)`,
	loadFailed: 'نسخه‌ها بارگذاری نشد.',
	viewRegion: 'نمایش نسخه',
	unsaved: 'تغییرات ذخیره‌نشدهٔ فرم از بین می‌رود.',
	staleTheme: 'تنظیمات ظاهر سایت در این فاصله تغییر کرده است؛ صفحه را دوباره باز کنید.'
}, EN_DOC_HISTORY, PT_DOC_HISTORY);
