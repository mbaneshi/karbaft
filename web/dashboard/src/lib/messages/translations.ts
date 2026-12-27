import { bilingual } from '$lib/i18n';
import { TRANSLATIONS as EN_TRANSLATIONS } from './en/translations';
import { TRANSLATIONS as PT_TRANSLATIONS } from './pt/translations';

/** Copy for the translations screen (language layer, slice 2b). */
export const TRANSLATIONS = bilingual({
	nav: 'ترجمه‌ها',
	title: 'ترجمهٔ سایت',
	intro:
		'متن هر صفحه را کنار ترجمه‌اش ببینید و بنویسید. ترجمه‌ها تا وقتی «منتشر» نکنید فقط پیش‌نویس هستند و بازدیدکننده نمی‌بیند. متن فارسی سایت با ترجمه تغییر نمی‌کند.',
	noLanguage: 'هنوز زبان دومی برای سایت روشن نشده است.',
	noLanguageText: 'در صفحهٔ «زبان‌ها» عربی یا انگلیسی را روشن کنید؛ بعد ترجمه‌ها را همین‌جا بنویسید.',
	toLanguages: 'رفتن به «زبان‌ها»',
	languages: 'زبان',
	targets: 'بخش‌های سایت',
	siteName: 'نام و شعار سایت',
	chrome: 'منو و پایین صفحه',
	footer: 'پایین صفحهٔ دسته‌بندی‌شده',
	page: (title: string) => `صفحه: ${title}`,
	post: (title: string) => `نوشته: ${title}`,
	progress: (done: number, total: number) => `${done.toLocaleString('fa-IR')} از ${total.toLocaleString('fa-IR')} ترجمه شده`,
	base: 'متن فارسی',
	translation: 'ترجمه',
	save: 'ذخیرهٔ پیش‌نویس',
	saved: 'ترجمه ذخیره شد.',
	published: 'منتشر شده',
	publish: 'منتشر کن',
	publishHint: 'با انتشار، این صفحه به آن زبان برای بازدیدکنندگان باز می‌شود. همهٔ بخش‌ها باید ترجمه شده باشند.',
	states: { missing: 'ترجمه نشده', done: 'ترجمه شده', stale: 'متن فارسی عوض شده', orphan: 'بی‌متن' } as Record<string, string>,
	orphans: (n: number) => `${n.toLocaleString('fa-IR')} ترجمهٔ قدیمی که متن فارسی‌شان عوض یا حذف شده؛ نمایش داده نمی‌شوند.`,
	fields: {
		title: 'عنوان',
		block: (id: string, prop: string) => `بلوک «${id}» — ${prop}`,
		item: (id: string, list: string, prop: string) => `بلوک «${id}» — ${list}، ${prop}`,
		other: (p: string) => (p === 'body' ? 'متن' : p)
	},
	empty: 'این بخش متنی برای ترجمه ندارد.',
	errors: {
		'translation.lang_off': 'این زبان برای سایت روشن نیست.',
		'translation.incomplete': 'پیش از انتشار همهٔ بخش‌ها را ترجمه کنید.',
		'translation.untranslatable': 'این صفحه بلوک‌هایی از ماژول‌ها دارد که هنوز ترجمه‌پذیر نیستند؛ پیش‌نویس بماند.',
		'translation.invalid': 'متن ترجمه با این بخش از صفحه جور نیست (مثلاً بلندتر از حد مجاز است).',
		'translation.unknown_field': 'این بخش دیگر وجود ندارد. صفحه را دوباره باز کنید.'
	} as Record<string, string>
}, EN_TRANSLATIONS, PT_TRANSLATIONS);
