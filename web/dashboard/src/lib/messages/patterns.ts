import { bilingual } from '$lib/i18n';
import { PATTERNS as EN_PATTERNS } from './en/patterns';
import { PATTERNS as PT_PATTERNS } from './pt/patterns';

/** Copy for the catalog patterns (list → detail, entity form; issue #89, FD-27). */
export const PATTERNS = bilingual({
	search: 'جست‌وجو',
	searchIn: (plural: string) => `جست‌وجو در ${plural}`,
	create: (label: string) => `افزودن ${label}`,
	open: (title: string) => `باز کردن ${title}`,
	details: 'جزئیات',
	history: 'تاریخچه',
	historyFailed: 'تاریخچه بارگذاری نشد.',
	loadingRow: 'در حال بارگذاری ردیف',
	rowFailed: 'این ردیف بارگذاری نشد.',
	edit: 'ویرایش',
	newTitle: (label: string) => `${label} تازه`,
	editTitle: (label: string) => `ویرایش ${label}`,
	save: 'ذخیره',
	saved: 'ذخیره شد.',
	created: 'افزوده شد.',
	deleted: 'حذف شد.',
	cancel: 'انصراف',
	delete: 'حذف',
	confirmDelete: (title: string) => `«${title}» حذف شود؟`,
	confirmDeleteText: 'این کار در تاریخچه ثبت می‌شود و از همین صفحه برنمی‌گردد.',
	confirmYes: 'بله، حذف شود',
	reload: 'بارگذاری دوباره',
	related: (table: string) => `رفتن به ردیف مرتبط در ${table}`,
	masked: 'پوشیده',
	hidden: 'نمایش داده نمی‌شود',
	rial: 'ریال',
	fixErrors: 'چند مورد را باید اصلاح کنید.',
	readOnly: 'فقط خواندنی',
	discardTitle: 'تغییرات ذخیره نشده‌اند',
	discardText: 'اگر فرم را ببندید، آنچه نوشته‌اید از بین می‌رود.',
	keepEditing: 'ادامهٔ ویرایش',
	clearSearch: 'پاک کردن جست‌وجو',
	clearBoth: 'پاک کردن جست‌وجو و فیلترها',
	noMatchText: 'عبارت یا فیلتر دیگری را امتحان کنید.',
	tools: 'فیلتر و ستون‌ها',
	toolsWith: (n: string) => `فیلتر و ستون‌ها (${n})`,
	discard: 'بستن بدون ذخیره'
}, EN_PATTERNS, PT_PATTERNS);
