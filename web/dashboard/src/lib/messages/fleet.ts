import { faDigits } from '$lib/components/digits';

import { bilingual, LOCALE, resolve } from '$lib/i18n';
import { FLEET as EN_FLEET, REQUESTS as EN_REQUESTS } from './en/fleet';

/** Copy for the customer-sites page (#190): what each host's agent last reported. */
export const FLEET = bilingual({
	nav: 'سایت‌های مشتری',
	title: 'سایت‌های مشتری',
	intro: 'هر سرور میزبان سایت‌های مشتری‌ها یک عامل دارد که وضعیت را گزارش می‌دهد. این‌جا آخرین گزارش هر سرور را می‌بینید.',
	empty: 'هنوز سروری گزارش نداده است.',
	emptyText: 'وقتی نخستین سرور گزارش بدهد، این‌جا نشان داده می‌شود.',
	lastReport: 'آخرین گزارش',
	lastHealthy: 'آخرین گزارش سالم',
	silent: 'بی‌خبر',
	neverHealthy: 'هیچ گزارش سالمی نرسیده است.',
	noReportYet: 'هنوز گزارشی نرسیده است.',
	disk: 'فضای آزاد دیسک',
	diskUnknown: 'نامعلوم',
	offsiteSent: 'آخرین ارسال بیرون از سرور',
	noSites: 'این سرور سایتی گزارش نکرده است.',
	cols: {
		site: 'سایت',
		status: 'وضعیت',
		customer: 'مشتری',
		backup: 'آخرین پشتیبان',
		offsite: 'نسخهٔ بیرون از سرور',
		use: 'مصرف'
	},
	care: {
		not_ready: 'سایت پاسخ نمی‌دهد',
		no_backup_timer: 'این سایت زمان‌بند پشتیبان ندارد',
		backup_old: 'پشتیبان تازه ندارد',
		backup_without_files: 'پشتیبان آخر فایل‌ها را ندارد',
		check_failed: 'نسخهٔ پشتیبان آسیب دیده است',
		check_old: 'پشتیبان مدتی است بررسی نشده',
		disk_low: 'دیسک سرور رو به پر شدن است',
		cert_ending: 'گواهی امنیتی رو به پایان است',
		domain_ending: 'دامنه رو به پایان است',
		errors: 'خطا در ۲۴ ساعت',
		restore_never: 'بازیابی هنوز آزموده نشده',
		hours: 'ساعت',
		days: 'روز',
		ended: 'تمام شده'
	},
	work: {
		title: 'کار هر سایت',
		intro: 'زمانی که ساختن و نگه‌داشتن هر سایت برده است، از روی آنچه نوشته‌اید. ساختن تا روز راه افتادن سایت است و نگه‌داری پس از آن.',
		none: 'هنوز کاری نوشته نشده است.',
		noLive: 'هنوز برای هیچ سایتی روز راه افتادن نوشته نشده است؛ پس میانه‌ای هم نیست.',
		middle: (n: number, time: string, days: number) =>
			`میانهٔ ${faDigits(n)} سایتِ راه‌افتاده: ${time} کار آدم در ${faDigits(days)} روز.`,
		first: 'نخستین کار',
		live: 'راه افتاد',
		notYet: 'هنوز نه',
		days: 'روز',
		person: 'ساختن، آدم',
		assistant: 'ساختن، دستیار',
		care: 'نگه‌داری',
		write: 'نوشتن کار تازه و دیدن همهٔ سطرها',
		again: 'دوباره'
	},
	use: {
		none: 'گزارش نشده',
		memory: 'حافظه',
		of: 'از',
		peak: 'بیشترین از آخرین راه‌اندازی',
		cpu: 'پردازندهٔ امروز',
		disk: 'دیسک',
		database: 'پایگاه داده',
		files: 'فایل‌ها',
		restarts: 'راه‌اندازی خودکار امروز',
		month: '۳۱ روز گذشته',
		day: 'روز',
		most: 'بیشترین حافظهٔ دیده‌شده',
		failed: 'خوانده نشد. دوباره تلاش کنید.',
		note: 'حافظه شامل حافظهٔ نهان فایل‌هاست. روزها به وقت تهران‌اند. پشتیبان‌ها، واسط وب، ربات مشترک، فایل‌های روی S3 و ترافیک شمرده نمی‌شوند.',
		warnings: {
			memory_slowed: 'سقف حافظه سایت را کند کرده',
			memory_peak: 'حافظه به سقف رسیده',
			cpu: 'نزدیک سقف پردازنده',
			restarts: 'خودبه‌خود دوباره راه افتاده'
		} as Record<string, string>
	},
	openAdmin: 'ورود به مدیریت',
	version: 'نسخه',
	statusUp: 'آماده',
	needsPerson: 'نیاز به رسیدگی',
	needsLook: 'نگاهی لازم است',
	statusDown: 'آماده نیست',
	statusUnknown: 'آخرین وضعیت شناخته‌شده؛ سرور بی‌خبر است.',
	unregistered: 'ثبت‌نشده',
	unregisteredHint: 'این سایت را سرور گزارش کرده ولی برایش پروندهٔ مشتری ثبت نشده است.',
	register: 'ثبت مشتری',
	registerFailed: 'ثبت انجام نشد. دوباره تلاش کنید.',
	editRecord: 'ویرایش پرونده',
	registryError: 'فهرست مشتری‌ها خوانده نشد؛ نمی‌شود گفت کدام سایت ثبت‌نشده است.',
	brands: { karbaft: 'کاربافت', houshkar: 'هوشکار', aiautobiz: 'ای‌آی‌اتوبیز' } as Record<string, string>,
	ready: 'آماده',
	notReady: 'آماده نیست',
	has: 'دارد',
	hasNot: 'ندارد',
	none: '—',
	/** Host-level badge text for an `error` kind; `null` when the kind is unknown (show it raw). */
	errorLabel(kind: string): string | null {
		const http = /^http (\d+)$/.exec(kind);
		if (http) return `خطای سرور ${faDigits(http[1])}`;
		return (
			{
				unreachable: 'دسترس‌ناپذیر',
				auth: 'امضا پذیرفته نشد (ساعت سرور را بررسی کنید)',
				decode: 'پاسخ نامعتبر',
				mismatch: 'سرور دیگری پاسخ داد',
				stored: 'گزارش ذخیره‌شده خوانده نشد'
			} as Record<string, string>
		)[kind] ?? null;
	}
}, EN_FLEET);

/** "۵ دقیقه پیش" style age for a number of seconds. */
const AGE = bilingual(
	{ now: 'هم‌اکنون', minutes: (n: number) => `${faDigits(n)} دقیقه پیش`, hours: (n: number) => `${faDigits(n)} ساعت پیش`, days: (n: number) => `${faDigits(n)} روز پیش` },
	{ now: 'just now', minutes: (n: number) => `${n} minutes ago`, hours: (n: number) => `${n} hours ago`, days: (n: number) => `${n} days ago` }
);

export function ageText(secs: number): string {
	const s = Math.max(0, Math.floor(secs));
	if (s < 60) return AGE.now;
	const m = Math.floor(s / 60);
	if (m < 60) return AGE.minutes(m);
	const h = Math.floor(m / 60);
	if (h < 48) return AGE.hours(h);
	return AGE.days(Math.floor(h / 24));
}

/** The leading kind of an `error` text (`http 502`, `auth`, ...), dropping any appended note. */
export function errorKind(error: string): string {
	const http = /^http \d+/.exec(error);
	if (http) return http[0];
	return error.split(/[\s:;,]/)[0];
}

const GIB = 1024 ** 3;
const MIB = 1024 ** 2;
/** Free disk in Persian digits; `null` (the agent could not read it) is unknown. A real 0 is a full disk. */
export function diskText(bytes: number | null): string {
	if (bytes === null) return FLEET.diskUnknown;
	const units = bilingual({ gib: 'گیگابایت', mib: 'مگابایت' }, { gib: 'GB', mib: 'MB' });
	const [n, unit] = bytes >= GIB ? [bytes / GIB, units.gib] : [bytes / MIB, units.mib];
	return `${new Intl.NumberFormat(resolve(LOCALE, 'fa-IR', 'en-US'), { maximumFractionDigits: 1 }).format(n)} ${unit}`;
}

/** Minutes of work: minutes below an hour, else hours. */
export const minutesText = (minutes: number): string => cpuText(minutes * 60e9);

/** Processor time: seconds, minutes or hours, whichever reads best. */
export function cpuText(nsec: number): string {
	const units = bilingual({ s: 'ثانیه', m: 'دقیقه', h: 'ساعت' }, { s: 's', m: 'min', h: 'h' });
	const secs = nsec / 1e9;
	const [n, unit] = secs >= 3600 ? [secs / 3600, units.h] : secs >= 60 ? [secs / 60, units.m] : [secs, units.s];
	return `${new Intl.NumberFormat(resolve(LOCALE, 'fa-IR', 'en-US'), { maximumFractionDigits: 1 }).format(n)} ${unit}`;
}

/** Copy for «ساخت دمو» (#194, #201): site requests, the founder's accept, suspend and resume. */
export const REQUESTS = bilingual({
	nav: 'ساخت دمو',
	title: 'ساخت دمو',
	intro:
		'برای یک کسب‌وکار سایت نمونه بسازید. هر درخواست تا وقتی شما «تأیید» نزنید ساخته نمی‌شود؛ بعد از ساخت، پیوند یک‌بارمصرف گذاشتن رمز ورود با پیامک برای صاحب کسب‌وکار می‌رود.',
	formTitle: 'درخواست تازه',
	site: 'نام سایت',
	siteHint: 'حروف کوچک انگلیسی، رقم و خط تیره؛ ۳ تا ۳۱ نویسه. نشانی می‌شود <نام>.<دامنه>.',
	pack: 'بسته',
	packHint: 'نوع کسب‌وکار؛ متن و چیدمان نمونهٔ سایت از این بسته می‌آید.',
	/** #363: the site name is suggested from the business name and checked as it is typed. */
	siteFree: 'این نام آزاد است.',
	siteChecks: {
		empty: 'نام سایت را بنویسید.',
		format: 'فقط حروف کوچک انگلیسی، رقم و خط تیره؛ با حرف شروع شود؛ ۳ تا ۳۱ نویسه.',
		reserved: 'این نام برای کار خود سامانه کنار گذاشته شده است.',
		taken: 'این نام پیش‌تر گرفته یا درخواست شده است.',
		ok: ''
	} as Record<string, string>,
	latinName: 'نام کسب‌وکار به حروف لاتین است؛ معمولاً فارسی نوشته می‌شود.',
	cityHint: 'بنویسید تا شهر پیدا شود؛ شهری که در فهرست نیست هم پذیرفته می‌شود.',
	otherCity: (q: string) => `«${q}» (شهر دیگر)`,
	cityRequired: 'شهر را انتخاب کنید.',
	businessRequired: 'نام کسب‌وکار را بنویسید.',
	businessName: 'نام کسب‌وکار',
	city: 'شهر',
	phone: 'موبایل صاحب کسب‌وکار',
	phoneHint: 'پیوند ورود به این شماره پیامک می‌شود. روی سایت دیده نمی‌شود.',
	look: 'ظاهر',
	lookHint: 'رنگ، خط و چیدمان نمونهٔ سایت.',
	lookDefault: 'پیش‌فرض بسته',
	enlarge: 'بزرگ‌تر ببینید',
	seeAll: 'همه را ببینید',
	primaryColor: 'رنگ اصلی کسب‌وکار (اختیاری)',
	accentColor: 'رنگ دوم (اختیاری)',
	colorHint: 'به شکل ‎#0E6E6E؛ خالی یعنی رنگ خود بسته.',
	purpose: 'این سایت برای چیست؟',
	purposes: { sample: 'نمونه برای نشان دادن', client: 'سایت واقعی مشتری' } as Record<string, string>,
	purposeRequired: 'یکی را انتخاب کنید.',
	sampleData: 'دادهٔ نمونه هم ساخته شود (درخواست‌ها و مشتری‌های ساختگی)',
	detailsTitle: 'مشخصات روی سایت (اختیاری)',
	detailsIntro: 'هرچه این‌جا بنویسید روی سایت دمو می‌آید. هر کدام خالی بماند، آن بخش نمونه می‌ماند یا نشان داده نمی‌شود.',
	publicPhone: 'تلفن ثابت روی سایت',
	publicPhoneHint: 'شماره‌ای که مراجعان می‌بینند؛ نه موبایل صاحب کسب‌وکار.',
	publicMobile: 'موبایل روی سایت',
	publicMobileHint: 'برای تماس و پیام مراجعان. پیوند ورود به این شماره فرستاده نمی‌شود.',
	address: 'نشانی',
	mapLink: 'پیوند نقشه',
	mapLinkHint: 'پیوند https از نشان، بلد یا نقشه‌ای دیگر.',
	instagram: 'اینستاگرام',
	instagramHint: 'نام صفحه یا پیوند آن.',
	hours: 'ساعت کاری',
	hoursHint: 'در یک خط، مثل «شنبه تا چهارشنبه ۹ تا ۱۷».',
	tagline: 'شعار',
	taglineHint: 'یک خط کوتاه زیر نام کسب‌وکار.',
	detailErrors: {
		public_phone: 'شماره فقط رقم، +، خط تیره و فاصله داشته باشد (۴ تا ۲۰ نویسه).',
		public_mobile: 'شماره فقط رقم، +، خط تیره و فاصله داشته باشد (۴ تا ۲۰ نویسه).',
		address: 'نشانی در یک خط و حداکثر ۲۰۰ نویسه باشد.',
		map_link: 'پیوند نقشه با https:// شروع شود و فاصله نداشته باشد.',
		instagram: 'نام صفحهٔ اینستاگرام را بنویسید: حروف انگلیسی، رقم، نقطه و زیرخط.',
		hours: 'ساعت کاری در یک خط و حداکثر ۸۰ نویسه باشد.',
		tagline: 'شعار در یک خط و حداکثر ۱۰۰ نویسه باشد.'
	} as Record<string, string>,
	host: 'سرور',
	noHost: 'هنوز سروری تعریف نشده است.',
	consent: 'صاحب کسب‌وکار با شرایط و تماس دربارهٔ سایتش موافقت کرده است.',
	submit: 'ثبت درخواست',
	makeDemo: 'ساخت دمو',
	makeDemoFor: (name: string) => `ساخت دمو برای ${name}`,
	fromLead: 'از پیام بازدیدکننده',
	leadHint: 'نام و شماره از پیام آمده است. نام کسب‌وکار را درست کنید، بسته و شهر را انتخاب کنید و رضایت صاحب کسب‌وکار را بگیرید.',
	leadUsed: 'از این پیام پیش‌تر درخواست ساخته شده است؛ همان در فهرست نشان داده شده است.',
	leadNotMarked: 'درخواست ثبت شد، اما پیام هنوز «جدید» است؛ خودتان وضعیتش را عوض کنید. دوباره درخواست نزنید.',
	leadUnread: 'این پیام خوانده نشد؛ فرم را دستی پر کنید.',
	created: 'درخواست ثبت شد. برای ساخت، «تأیید» را بزنید.',
	/** #415: the request exists, but tying the demo to the opportunity failed. */
	attachFailed: 'درخواست ساخت دمو ثبت شد، اما اتصال آن به فرصت فروش نشد. دوباره درخواست نزنید؛ سایت همین حالا هم درخواست شده است.',
	noZone: 'درخواست ساخت دمو ثبت شد، اما «دامنهٔ سایت‌های تازه» در تنظیمات اتاق کنترل خالی است و پیوند به فرصت فروش وصل نشد. دوباره درخواست نزنید؛ سایت همین حالا هم درخواست شده است.',
	attached: 'پیوند ردیابی دمو در فرصت فروش ذخیره شد.',
	fromOpportunity: 'این درخواست از یک فرصت فروش آمده است؛ پس از ثبت، آدرس دمو به همان فرصت وصل می‌شود.',
	listTitle: 'درخواست‌ها',
	empty: 'هنوز درخواستی ثبت نشده است.',
	emptyText: 'با فرم بالا نخستین دمو را بخواهید.',
	cols: { site: 'سایت', business: 'کسب‌وکار', city: 'شهر', state: 'وضعیت', actions: 'کار' },
	accept: 'تأیید',
	retry: 'دوباره بفرست',
	retried: 'دوباره فرستاده می‌شود.',
	suspend: 'توقف',
	resume: 'ادامه',
	accepted: 'تأیید شد؛ سرور ساخت را شروع می‌کند.',
	suspended: 'درخواست توقف فرستاده شد.',
	resumed: 'درخواست ادامه فرستاده شد.',
	buildSteps: 'مرحله‌های ساخت',
	steps: { queued: 'در صف', provisioned: 'سایت ساخته شد', pack_applied: 'بسته چیده شد', owner_created: 'حساب صاحب ساخته شد', ready: 'آماده' },
	stepDone: '(انجام شد)',
	failedAt: 'مرحلهٔ ناموفق',
	/** A build the server has been silent about for too long. */
	waitingWhy: {
		no_answer: 'هنوز جوابی از سرور نیامده؛ ساخت را شروع نکرده. منتظر می‌مانیم.',
		unreachable: 'هنوز جوابی از سرور نیامده؛ به آن دسترسی نشده. منتظر می‌مانیم.',
		too_long: 'هنوز جوابی از سرور نیامده؛ ساخت بیش از اندازه طول کشیده. منتظر می‌مانیم.'
	} as Record<string, string>,
	stopWaiting: 'دیگر منتظر نمان',
	stopHint: 'با این کار چیزی پاک نمی‌شود و نام سایت گرفته می‌ماند تا از سرور پرسیده شود.',
	stopped: 'دیگر منتظر نیستیم',
	/** Steps that say what to do, shown in place of the step's code. */
	serverSaid: 'متن سرور:',
	failedWhy: {
		host_old: 'ابتدا میزبان را به‌روز کنید',
		host_later: 'سرور این درخواست دیگر در تنظیمات نیست. آن را برگردانید و «دوباره بفرست» را بزنید؛ نام سایت گرفته مانده است.',
		stopped_waiting: 'دیگر منتظر نیستیم. نام سایت گرفته مانده است تا با «دوباره بفرست» از سرور پرسیده شود.',
		old_release: 'ساخته نشد: نسخهٔ سایت‌های تازه روی میزبان قدیمی است. آن را به‌روز کنید و دوباره بفرستید.',
		old_pack: 'ساخته نشد: بسته‌های روی میزبان قدیمی‌اند. آن‌ها را به‌روز کنید و دوباره بفرستید.',
		host_config: 'سرور تنظیمات خودش را نپذیرفت. فایل ctl.env روی سرور را درست کنید و دوباره بفرستید.',
		preflight: 'سرور پیش از شروع کار را نپذیرفت (جا، سقف روزانه یا بسته). علت در گزارش سرور است.',
		name_taken: 'این نام روی سرور از قبل هست و به آن دست نزدیم. با نام دیگری درخواست دهید.',
		allocated: 'ساخت پیش از ساختن سایت متوقف شد.',
		provisioned: 'ساخت هنگام ساختن سایت متوقف شد.',
		pack_applied: 'ساخت هنگام چیدن بسته متوقف شد.',
		owner_created: 'ساخت هنگام ساختن حساب صاحب متوقف شد.',
		ready: 'ساخت در بررسی آخر متوقف شد.'
	} as Record<string, string>,
	/** #354: why an accepted request is not being built, on the form and on the row. */
	blockedForm: 'تا این موارد درست نشود، درخواست تأییدشده ساخته نمی‌شود:',
	blockedRow: 'منتظر است:',
	blockers: {
		zone: '«دامنهٔ سایت‌های تازه» در تنظیمات اتاق کنترل خالی است.',
		sms: 'هیچ ارائه‌دهندهٔ پیامکی روی این سایت روشن نیست، پس پیوند راه‌اندازی به صاحب کسب‌وکار نمی‌رسد.'
	} as Record<string, string>,
	fixZone: 'تنظیم دامنه',
	linkFailedHint: 'سایت ساخته شد ولی پیامک پیوند نرسید؛ پیوند تازه را دستی بفرستید.',
	states: {
		requested: 'در انتظار تأیید',
		accepted: 'تأیید شد',
		provisioning: 'در حال ساخت',
		ready: 'آماده',
		failed: 'ناموفق',
		link_failed: 'پیوند نرسید',
		suspending: 'در حال توقف',
		suspended: 'متوقف',
		resuming: 'در حال ادامه',
		connecting: 'در حال وصل دامنه'
	} as Record<string, string>,
	/** #196: a site on the business's own domain. */
	domain: {
		open: 'دامنهٔ اختصاصی',
		name: 'دامنه',
		nameHint: 'بدون www و https؛ مثل example.ir',
		badName: 'دامنه را به شکل example.ir بنویسید؛ دامنهٔ فارسی را به شکل xn-- وارد کنید.',
		check: 'بررسی رکوردها',
		intro: 'دو رکورد زیر را در جایی که دامنه ثبت شده بسازید. فقط رکورد A همین دو نام لازم است؛ رکوردهای ایمیل دامنه دست‌نخورده می‌ماند.',
		cols: { name: 'نام', type: 'نوع', value: 'مقدار', now: 'الان' },
		recordStates: {
			ok: 'درست است',
			missing: 'هنوز رکوردی ندارد',
			elsewhere: 'این نام الان سایت دیگری را باز می‌کند؛ وقتی رکورد را به این‌جا ببرید، منتقل می‌شود',
			foreign_v6: 'رکورد AAAA دارد که به این سرور نمی‌رسد و گواهی را خراب می‌کند؛ پاکش کنید',
			extra: 'یک رکورد دیگر هم دارد؛ آن را پاک کنید',
			unknown: 'الان از DNS جوابی نیامد؛ دوباره بررسی کنید'
		} as Record<string, string>,
		cdn: (provider: string) => `دامنهٔ شما پشت ${provider} است؛ ابر را برای این رکورد تا رسیدن گواهی خاموش کنید و بعد دوباره روشن کنید.`,
		noAddress: 'نشانی این سرور گفته نشده است: public_ipv4 را در agent.toml سرور بنویسید.',
		waitingRecords: 'منتظر رکوردها. تغییر DNS ممکن است چند ساعت طول بکشد؛ بعد دوباره بررسی کنید.',
		ready: 'هر دو رکورد به این سرور می‌رسند.',
		connect: 'وصل کن',
		connecting: 'در حال وصل شدن',
		certificate: { waiting: 'منتظر گواهی', ok: 'وصل شد', failed: 'گواهی نرسید' } as Record<string, string>,
		certificateFailed: 'سرور هنوز با گواهی درست به این دامنه جواب نمی‌دهد. رکوردها و خاموش بودن CDN را ببینید و دوباره بررسی کنید.',
		checkAgain: 'دوباره بررسی کن',
		back: 'برگشت به نشانی قبلی',
		backOwn: 'برگرداندن سایت به نشانی خودش',
		waiting: 'هنوز جوابی از سرور یا DNS نیامده. منتظر می‌مانیم.',
		stopHint: 'با این کار چیزی روی سرور عوض نمی‌شود؛ فقط دیگر منتظر نمی‌مانیم.',
		byHand: 'دستی ساخته شده؛ دامنه‌اش از این پنل عوض نمی‌شود',
		errors: {
			dns_not_ready: 'وصل نشد: رکوردهای دامنه هنوز به این سرور نمی‌رسند.',
			host_old: 'وصل نشد: برنامه‌های سرور قدیمی‌اند. اول سرور را تازه کنید.',
			refused: 'سرور این درخواست را نپذیرفت.',
			preflight: 'سرور کار را شروع نکرد؛ علت در گزارش سرور است.',
			connected: 'تغییر انجام نشد؛ سایت روی همان نشانی قبل است.',
			busy: 'سرور مشغول کار دیگری بود و چیزی عوض نشد؛ دوباره امتحان کنید.',
			unrestored: 'تغییر انجام نشد و تنظیمات قبلی برگشت، اما سایت جواب نمی‌دهد. سرور را ببینید.',
			redirect: 'دامنه وصل است، اما نشانی قبلی هنوز به آن هدایت نمی‌شود. گواهی را دوباره بررسی کنید.',
			stopped_waiting: 'سرور جواب نداد و معلوم نیست نشانی عوض شده یا نه. دوباره وصل کنید یا سایت را به نشانی خودش برگردانید.',
			host: 'سرور این سایت دیگر در تنظیمات نیست.',
			host_config: 'سرور تنظیمات خودش را نپذیرفت.'
		} as Record<string, string>,
		codes: {
			host: 'دامنه را به شکل example.ir بنویسید؛ دامنهٔ فارسی را به شکل xn-- وارد کنید.',
			taken: 'این دامنه روی سایت دیگری است.',
			has_domain: 'اول به نشانی قبلی برگردید.',
			own_zone: 'این نام مال خود ماست، نه دامنهٔ کسب‌وکار.',
			state: 'وضعیت این سایت اجازهٔ این کار را نمی‌دهد.'
		} as Record<string, string>
	},
	/** Field codes the request command adds to the schema keywords. */
	fieldCodes: {
		throttle: 'این شماره در ۲۴ ساعت گذشته یک درخواست داده است.',
		taken: 'این نام سایت پیش‌تر درخواست شده است.',
		lead_used: 'از این پیام پیش‌تر درخواست ساخته شده است.',
		consent: 'بدون رضایت صاحب کسب‌وکار نمی‌شود درخواست داد.',
		phone: 'شمارهٔ موبایل به شکل ۰۹xxxxxxxxx باشد.',
		look: 'این بسته چنین ظاهری ندارد؛ یکی از فهرست را انتخاب کنید.',
		colour: 'رنگ را به شکل ‎#0E6E6E بنویسید.',
		showcase_sample: 'این بسته فقط برای «نمونه برای نشان دادن» و با دادهٔ نمونه است.',
		sample_only: 'دادهٔ نمونه فقط برای «نمونه برای نشان دادن» است.',
		too_long: 'مشخصات روی هم بلندتر از اندازه است؛ نشانی یا پیوند نقشه را کوتاه‌تر کنید.',
		state: 'وضعیت این درخواست اجازهٔ این کار را نمی‌دهد.'
	} as Record<string, string>
}, EN_REQUESTS);

/** The badge tone of a request state. */
export function stateTone(state: string): 'neutral' | 'info' | 'success' | 'warning' | 'danger' {
	switch (state) {
		case 'ready':
			return 'success';
		case 'failed':
		case 'link_failed':
			return 'danger';
		case 'suspended':
			return 'warning';
		case 'requested':
			return 'neutral';
		default:
			return 'info';
	}
}
