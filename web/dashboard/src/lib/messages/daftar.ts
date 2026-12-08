/** Copy for Daftar, the data dashboard (issue #89; spec 2026-12-08 Part 4). */
import { faDigits } from '$lib/components/digits';

export const DAFTAR = {
	nav: 'دفتر داده‌ها',
	title: 'دفتر داده‌ها',
	intro: 'همهٔ جدول‌های پایگاه دادهٔ این سایت. دادهٔ شخصی پوشیده است و نمایش یا خروجی آن ثبت می‌شود.',
	findTable: 'پیدا کردن جدول',
	noTables: 'جدولی با این نام پیدا نشد.',
	openTable: (title: string) => `باز کردن ${title}`,
	classes: {
		entity: 'دادهٔ کسب‌وکار',
		infrastructure: 'زیرساخت',
		personal: 'دادهٔ شخصی'
	} as Record<string, string>,
	classHints: {
		entity: 'از راه همان دستورهای سامانه ویرایش می‌شود.',
		infrastructure: 'فقط خواندنی.',
		personal: 'فقط خواندنی؛ ستون‌ها پوشیده‌اند.'
	} as Record<string, string>,
	rows: (n: number | null) => (n === null ? 'تعداد نامعلوم' : `${faDigits(n.toLocaleString('fa-IR'))} ردیف`),
	editable: 'قابل ویرایش',
	readOnly: 'فقط خواندنی',
	ownerScreen: 'ویرایش در صفحهٔ خودش',
	back: 'همهٔ جدول‌ها',
	export: 'خروجی CSV',
	exporting: 'در حال ساختن خروجی',
	exported: 'فایل خروجی آماده شد و این کار ثبت شد.',
	exportHint: 'خروجی همان ستون‌ها، پالایه‌ها و جست‌وجوی فعلی را دارد و دادهٔ شخصی در آن نمایان است.',
	tableNotFound: 'این جدول پیدا نشد.',
	query: {
		nav: 'پرس‌وجو',
		title: 'پرس‌وجوی فقط‌خواندنی',
		intro:
			'فقط SELECT، WITH و EXPLAIN. بیشترین زمان ۲ ثانیه و بیشترین ۱٬۰۰۰ ردیف. دادهٔ شخصی این‌جا پوشیده نیست؛ متن هر پرس‌وجو بدون مقدارها ثبت می‌شود.',
		sql: 'متن پرس‌وجو',
		sqlHint: 'با Ctrl+Enter هم اجرا می‌شود.',
		run: 'اجرا',
		results: 'نتیجهٔ پرس‌وجو',
		summary: (rows: number, ms: number) => `${faDigits(rows.toLocaleString('fa-IR'))} ردیف در ${faDigits(ms.toLocaleString('fa-IR'))} میلی‌ثانیه`,
		truncated: 'نتیجه بیش از ۱٬۰۰۰ ردیف بود و فقط ۱٬۰۰۰ ردیف اول آمده است.',
		event: (seq: number) => `ثبت‌شده در رویداد شمارهٔ ${faDigits(seq)}`,
		empty: 'متن پرس‌وجو خالی است.',
		noRows: 'پرس‌وجو ردیفی برنگرداند.'
	},
	forbidden: 'دسترسی ندارید',
	forbiddenText: 'این بخش فقط برای کسی است که اجازه‌اش را دارد.'
};

/**
 * Persian names and one-line descriptions of the engine's own tables
 * (entity tables take their name from the entity). The table name stays
 * visible as a secondary, left-to-right label.
 */
export const TABLES: Record<string, { title: string; text: string }> = {
	_sqlx_migrations: { title: 'نسخه‌های پایگاه داده', text: 'تغییرهای ساختار پایگاه داده که روی این سایت اجرا شده‌اند.' },
	users: { title: 'کاربران', text: 'حساب‌های ورود به پیشخوان.' },
	sessions: { title: 'نشست‌های ورود', text: 'دستگاه‌هایی که الان وارد پیشخوان هستند.' },
	roles: { title: 'نقش‌ها', text: 'نقش‌ها و اجازه‌های هر کدام.' },
	user_roles: { title: 'نقش کاربران', text: 'این‌که هر کاربر چه نقشی دارد.' },
	settings: { title: 'تنظیمات', text: 'مقدارهای ذخیره‌شدهٔ هر گروه تنظیمات.' },
	revisions: { title: 'نسخه‌های محتوا', text: 'تاریخچهٔ ویرایش صفحه‌ها، نوشته‌ها و دیگر موردها.' },
	audit: { title: 'گزارش کارها', text: 'چه کسی، چه زمانی، چه چیزی را تغییر داد.' },
	event_log: { title: 'دفتر رویدادها', text: 'زنجیرهٔ رویدادهای سامانه، هر کدام با امضای رویداد قبلی.' },
	site_modules: { title: 'بخش‌های سایت', text: 'بخش‌هایی که روشن یا خاموش شده‌اند.' },
	outbox: { title: 'صف پیام‌ها', text: 'پیامک‌ها و پیام‌های بله در صف ارسال.' },
	notify_link_codes: { title: 'کدهای اتصال بله', text: 'کدهای یک‌بارمصرف برای وصل کردن بله.' },
	changeset: { title: 'پیشنهادهای دستیار', text: 'تغییرهایی که دستیار پیشنهاد داده و تصمیم دربارهٔ آن‌ها.' },
	agent_message: { title: 'گفت‌وگوهای دستیار', text: 'پیام‌های رد و بدل‌شده با دستیار.' },
	heartbeat: { title: 'ضربان سامانه', text: 'نشانهٔ زنده بودن سرویس.' },
	wallet: { title: 'کیف پول', text: 'موجودی کیف پول این سایت.' },
	wallet_hold: { title: 'مبلغ‌های رزروشده', text: 'مبلغ‌هایی که برای کارهای در جریان کنار گذاشته شده‌اند.' },
	ledger_entry: { title: 'دفتر حساب', text: 'هر واریز و هزینهٔ کیف پول.' },
	wallet_price_list: { title: 'فهرست قیمت‌ها', text: 'قیمت هر امکان پولی.' },
	payment_intent: { title: 'پرداخت‌ها', text: 'پرداخت‌های آغازشده و نتیجهٔ آن‌ها.' },
	pageview_daily: { title: 'بازدید روزانه (قدیمی)', text: 'آمار بازدید پیش از «بازدید».' },
	visit_session: { title: 'نشست‌های بازدید', text: 'نشست‌های بی‌نام بازدیدکنندگان.' },
	visit_daily: { title: 'بازدید روزانه', text: 'جمع بازدید هر روز.' },
	visit_daily_page: { title: 'بازدید روزانهٔ صفحه‌ها', text: 'بازدید هر صفحه در هر روز.' },
	visit_daily_source: { title: 'منبع‌های روزانه', text: 'از کجا آمده‌اند، هر روز.' },
	visit_daily_dim: { title: 'دستگاه‌های روزانه', text: 'دستگاه، سیستم‌عامل و مرورگر، هر روز.' },
	visit_daily_place: { title: 'مکان‌های روزانه', text: 'استان و شهر بازدیدکنندگان، هر روز.' },
	visit_daily_click: { title: 'کلیک‌های روزانه', text: 'کلیک روی پیوندها و دکمه‌ها، هر روز.' },
	visit_daily_flow: { title: 'مسیرهای روزانه', text: 'مسیر حرکت میان صفحه‌ها، هر روز.' }
};

/** A table's Persian title: the entity's name, a known engine table, or null (then the name is shown, left-to-right). */
export function tableTitle(t: { name: string; label: string | null }): string | null {
	return t.label ?? TABLES[t.name]?.title ?? null;
}

/** Persian copy for Daftar's problem codes (merged by `problemMessage`). */
export const PROBLEMS: Record<string, string> = {
	'data.table_not_found': 'این جدول پیدا نشد.',
	'data.row_not_found': 'این ردیف پیدا نشد؛ شاید حذف شده باشد.',
	'data.forbidden': 'اجازهٔ دیدن این داده را ندارید.',
	'data.query_rejected': 'فقط یک پرس‌وجوی خواندنی (SELECT، WITH یا EXPLAIN) پذیرفته می‌شود.',
	'data.query_timeout': 'پرس‌وجو بیش از ۲ ثانیه طول کشید و متوقف شد. آن را محدودتر کنید.',
	'data.query_failed': 'پرس‌وجو اجرا نشد. نام جدول‌ها و ستون‌ها را بررسی کنید.'
};
