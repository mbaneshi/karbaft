import { bilingual } from '$lib/i18n';
import { APPT as EN_APPT, SWITCHES as EN_SWITCHES } from '$lib/messages/en/appointments';

/** Copy for the appointment screens (plain words, Persian digits through `faDigits`). */
export const APPT = bilingual({
	title: 'نوبت‌ها',
	intro: 'نوبت‌های یک روز، به تفکیک پزشک. وضعیت هر نوبت را با دکمه‌های زیرش عوض کنید.',
	off: 'بخش نوبت‌دهی برای این سایت روشن نیست.',
	settings: 'تنظیمات نوبت‌دهی',
	/** The full list of bookings (the `booking` entity), one click from the day view. */
	allBookings: 'همهٔ نوبت‌ها',
	newBooking: 'نوبت جدید',
	today: 'امروز',
	previousDay: 'روز قبل',
	nextDay: 'روز بعد',
	dayPicker: 'روز',
	noBookings: 'نوبتی ثبت نشده',
	noProviders: 'هنوز پزشکی تعریف نشده است.',
	phone: (m: string) => `موبایل ${m}`,
	tracking: (c: string) => `کد پیگیری ${c}`,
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
}, EN_APPT);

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
}, EN_SWITCHES);
