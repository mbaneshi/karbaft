import { bilingual } from '$lib/i18n';
import { LANGUAGES as EN_LANGUAGES } from './en/languages';
import { LANGUAGES as PT_LANGUAGES } from './pt/languages';

/** Copy for the languages screen: which extra languages the site is offered in. */
export const LANGUAGES = bilingual({
	nav: 'زبان‌ها',
	title: 'زبان‌های سایت',
	intro:
		'زبان‌های دیگری را که سایت به آن‌ها هم دیده شود انتخاب کنید. پس از روشن کردن هر زبان، ترجمه‌اش را در صفحهٔ «ترجمه‌ها» بنویسید؛ هر صفحه وقتی به آن زبان باز می‌شود که همه‌اش ترجمه و منتشر شده باشد.',
	base: 'زبان اصلی',
	baseHint: 'زبانی که سایت را به آن می‌نویسید. از اینجا عوض نمی‌شود.',
	others: 'زبان‌های دیگر',
	names: { fa: 'فارسی', ar: 'عربی', en: 'انگلیسی', pt: 'پرتغالی' } as Record<string, string>,
	about: {
		ar: 'صفحه‌های عربی، راست به چپ، در نشانی‌هایی که با ‎/ar‎ شروع می‌شوند.',
		en: 'صفحه‌های انگلیسی، چپ به راست، در نشانی‌هایی که با ‎/en‎ شروع می‌شوند.',
		pt: 'صفحه‌های پرتغالی، چپ به راست، در نشانی‌هایی که با ‎/pt‎ شروع می‌شوند.'
	} as Record<string, string>,
	switched: (name: string, on: boolean) => `${name} ${on ? 'روشن' : 'خاموش'} شد.`,
	offHint: 'با خاموش کردن یک زبان، صفحه‌های آن برای بازدیدکننده بسته می‌شود؛ ترجمه‌هایش می‌ماند.',
	toTranslations: 'نوشتن ترجمه‌ها',
	failed: 'تغییر ذخیره نشد:',
	conflict: 'در این فاصله کس دیگری زبان‌ها را عوض کرده است. صفحه وضعیت تازه را نشان می‌دهد؛ دوباره امتحان کنید.'
}, EN_LANGUAGES, PT_LANGUAGES);
