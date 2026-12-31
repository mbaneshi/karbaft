import { bilingual } from '$lib/i18n';
import { DAFTAR as EN_DAFTAR, TABLES as EN_TABLES, PROBLEMS as EN_PROBLEMS } from './en/daftar';
import { DAFTAR as PT_DAFTAR, TABLES as PT_TABLES, PROBLEMS as PT_PROBLEMS } from './pt/daftar';

/** Copy for Daftar, the data dashboard (issue #89; spec 2026-12-08 Part 4). */
import { faDigits } from '$lib/components/digits';

export const DAFTAR = bilingual({
	nav: 'داده‌های سایت',
	title: 'داده‌های سایت',
	intro: 'همهٔ داده‌های این سایت، جدول به جدول. دادهٔ شخصی پوشیده است و نمایش یا خروجی آن ثبت می‌شود.',
	findTable: 'پیدا کردن جدول',
	business: 'دادهٔ کسب‌وکار',
	businessHint: 'محتوا، مشتریان، فروش و فایل‌ها. ویرایش از راه صفحهٔ هر بخش انجام می‌شود.',
	technical: 'جزئیات فنی',
	technicalHint: (n: number) => `${faDigits(n)} جدول سامانه: نسخه‌های پایگاه داده، گزارش کارها، صف پیام‌ها، کارهای دستیار و مانند این‌ها. فقط خواندنی.`,
	technicalName: 'نام فنی',
	noBusiness: 'هنوز دادهٔ کسب‌وکاری نیست.',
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
	editable: 'ویرایش‌پذیر',
	readOnly: 'فقط خواندنی',
	ownerScreen: 'ویرایش در صفحهٔ خودش',
	back: 'همهٔ جدول‌ها',
	export: 'خروجی CSV',
	exporting: 'در حال ساختن خروجی',
	exported: 'فایل خروجی آماده شد و این کار ثبت شد.',
	exportHint: 'خروجی همان ستون‌ها، فیلترها و جست‌وجوی فعلی را دارد و دادهٔ شخصی در آن نمایان است.',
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
}, EN_DAFTAR, PT_DAFTAR);

/**
 * Persian names and one-line descriptions of the engine's own tables
 * (entity tables take their name from the entity). The table name stays
 * visible as a secondary, left-to-right label.
 */
export const TABLES: Record<string, { title: string; text: string }> = bilingual({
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
	visit_daily_flow: { title: 'مسیرهای روزانه', text: 'مسیر حرکت میان صفحه‌ها، هر روز.' },
	end_user: { title: 'کاربران سایت', text: 'مشتریانی که با شمارهٔ موبایل در سایت حساب دارند.' },
	end_user_session: { title: 'نشست‌های کاربران سایت', text: 'دستگاه‌هایی که کاربران سایت با آن‌ها وارد شده‌اند.' },
	end_user_code: { title: 'کدهای ورود کاربران سایت', text: 'کدهای یک‌بارمصرفی که برای ورود پیامک شده‌اند.' },
	plan: { title: 'طرح‌ها', text: 'طرح‌ها و بسته‌هایی که سایت می‌فروشد.' },
	plan_purchase: { title: 'خریدها', text: 'خرید طرح‌ها و وضعیت پرداخت هر کدام.' },
	entitlement: { title: 'دسترسی‌های خریداری‌شده', text: 'این‌که هر کاربر سایت تا کی به چه طرحی دسترسی دارد.' },
	storage_object: { title: 'فایل‌ها', text: 'فایل‌ها و تصویرهای بارگذاری‌شده.' },
	storage_quota: { title: 'سهمیهٔ فضای فایل', text: 'سقف فضای فایل هر صاحب فایل.' },
	storage_share: { title: 'پیوندهای اشتراک فایل', text: 'پیوندهای دانلود ساخته‌شده و مهلت هر کدام.' },
	storage_variant: { title: 'اندازه‌های تصویر', text: 'نسخه‌های کوچک‌شدهٔ هر تصویر برای سایت و پیش‌نمایش.' },
	ai_invocation: { title: 'درخواست‌های هوش مصنوعی', text: 'هر بار که دستیار از مدل هوش مصنوعی کمک گرفت، با هزینه‌اش.' },
	bot_turn: { title: 'نوبت‌های گفت‌وگوی بله', text: 'پیام‌های رسیده از بله و پاسخ دستیار به هر کدام.' },
	chat_link: { title: 'حساب‌های وصل‌شدهٔ بله', text: 'حساب‌های بله که به پیشخوان وصل شده‌اند.' },
	chat_link_code: { title: 'کدهای وصل کردن بله', text: 'کدهای یک‌بارمصرف برای وصل کردن حساب بله.' }
}, EN_TABLES, PT_TABLES);

/**
 * Tables shown with the business data although they are not entities:
 * the rest of the non-entity tables sit under «جزئیات فنی».
 */
export const BUSINESS_TABLES = ['end_user', 'plan', 'plan_purchase', 'entitlement', 'payment_intent', 'storage_object', 'wallet', 'ledger_entry'];

/** A table's Persian title: the entity's name, a known engine table, or null (then the name is shown, left-to-right). */
export function tableTitle(t: { name: string; label: string | null }): string | null {
	return t.label ?? TABLES[t.name]?.title ?? null;
}

/** Persian copy for Daftar's problem codes (merged by `problemMessage`). */
export const PROBLEMS: Record<string, string> = bilingual({
	'data.table_not_found': 'این جدول پیدا نشد.',
	'data.row_not_found': 'این ردیف پیدا نشد؛ شاید حذف شده باشد.',
	'data.forbidden': 'اجازهٔ دیدن این داده را ندارید.',
	'data.query_join': 'شرط پیوند را با ON بنویسید، مثل ON a.x = b.x',
	'data.query_rejected': 'فقط یک پرس‌وجوی خواندنی (SELECT، WITH یا EXPLAIN) پذیرفته می‌شود.',
	'data.query_timeout': 'پرس‌وجو بیش از ۲ ثانیه طول کشید و متوقف شد. آن را محدودتر کنید.',
	'data.query_failed': 'پرس‌وجو اجرا نشد. نام جدول‌ها و ستون‌ها را بررسی کنید.'
}, EN_PROBLEMS, PT_PROBLEMS);
