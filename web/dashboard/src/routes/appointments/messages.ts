import { bilingual } from '$lib/i18n';
import { APPT as EN_APPT, SWITCHES as EN_SWITCHES, HOURS as EN_HOURS, CLOSED as EN_CLOSED } from './en/messages';
import { APPT as PT_APPT, SWITCHES as PT_SWITCHES, HOURS as PT_HOURS, CLOSED as PT_CLOSED } from './pt/messages';

/** Copy for the appointment screens (plain words, Persian digits through `faDigits`). */
export const APPT = bilingual({
	title: 'نوبت‌ها',
	intro: 'نوبت‌های یک روز، به تفکیک پزشک. وضعیت هر نوبت را با دکمه‌های زیرش عوض کنید.',
	off: 'بخش نوبت‌دهی برای این سایت روشن نیست.',
	settings: 'تنظیمات نوبت‌دهی',
	/** The full list of bookings (the `booking` entity), one click from the day view. */
	allBookings: 'همهٔ نوبت‌ها',
	allIntro: 'نوبت‌ها به ترتیب زمان.',
	ahead: 'پیشِ رو',
	past: 'گذشته',
	search: 'جست‌وجو در همهٔ نوبت‌ها',
	noneAhead: 'هنوز نوبتی برای روزهای پیشِ رو ثبت نشده است.',
	nonePast: 'هنوز نوبتی نگذشته است.',
	col: { day: 'روز', time: 'ساعت', name: 'نام', service: 'خدمت', provider: 'با', status: 'وضعیت', code: 'کد پیگیری', updated: 'آخرین تغییر' },
	next: 'نوبت‌های پیشِ رو',
	waiting: (n: string) => `${n} نوبت منتظر تأیید است`,
	more: (n: string) => `${n} نوبت دیگر در ۷ روز آینده`,
	goTo: (day: string) => `رفتن به ${day}`,
	newBooking: 'نوبت جدید',
	today: 'امروز',
	previousDay: 'روز قبل',
	nextDay: 'روز بعد',
	dayPicker: 'روز',
	noBookings: 'نوبتی ثبت نشده',
	noProviders: 'هنوز پزشکی تعریف نشده است.',
	phone: (m: string) => `موبایل ${m}`,
	tracking: (c: string) => `کد پیگیری ${c}`,
	/** What became of the reminder text, by `message.stage`. */
	reminder: { queued: 'در صف ارسال', failed: 'فرستاده نشد', sent: 'فرستاده شد', delivered: 'به گوشی رسید', undelivered: 'به گوشی نرسید', unknown: 'معلوم نشد رسید یا نه' } as Record<string, string>,
	/** Why no reminder text was written, by `reason`. */
	noReminder: { no_texts: 'فرستاده نشد؛ این سایت پیامک نمی‌فرستد' } as Record<string, string>,
	reminderOf: (said: string) => `یادآوری: ${said}`,
	approvalOf: (said: string) => `پیامک تأیید، به‌جای یادآوری: ${said}`,
	statusFailed: 'وضعیت نوبت عوض نشد:',
	statusDone: 'وضعیت نوبت عوض شد.',
	retry: 'دوباره',

	dialogTitle: 'نوبت جدید',
	service: 'خدمت',
	provider: 'پزشک',
	anyProvider: 'هر پزشکی',
	time: 'ساعت',
	noServices: 'خدمت فعالی برای نوبت‌دهی نیست.',
	noSlots: 'در این روز وقت خالی نیست.',
	pickService: 'اول خدمت را انتخاب کنید.',
	pickProvider: 'سپس پزشک را انتخاب کنید.',
	/**
	 * The provider words in the site's own term (booking settings
	 * `provider_label`: «آرایشگر», «سالن»…). The default term keeps the
	 * clinic wording above.
	 */
	words: (label?: string) => {
		const l = label?.trim() || 'پزشک';
		const clinic = l === 'پزشک';
		return {
			provider: l,
			any: clinic ? 'هر پزشکی' : 'هر کدام',
			pick: `سپس ${l} را انتخاب کنید.`,
			none: clinic ? 'هنوز پزشکی تعریف نشده است.' : `هنوز «${l}» تعریف نشده است.`,
			intro: `نوبت‌های یک روز، به تفکیک ${l}. وضعیت هر نوبت را با دکمه‌های زیرش عوض کنید.`
		};
	},
	patientName: 'نام بیمار',
	mobile: 'موبایل',
	notify: 'پیامک نوبت به بیمار برود',
	save: 'ثبت نوبت',
	cancel: 'انصراف',
	booked: (code: string) => `نوبت ثبت شد. کد پیگیری ${code}`,
	bookedPlain: 'نوبت ثبت شد.',

	move: 'جابه‌جایی',
	moveTitle: 'جابه‌جایی نوبت',
	moved: (code: string) => `نوبت جابه‌جا شد. کد پیگیری تازه ${code}`,
	movedPlain: 'نوبت جابه‌جا شد.',
	noSms: 'کد پیامکی روشن است ولی هیچ سرویس پیامکی برای این سایت تنظیم نشده؛ بیماران نمی‌توانند آنلاین نوبت بگیرند. کد پیامکی را خاموش کنید یا پیامک را راه بیندازید.'
}, EN_APPT, PT_APPT);

/** Copy for the working-hours card. */
export const CLOSED = bilingual({
	title: 'روزهای تعطیل',
	intro: 'روزی که نیستید ببندید تا کسی برای آن نوبت نگیرد. روزی را هم که بیرون از ساعت همیشگی می‌آیید، این‌جا باز کنید.',
	from: 'روز',
	until: 'تا روز (اگر چند روز است)',
	who: 'برای',
	all: 'همه',
	branch: 'شعبه',
	kind: 'این روز',
	closed: 'تعطیل',
	open: 'باز',
	start: 'از ساعت (مثلاً ۱۰:۰۰)',
	end: 'تا ساعت',
	save: 'ثبت',
	saved: 'ثبت شد.',
	remove: 'برداشتن',
	removeOf: (day: string) => `برداشتن ${day}`,
	removed: 'برداشته شد.',
	list: 'روزهای ثبت‌شده',
	none: 'روزی ثبت نشده است.',
	past: 'این روز گذشته است؛ روز امروز یا بعد از آن را انتخاب کنید.',
	order: 'روز پایان پیش از روز شروع است.',
	pickDay: 'روز را انتخاب کنید.',
	times: 'برای روز باز، ساعت شروع و پایان را بنویسید.',
	booked: (n: string) => `در روز اول ${n} نوبت ثبت شده است. بستن روز آن‌ها را لغو نمی‌کند؛ خودتان خبر دهید.`,
	removeName: 'برداشتنِ ثبت',
	removeSure: 'این ثبت برداشته می‌شود و روزهایش دوباره طبقِ برنامهٔ همیشگی است.',
	removeYes: 'برداشته شود',
	colFrom: 'از',
	colUntil: 'تا',
	removeNamed: 'برداشتن {name}',
	colName: 'نام',
	range: (a: string, b: string) => `${a} تا ${b}`
}, EN_CLOSED, PT_CLOSED);

export const HOURS = bilingual({
	title: 'ساعت کاری نوبت‌دهی',
	intro: 'بیمار فقط در همین روزها و ساعت‌ها می‌تواند نوبت بگیرد. اگر ظهر تعطیل است، بازهٔ دوم را هم پر کنید.',
	who: 'برای چه کسی',
	everyone: 'همهٔ پزشکان',
	uneven: 'ساعت‌ها اکنون برای همهٔ روزها یا همهٔ پزشکان یکی نیست؛ با ذخیره، همه مثل هم می‌شوند.',
	days: 'روزهای کاری',
	weekdays: ['شنبه', 'یکشنبه', 'دوشنبه', 'سه‌شنبه', 'چهارشنبه', 'پنجشنبه', 'جمعه'],
	first: 'بازهٔ اول',
	second: 'بازهٔ دوم (اختیاری)',
	from: 'از ساعت',
	to: 'تا ساعت',
	save: 'ذخیرهٔ ساعت کاری',
	confirm: 'بله، ذخیره شود',
	saved: 'ساعت کاری ذخیره شد.',
	invalid: 'ساعت‌ها را بررسی کنید: هر بازه باید پس از شروع تمام شود، دقیقه‌ها مضرب ۵ باشند و دو بازه روی هم نیفتند.',
	others: (name: string) => `پزشکان دیگر ساعت دیگری دارند؛ این‌جا فقط ساعت ${name} عوض می‌شود.`,
	closes: (days: string, name: string) => `${days} برای ${name} بسته می‌شود`,
	opens: (days: string, name: string) => `${days} برای ${name} باز می‌شود`,
	moves: (name: string, days: string, from: string, to: string) => `${name}، ${days}: ${from} می‌شود ${to}`,
	between: (start: string, end: string) => `${start} تا ${end}`,
	and: ' و ',
	outside: (n: string) => `${n} نوبتِ ثبت‌شده بیرون از این ساعت‌هاست. لغو نمی‌شوند و سر جایشان می‌مانند.`,
	noDoctors: 'اول پزشک را اضافه کنید.',
	closed: (days: string) => `${days} تعطیل ثبت شده است و وقتی نشان داده نمی‌شود. اگر آن روز کار می‌کنید، اول آن را از «روزهای تعطیل» بردارید و ذخیره کنید؛ اگر فقط برای یک پزشک تعطیل است، در مشخصات همان پزشک.`,
	inactive: (n: string) => `${n} پزشکِ غیرفعال ساعت‌های قبلی خود را دارند و این‌جا تغییر نمی‌کنند؛ اگر دوباره فعالشان کردید، ساعتشان را هم تنظیم کنید.`,
	toClosedDays: 'روزهای تعطیل (پایین همین صفحه)',
	toDoctors: 'مشخصات پزشکان',
	openings: (n: string) => `${n} زمان تاریخ‌دار یا بازشدن استثنایی هم هست که جدا برقرار می‌ماند و ممکن است بیرون از این ساعت‌ها وقت باز کند.`,
	toOverrides: 'روزهای تعطیل',
	toRules: 'ساعت‌های کاری تاریخ‌دار',
	pageText: 'متن «ساعت کاری» روی صفحه‌های سایت جداگانه است؛ آن را هم همین‌طور بنویسید.',
	toPages: 'صفحه‌ها'
}, EN_HOURS, PT_HOURS);

/** Copy for the switches page. */
export const SWITCHES = bilingual({
	title: 'تنظیمات نوبت‌دهی',
	intro: 'هر خانهٔ خالی، پیش‌فرض خودش را دارد. هر خدمت و هر پزشک هم می‌تواند بعضی را برای خودش عوض کند.',
	back: 'نوبت‌ها',
	off: 'بخش نوبت‌دهی برای این سایت روشن نیست.',
	engineDefault: 'پیش‌فرض موتور',
	yours: 'تنظیم شما',
	siteDefault: 'پیش‌فرض سایت',
	saved: 'تنظیمات ذخیره شد.',
	conflict: 'این تنظیمات هم‌زمان جای دیگری تغییر کرده است. صفحه را دوباره بارگذاری کنید.',
	on: 'روشن',
	off_: 'خاموش',
	sameAsDuration: 'برابر مدت خدمت'
}, EN_SWITCHES, PT_SWITCHES);
