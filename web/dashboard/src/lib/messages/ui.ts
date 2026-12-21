import { bilingual } from '$lib/i18n';
import { UI as EN_UI, REVISION_EVENTS as EN_REVISION_EVENTS, timeIn as enTimeIn } from './en/ui';

/** Copy for the generic entity pages. */
export const UI = bilingual({
	search: 'جستجو',
	new: 'جدید',
	title: 'عنوان',
	updatedAt: 'آخرین تغییر',
	more: 'بیشتر',
	empty: 'موردی نیست.',
	notFound: 'این بخش پیدا نشد.',
	saved: 'ذخیره شد',
	confirmDelete: 'مطمئنید؟',
	confirmYes: 'بله، حذف شود',
	cancel: 'انصراف',
	delete: 'حذف',
	reload: 'بارگذاری دوباره',
	addBlockHere: 'افزودن بلوک در این بخش',
	pickBlockHint: 'بلوکی را که می‌خواهید به این بخش اضافه شود انتخاب کنید.',
	blockVariant: 'چیدمان',
	sectionBand: 'رنگ زمینه‌ی بخش',
	sectionStyle: 'ظاهر بخش',
	blockStyle: 'ظاهر بلوک',
	bandNone: 'همرنگ صفحه',
	bandLight: 'روشن',
	bandMuted: 'ملایم',
	bandBrand: 'رنگ برند',
	bandInverse: 'معکوس',
	addBlock: 'افزودن بلوک',
	missingBlock: 'بلوکی را که می‌خواهید نمی‌بینید؟',
	aboutBlocks: 'بلوک چیست و چه بلوک‌هایی هست؟',
	addSection: 'افزودن بخش',
	section: 'بخش',
	removeSection: 'حذف بخش',
	removeBlock: 'حذف بلوک',
	moveUp: 'بردن به بالا',
	drag: 'کشیدن',
	moveDown: 'بردن به پایین',
	addItem: 'افزودن مورد',
	removeItem: 'حذف مورد',
	markdownWrite: 'نوشتن',
	markdownPreview: 'پیش‌نمایش',
	refHint: 'نام را بنویسید تا پیدا شود.',
	refClear: 'برداشتن انتخاب',
	refRemoved: 'حذف‌شده',
	pickImage: 'انتخاب از فایل‌ها',
	uploadImage: 'بارگذاری تصویر تازه',
	imageDialog: 'انتخاب تصویر',
	imageDialogHint: 'یکی از تصویرهای سایت را انتخاب کنید یا تصویر تازه‌ای بارگذاری کنید.',
	noImages: 'هنوز تصویری بارگذاری نشده است.',
	imageLoadFailed: 'فهرست تصویرها باز نشد.',
	imageNotPublic: 'این فایل تصویر عمومی سایت نیست و در صفحه نمایش داده نمی‌شود. تصویر را دوباره با «بارگذاری تصویر تازه» بگذارید.',
	imageUploadFailed: 'بارگذاری تصویر انجام نشد.',
	uploading: 'در حال بارگذاری…',
	imageAddress: 'یا نشانی تصویر',
	removeImage: 'برداشتن تصویر',
	linkNone: 'بدون پیوند',
	linkCustom: 'نشانی دلخواه…',
	linkAddress: 'نشانی پیوند',
	linkHint: 'نشانی یک سایت، یا شمارهٔ تلفن برای تماس.',
	homePage: 'صفحهٔ خانه',
	blogPage: 'وبلاگ',
	resetToDefault: 'بازگشت به پیش‌فرض',
	day: 'روز',
	month: 'ماه',
	year: 'سال',
	hour: 'ساعت',
	minute: 'دقیقه',
	timeInIran: 'به وقت ایران',
	dayFirst: 'اول روز را انتخاب کنید، بعد ساعت را.',
	revisions: 'تاریخچه',
	restore: 'بازگردانی',
	restoredNotice: 'این نسخه بازگردانده شد، اما هنوز ذخیره نشده است.'
} as const, EN_UI);

/** Revision event verbs (`created` / `updated` / `deleted`) as Persian labels. */
export const REVISION_EVENTS: Record<string, string> = bilingual<Record<string, string>>(
	{
		created: 'ایجاد',
		updated: 'ویرایش',
		deleted: 'حذف'
	},
	EN_REVISION_EVENTS
);

/** The date-time field's hint for a site outside Iran's timezone. */
export const timeIn = bilingual((tz: string) => `به وقت ${tz}`, enTimeIn);
