/** Copy for the generic entity pages. */
export const UI = {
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
	blockType: 'نوع بلوک',
	blockVariant: 'چیدمان',
	sectionBand: 'رنگ زمینه‌ی بخش',
	bandNone: 'همرنگ صفحه',
	bandLight: 'روشن',
	bandMuted: 'ملایم',
	bandBrand: 'رنگ برند',
	bandInverse: 'معکوس',
	addBlock: 'افزودن بلوک',
	addSection: 'افزودن بخش',
	section: 'بخش',
	removeSection: 'حذف بخش',
	removeBlock: 'حذف بلوک',
	moveUp: 'بالا',
	moveDown: 'پایین',
	addItem: 'افزودن مورد',
	removeItem: 'حذف مورد',
	markdownWrite: 'نوشتن',
	markdownPreview: 'پیش‌نمایش',
	revisions: 'تاریخچه',
	restore: 'بازگردانی',
	restoredNotice: 'این نسخه بازگردانده شد، اما هنوز ذخیره نشده است.'
} as const;

/** Revision event verbs (`created` / `updated` / `deleted`) as Persian labels. */
export const REVISION_EVENTS: Record<string, string> = {
	created: 'ایجاد',
	updated: 'ویرایش',
	deleted: 'حذف'
};
