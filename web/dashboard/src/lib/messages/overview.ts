import { bilingual } from '$lib/i18n';
import { OVERVIEW as EN_OVERVIEW } from './en/overview';
import { OVERVIEW as PT_OVERVIEW } from './pt/overview';

/** Copy for the dashboard home, the site overview (polish note 65). */
export const OVERVIEW = bilingual({
	title: 'نمای کلی',
	intro: 'وضعیت سایت، سرویس‌های وصل، کیف پول و بازدیدها در یک نگاه.',
	statusHeading: 'وضعیت',
	servicesHeading: 'سرویس‌های وصل',
	activityHeading: 'کیف پول و بازدید',
	ownerOnly: 'وضعیت سایت و سرویس‌ها را فقط مالک سایت می‌بیند.',

	health: 'وضعیت سایت',
	levels: {
		healthy: 'سالم',
		degraded: 'نیاز به بررسی',
		critical: 'مشکل جدی'
	} as Record<string, string>,
	/** What each failing check means, in plain words. */
	checks: {
		write_probe: 'پایگاه داده چیزی نمی‌نویسد',
		migrations: 'به‌روزرسانی پایگاه داده کامل نشده',
		audit: 'دفتر رویدادها بررسی نشده',
		tasks: 'یکی از کارهای پس‌زمینه مدام از کار می‌افتد'
	} as Record<string, string>,
	outboxFailed: 'ارسال ناموفق در ۲۴ ساعت گذشته',
	outboxStuck: 'ارسال پیام‌ها عقب افتاده',
	backupOverdue: 'پشتیبان روزانه گرفته نشده',
	alertsUnheard: 'درخواست‌ها می‌رسند ولی به کسی خبر داده نمی‌شود؛ اعلان‌ها را تنظیم کنید',
	alertsUnheardShop: 'خبرِ سفارش و درخواست تازه به کسی نمی‌رسد؛ اعلان‌ها را تنظیم کنید',

	/** The line at the top of home while no alert can reach anyone. */
	alertsAsk: 'هنوز خبری به شما نمی‌رسد؛ شمارهٔ موبایل را وارد کنید',
	alertsOurs: 'شمارهٔ شما ثبت شده، ولی پیامک این سایت هنوز وصل نیست. این قسمت با ماست، نه با شما.',

	version: 'نسخه',
	build: 'ساخت ',
	backup: 'آخرین پشتیبان',
	noBackup: 'هنوز ثبت نشده',
	backupLate: 'دیر شده',
	migration: 'آخرین به‌روزرسانی پایگاه داده',
	migrationNumber: (n: string) => `شمارهٔ ${n}`,
	migrationPending: 'منتظر اجرا',
	noMigration: 'هیچ',

	ai: 'هوش مصنوعی',
	sms: 'پیامک',
	bale: 'بله',
	payments: 'درگاه پرداخت',
	connected: 'وصل است',
	notConfigured: 'تنظیم نشده',
	testMode: 'حالت آزمایشی',
	ownBot: 'ربات خود سایت',
	linked: 'حساب شما به ربات وصل است',
	notLinked: 'حساب شما وصل نیست',
	aiHint: 'دستیار و نوشتن با هوش مصنوعی',
	smsHint: 'کد ورود مشتری‌ها',
	baleHint: 'خبر سرنخ‌ها و گفت‌وگو با دستیار',
	paymentsHint: 'شارژ کیف پول و فروش',

	balance: 'موجودی کیف پول',
	free: 'کیف پول فعال نیست؛ سرویس‌ها رایگان‌اند.',
	monthSpend: 'هزینهٔ این ماه',
	since: (day: string) => `از ${day}`,
	visitsToday: 'بازدیدکنندهٔ امروز',
	failed: 'ارسال‌های ناموفق',
	failedNone: 'همه فرستاده شده‌اند',
	waiting: (n: string, since: string) => `${n} پیام هنوز فرستاده نشده (از ${since})`,
	failedSome: 'برای ارسال دوباره باز کنید',
	week: 'بازدیدکنندگان هفت روز اخیر',
	allVisits: 'همهٔ آمار بازدید'
}, EN_OVERVIEW, PT_OVERVIEW);
