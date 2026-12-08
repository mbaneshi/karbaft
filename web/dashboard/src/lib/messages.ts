import type { Problem } from './api';

/** Persian copy for API problem codes. The server's English `detail` is for developers only. */
const PROBLEMS: Record<string, string> = {
	'auth.unauthenticated': 'لطفاً دوباره وارد شوید.',
	'auth.invalid_credentials': 'نام کاربری یا گذرواژه درست نیست.',
	'auth.wrong_password': 'گذرواژه‌ی فعلی درست نیست.',
	'auth.too_many_attempts': 'تلاش‌های ناموفق زیاد بود؛ چند دقیقهٔ دیگر دوباره امتحان کنید.',
	'auth.weak_password': 'گذرواژه‌ی تازه باید دست‌کم ۸ نویسه باشد و با گذرواژه‌ی فعلی فرق کند.',
	'auth.forbidden': 'اجازه‌ی این کار را ندارید.',
	'command.not_found': 'این دستور وجود ندارد.',
	'command.needs_approval': 'این کار به تأیید نیاز دارد.',
	'settings.unknown_group': 'گروه تنظیمات یافت نشد.',
	'settings.conflict': 'این تنظیمات در جای دیگری تغییر کرده. صفحه را تازه کنید.',
	'entity.not_found': 'این مورد پیدا نشد.',
	'entity.conflict': 'این مورد در جای دیگری تغییر کرده. دوباره بارگذاری کنید.',
	'changeset.not_found': 'این پیشنهاد پیدا نشد.',
	'changeset.decided': 'درباره‌ی این پیشنهاد پیش‌تر تصمیم گرفته شده است.',
	'changeset.stale': 'صفحه پس از این پیشنهاد تغییر کرده است؛ دوباره از دستیار بخواهید.',
	'agent.unavailable': 'دستیار هوش مصنوعی فعلاً در دسترس نیست.',
	'agent.conversation_not_found': 'این گفت‌وگو پیدا نشد.',
	'wallet.insufficient_funds': 'اعتبار کیف پول برای این کار کافی نیست. ابتدا کیف پول را شارژ کنید.',
	'block.not_found': 'این بلوک پیدا نشد.',
	'block.taken': 'شناسه‌ی این بلوک پیش‌تر استفاده شده است.',
	'block.type': 'نوع این بلوک درست نیست.',
	'module.disabled': 'این بخش فعال نیست.',
	'capability.missing': 'این امکان برای این سایت راه‌اندازی نشده است.',
	'payment.unavailable': 'درگاه پرداخت فعلاً در دسترس نیست. کمی بعد دوباره امتحان کنید.',
	'validation.failed': 'چند مورد را باید اصلاح کنید.',
	'request.malformed': 'درخواست نامعتبر است.',
	rate_limited: 'تلاش‌ها زیاد بود؛ کمی بعد دوباره امتحان کنید.',
	internal: 'خطای سرور. دوباره امتحان کنید.'
};

const PROBLEM_FALLBACK = 'خطایی رخ داد. دوباره امتحان کنید.';

export function problemMessage(p: Problem): string {
	return (p.code !== undefined && PROBLEMS[p.code]) || PROBLEM_FALLBACK;
}

/** Persian copy for the JSON-Schema keyword that failed (`error_codes` values). */
const FIELDS: Record<string, string> = {
	maxLength: 'بلندتر از حد مجاز است.',
	pattern: 'قالب درست نیست.',
	type: 'نوع مقدار درست نیست.',
	required: 'این خانه لازم است.',
	additionalProperties: 'فیلد ناشناخته.',
	enum: 'یکی از گزینه‌ها را انتخاب کنید.',
	minimum: 'کمتر از حد مجاز است.',
	maximum: 'بیشتر از حد مجاز است.',
	minItems: 'تعداد موارد کمتر از حد مجاز است.',
	maxItems: 'تعداد موارد بیشتر از حد مجاز است.',
	slug: 'نشانی فقط می‌تواند حروف کوچک انگلیسی، رقم و خط تیره داشته باشد و نباید از نشانی‌های رزروشده باشد.',
	'slug.taken': 'این نشانی پیش‌تر استفاده شده است.',
	phone: 'شمارهٔ موبایل درست نیست.',
	'block.id': 'شناسه‌ی بلوک فقط می‌تواند حروف کوچک انگلیسی، رقم و خط تیره داشته باشد.',
	'block.unknown': 'این نوع بلوک شناخته نیست.',
	'block.duplicate_id': 'شناسه‌ی این بلوک تکراری است.'
};

const FIELD_FALLBACK = 'مقدار درست نیست.';

/** `limit` is the schema's minLength, when the caller knows it. */
export function fieldMessage(keyword: string, limit?: number): string {
	if (keyword === 'minLength') return limit === 1 ? 'این خانه نباید خالی باشد.' : 'کوتاه‌تر از حد مجاز است.';
	return FIELDS[keyword] ?? FIELD_FALLBACK;
}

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

/** Copy for the agent chat panel and changeset cards. */
export const AGENT = {
	nav: 'دستیار',
	send: 'ارسال',
	thinking: 'در حال فکر کردن…',
	placeholder: 'از دستیار بخواهید…',
	preview: 'پیش‌نمایش',
	approve: 'تأیید و انتشار',
	reject: 'رد',
	before: 'قبل',
	after: 'بعد',
	added: 'افزوده',
	published: 'منتشر شد',
	rejected: 'رد شد',
	viewPage: 'دیدن صفحه',
	pending: 'پیشنهادهای در انتظار',
	fieldTitle: 'عنوان',
	fieldSlug: 'نشانی',
	fieldPublished: 'منتشرشده',
	yes: 'بله',
	no: 'خیر',
	otherOps: 'کارهای دیگری که پیش‌نمایش ندارند'
} as const;

export const ACCOUNT = {
	nav: 'حساب',
	title: 'حساب کاربری',
	changeTitle: 'تغییر گذرواژه',
	current: 'گذرواژه‌ی فعلی',
	next: 'گذرواژه‌ی تازه',
	confirm: 'تکرار گذرواژه‌ی تازه',
	mismatch: 'دو گذرواژه‌ی تازه یکی نیستند.',
	save: 'تغییر گذرواژه',
	saved: 'گذرواژه تغییر کرد. دستگاه‌های دیگر از حساب خارج شدند.',
	devicesTitle: 'دستگاه‌های دیگر',
	devicesHint: 'اگر جای دیگری وارد شده‌اید و دیگر به آن دسترسی ندارید، از آن‌جا خارج شوید.',
	revoke: 'خروج از همه‌ی دستگاه‌های دیگر',
	revoked: (n: number) => (n === 0 ? 'دستگاه دیگری وارد نبود.' : `از ${n.toLocaleString('fa-IR')} دستگاه دیگر خارج شدید.`)
};


export const ANALYTICS = {
	nav: 'آمار بازدید',
	title: 'آمار بازدید',
	window: 'بازه',
	days: (n: number) => `${n} روز اخیر`,
	total: 'کل بازدیدها',
	perDay: 'بازدید روزانه',
	topPages: 'پربازدیدترین صفحه‌ها',
	topReferrers: 'مبدأ بازدیدها',
	none: 'هنوز بازدیدی ثبت نشده است.',
	views: 'بازدید',
	privacy: 'بدون کوکی؛ نشانی یا مشخصات بازدیدکننده ذخیره نمی‌شود.'
} as const;

/** Copy for the Usage (wallet) page. */
export const USAGE = {
	nav: 'مصرف',
	title: 'مصرف و کیف پول',
	freeMode: 'کیف پول هنوز فعال نشده است؛ مصرف ثبت می‌شود اما هزینه‌ای کم نمی‌شود.',
	balance: 'موجودی',
	held: 'رزروشده',
	available: 'قابل استفاده',
	holdsTitle: 'رزروهای باز',
	totalsTitle: 'مصرف به تفکیک قابلیت',
	ledgerTitle: 'گردش حساب',
	capability: 'قابلیت',
	spent: 'هزینه',
	uses: 'دفعات',
	quantity: 'مقدار',
	amount: 'مبلغ',
	kind: 'نوع',
	at: 'زمان',
	expires: 'پایان مهلت',
	note: 'توضیح',
	empty: 'موردی نیست.',
	more: 'بیشتر',
	pricesTitle: 'تعرفه‌ها',
	pricesHint: 'تعرفه‌ها را کاربافت تعیین می‌کند و از این‌جا تغییر نمی‌کنند.',
	holdPerCall: 'رزرو هر درخواست هوش مصنوعی',
	minCharge: 'کمترین هزینهٔ هر درخواست بدون گزارش مصرف',
	markup: 'افزوده روی هزینهٔ ارائه‌دهنده',
	model: 'مدل',
	per1kIn: 'هر هزار توکن ورودی',
	per1kOut: 'هر هزار توکن خروجی',
	unit: 'واحد',
	perUnit: 'هر واحد',
	kinds: {
		topup: 'شارژ',
		hold: 'رزرو',
		capture: 'برداشت',
		release: 'آزادسازی',
		adjust: 'اصلاح'
	} as Record<string, string>,
	capabilities: {
		ai: 'هوش مصنوعی',
		sms: 'پیامک',
		storage: 'فضای ذخیره‌سازی'
	} as Record<string, string>
};

/** Copy for the failed-messages page (H0-9). */
export const OUTBOX = {
	nav: 'پیام‌های ناموفق',
	title: 'پیام‌های ناموفق',
	intro:
		'پیام‌هایی که پس از چند بار تلاش فرستاده نشدند. متن پیام‌ها برای حفظ حریم خصوصی این‌جا نشان داده نمی‌شود.',
	total: (n: number) => `${n.toLocaleString('fa-IR')} پیام ناموفق`,
	empty: 'همه‌ی پیام‌ها فرستاده شده‌اند.',
	channel: 'کانال',
	recipient: 'گیرنده',
	created: 'زمان ثبت',
	failed: 'زمان آخرین تلاش',
	attempts: 'تلاش‌ها',
	error: 'جزئیات خطا',
	retry: 'ارسال دوباره',
	retried: 'پیام دوباره در صف ارسال قرار گرفت.',
	expired: 'متن پیام طبق سیاست نگهداری پاک شده و ارسال دوباره ممکن نیست.',
	channels: {
		bale: 'بله'
	} as Record<string, string>
};

/** Persian copy for the root error code of a refused retry. */
export const OUTBOX_RETRY_ERRORS: Record<string, string> = {
	'outbox.not_failed': 'این پیام دیگر ناموفق نیست.',
	'outbox.body_removed': 'متن پیام طبق سیاست نگهداری پاک شده و ارسال دوباره ممکن نیست.'
};

/** An integer rial amount in Persian digits, e.g. «۱۲٬۰۰۰ ریال». */
export function rial(n: number): string {
	return `${n.toLocaleString('fa-IR')} ریال`;
}
