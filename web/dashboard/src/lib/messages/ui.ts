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
	restoredNotice: 'این نسخه بازگردانده شد، اما هنوز ذخیره نشده است.',
	baleLinked: 'وصل است',
	baleUnlink: 'قطع اتصال',
	baleGetCode: 'دریافت کد اتصال',
	baleSendCode: 'این کد را برای ربات بله بفرستید',
	baleExpiresIn: 'مهلت باقی‌مانده',
	baleExpired: 'مهلت کد تمام شد؛ کد تازه بگیرید.',
	baleFailed: 'کد اتصال گرفته نشد. دوباره امتحان کنید.'
} as const;

/** Revision event verbs (`created` / `updated` / `deleted`) as Persian labels. */
export const REVISION_EVENTS: Record<string, string> = {
	created: 'ایجاد',
	updated: 'ویرایش',
	deleted: 'حذف'
};
