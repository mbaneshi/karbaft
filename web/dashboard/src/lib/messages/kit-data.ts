import { bilingual } from '$lib/i18n';
import { KIT_DATA as EN_KIT_DATA } from './en/kit-data';
import { KIT_DATA as PT_KIT_DATA } from './pt/kit-data';

/** Copy for the dashboard kit's data components (W2-B2, issue #87). */
export const KIT_DATA = bilingual({
	// table
	selectRow: (label: string) => `انتخاب ردیف ${label}`,
	selectPage: 'انتخاب همهٔ ردیف‌های این صفحه',
	selected: (n: string) => `${n} ردیف انتخاب شده`,
	nextPage: 'صفحهٔ بعد',
	prevPage: 'صفحهٔ قبل',
	page: (n: string) => `صفحهٔ ${n}`,
	pagination: 'صفحه‌بندی',
	columns: 'ستون‌ها',
	columnsHint: 'ستون‌هایی که دیده می‌شوند',
	filters: 'فیلترها',
	addFilter: 'افزودن فیلتر',
	applyFilter: 'افزودن',
	cancel: 'انصراف',
	removeFilter: (text: string) => `حذف فیلتر ${text}`,
	clearFilters: 'حذف همهٔ فیلترها',
	filterColumn: 'ستون',
	filterOp: 'شرط',
	filterValue: 'مقدار',
	filterValueMissing: 'یک مقدار وارد کنید.',
	masked: 'پوشیده',
	reveal: 'نمایش',
	revealOf: (label: string) => `نمایش ${label}`,
	revealFailed: 'نمایش ممکن نشد.',
	maskedLabel: 'دادهٔ شخصی، پوشیده',
	hidden: 'نمایش داده نمی‌شود',
	all: 'همه',
	countOf: (shown: string, all: string, noun: string) => `${shown} از ${all} ${noun}`,
	countOnly: (n: string, noun: string) => `${n} ${noun}`,
	empty: 'خالی',
	yes: 'بله',
	no: 'خیر',
	binary: 'دادهٔ دودویی',
	noRows: 'ردیفی پیدا نشد',
	noRowsText: 'فیلترها را تغییر دهید یا بعداً سر بزنید.',
	loadFailed: 'ردیف‌ها بارگذاری نشدند.',
	loadingRows: 'در حال بارگذاری ردیف‌ها',
	ops: {
		eq: 'برابر با',
		ne: 'نابرابر با',
		lt: 'کمتر از',
		lte: 'کمتر یا برابر',
		gt: 'بیشتر از',
		gte: 'بیشتر یا برابر',
		contains: 'شامل',
		is_null: 'خالی است',
		not_null: 'خالی نیست'
	},

	// charts
	showTable: 'نمایش جدول داده',
	hideTable: 'پنهان کردن جدول داده',
	explore: 'با کلیدهای جهت، مقدارها را یکی‌یکی بخوانید.',
	legend: 'راهنمای رنگ‌ها',
	total: 'جمع',
	other: 'سایر',
	share: 'سهم',
	category: 'دسته',
	day: 'روز',
	noData: 'داده‌ای برای نمایش نیست.',

	// stat card
	previous: 'دورهٔ قبل',
	more: (pct: string) => `${pct} بیشتر از دورهٔ قبل`,
	less: (pct: string) => `${pct} کمتر از دورهٔ قبل`,
	same: 'بدون تغییر نسبت به دورهٔ قبل',
	noPrevious: 'دورهٔ قبل داده‌ای ندارد',

	// map
	province: 'استان',
	country: 'کشور',
	noValue: 'بدون داده',
	mapTop: (list: string) => `بیشترین: ${list}.`,
	unknownPlace: 'نامعلوم',

	// json and diff
	json: 'دادهٔ JSON',
	items: (n: string) => `${n} مورد`,
	keys: (n: string) => `${n} کلید`,
	field: 'فیلد',
	before: 'پیش از',
	after: 'پس از',
	unchanged: (n: string) => `${n} فیلد بدون تغییر`,
	version: (n: string) => `نسخهٔ ${n}`,
	by: (actor: string) => `به دست ${actor}`,
	events: { created: 'ساخته شد', updated: 'ویرایش شد', deleted: 'حذف شد' },
	noHistory: 'این ردیف هنوز تاریخچه‌ای ندارد.',
	historyOf: 'تاریخچهٔ ردیف'
} as const, EN_KIT_DATA, PT_KIT_DATA);
