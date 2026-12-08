/** Copy for Bazdid, the visitor dashboard (W2-C2, issue #88). */
import type { ClickKind, SourceKind } from '$lib/api/bazdid';

export const BAZDID = {
	nav: 'بازدید',
	title: 'بازدید',
	description: 'بازدیدکنندگان سایت، بدون کوکی و بدون ذخیرهٔ نشانی یا مشخصات مرورگر.',
	sections: 'بخش‌های بازدید',
	section: {
		overview: 'خلاصه',
		pages: 'صفحه‌ها',
		sources: 'مبدأها',
		devices: 'دستگاه‌ها',
		places: 'مکان‌ها',
		clicks: 'کلیک‌ها',
		paths: 'مسیرها',
		live: 'هم‌اکنون'
	},

	// the range control
	range: 'بازه',
	rangePicker: 'بازهٔ دلخواه',
	presets: {
		today: 'امروز',
		'7d': '۷ روز اخیر',
		'30d': '۳۰ روز اخیر',
		month: 'این ماه',
		custom: 'دلخواه'
	},
	compare: 'مقایسه با دورهٔ قبل',

	// measures
	visitors: 'بازدیدکننده',
	visitorsTitle: 'بازدیدکنندگان',
	views: 'بازدید',
	avgTime: 'میانگین زمان دیده‌شدن',
	bounce: 'نرخ پرش',
	entries: 'ورود',
	exits: 'خروج',
	sessions: 'نشست',
	sessionsTitle: 'نشست‌ها',
	avgSession: 'میانگین مدت نشست',
	clicks: 'کلیک',
	trend: 'روند روزانه',
	trendDesc: 'بازدید و بازدیدکننده در هر روز',

	// columns
	page: 'صفحه',
	source: 'مبدأ',
	kind: 'نوع',
	target: 'هدف',
	place: 'مکان',
	province: 'استان',
	country: 'کشور',
	flow: 'مسیر',

	// panels
	topPages: 'صفحه‌ها',
	sourceKinds: 'نوع مبدأ',
	sourceHosts: 'مبدأها',
	deviceClasses: 'نوع دستگاه',
	os: 'سیستم‌عامل',
	browsers: 'مرورگر',
	screens: 'عرض صفحه‌نمایش',
	map: 'بازدید بر پایهٔ استان',
	mapDesc: 'فقط بازدیدهای داخل ایران روی نقشه است؛ بقیه در فهرست می‌آیند.',
	placeList: 'فهرست مکان‌ها',
	clickList: 'کلیک‌ها',
	entryPages: 'صفحه‌های ورود',
	exitPages: 'صفحه‌های خروج',
	flows: 'مسیرهای پرتکرار',
	flowsDesc: 'چهار گام نخست هر نشست، از ورود به بعد',
	more: (n: string) => `${n} ردیف دیگر نمایش داده نشده است.`,

	// labels for keys
	device: { phone: 'گوشی', tablet: 'تبلت', desktop: 'رایانه', bot: 'ربات', unknown: 'نامشخص' } as Record<string, string>,
	osName: {
		android: 'اندروید',
		ios: 'آی‌اواس',
		windows: 'ویندوز',
		macos: 'مک',
		linux: 'لینوکس',
		other: 'سایر'
	} as Record<string, string>,
	browser: {
		chrome: 'کروم',
		safari: 'سافاری',
		firefox: 'فایرفاکس',
		edge: 'اج',
		samsung: 'سامسونگ',
		other: 'سایر'
	} as Record<string, string>,
	screen: (bucket: string) => {
		const [a, b] = bucket.split('-');
		return b ? `${a} تا ${b} پیکسل` : `${a} پیکسل و بیشتر`;
	},
	sourceKind: {
		direct: 'مستقیم',
		search: 'جست‌وجو',
		social: 'شبکهٔ اجتماعی',
		referral: 'پیوند از سایت دیگر',
		internal: 'درون سایت'
	} satisfies Record<SourceKind, string>,
	clickKind: { link: 'پیوند', button: 'دکمه', tracked: 'نشان‌دار' } satisfies Record<ClickKind, string>,
	unknownPlace: 'نامشخص',
	provinceTotal: (name: string) => `استان ${name}`,
	direct: 'ورود مستقیم',

	// empty states: why a report may be empty
	emptyTitle: 'در این بازه داده‌ای نیست',
	emptyWhy:
		'آمار از روزی که بازدید روی این سایت راه افتاد جمع می‌شود. بازدیدکنندگانی که «ردیابی نکن» (GPC یا DNT) را روشن کرده‌اند فقط در شمار بازدیدها می‌آیند؛ بازدیدکننده، مسیر و زمانشان ثبت نمی‌شود.',
	emptyClicks: 'کلیک روی پیوندها، دکمه‌ها و اجزای نشان‌دار (data-track) شمرده می‌شود؛ هنوز کلیکی ثبت نشده است.',
	emptyPaths: 'مسیرها از نشست‌های بسته‌شده ساخته می‌شوند: یک نشست پس از ۳۰ دقیقه بی‌کاری بسته می‌شود.',
	privacy: 'بدون کوکی؛ نشانی IP یا مشخصات مرورگر ذخیره نمی‌شود و مسیرهای روزانه پس از ۳۰ روز پاک می‌شوند.',
	attribution: 'دادهٔ مکان: DB-IP (IP to City Lite)، با مجوز CC BY 4.0.',

	// live
	liveTitle: 'بازدیدکنندگان هم‌اکنون',
	liveDesc: 'بازدیدکنندگانی که در ۵ دقیقهٔ گذشته دیده شده‌اند؛ هر ۱۵ ثانیه تازه می‌شود.',
	livePages: 'صفحه‌های باز',
	liveAt: (t: string) => `به‌روز شده: ${t}`,
	livePaused: 'تازه‌سازی تا بازگشت به این زبانه متوقف است.',
	liveNone: 'در ۵ دقیقهٔ گذشته بازدیدکننده‌ای دیده نشده است.',
	liveWhy: 'بازدیدکنندگانی که «ردیابی نکن» را روشن کرده‌اند در این فهرست نمی‌آیند.'
};

/** Problem codes the Bazdid API can answer with; field errors (bad range) use the generic text. */
export const PROBLEMS: Record<string, string> = {};
