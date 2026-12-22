/** Copy of the sales desk (#377): every deal in one table. */
import { faDigits } from '$lib/components/digits';
import { bilingual } from '$lib/i18n';
import { SALES as EN_SALES } from './en/sales';

export const SALES = bilingual({
	title: 'میز فروش',
	intro: 'همهٔ فرصت‌های فروش در یک جدول: کسب‌وکار، شهر، تلفن، مرحله، پیگیری بعدی و آخرین کار انجام‌شده.',
	menu: 'میز فروش',
	off: 'بخش مشتریان برای این سایت روشن نیست.',
	empty: 'هنوز فرصتی ثبت نشده است',
	emptyText: 'کسب‌وکارها را از فایل وارد کنید یا یک فرصت فروش تازه بسازید.',
	importAction: 'وارد کردن از فایل',
	pipelineAction: 'خط فروش (ستونی)',
	all: 'همه',
	search: 'جست‌وجو',
	searchHint: 'نام کسب‌وکار، عنوان، شهر یا تلفن',
	city: 'شهر',
	allCities: 'همهٔ شهرها',
	category: 'دسته',
	allCategories: 'همهٔ دسته‌ها',
	dueOnly: 'فقط پیگیری‌های امروز و عقب‌افتاده',
	shown: (n: number, of: number) => `${faDigits(n)} از ${faDigits(of)} فرصت`,
	noMatch: 'هیچ فرصتی با این فیلترها پیدا نشد.',
	clear: 'پاک کردن فیلترها',
	colBusiness: 'کسب‌وکار',
	colCity: 'شهر',
	colPhone: 'تلفن',
	colStage: 'مرحله',
	colFollowUp: 'پیگیری بعدی',
	colLast: 'آخرین کار',
	colDemo: 'دمو',
	colValue: 'ارزش',
	overdue: 'عقب افتاده',
	today: 'امروز',
	stale: 'بی‌حرکت',
	noContact: 'تماس نگیرید',
	hasDemo: 'دارد',
	none: '—',
	toman: (n: string) => `${n} تومان`,
	activitiesFailed: 'فعالیت‌ها خوانده نشد؛ ستون «آخرین کار» خالی است.',
	businessesFailed: 'کسب‌وکارها خوانده نشد؛ شهر و تلفن خالی است.'
}, EN_SALES);
