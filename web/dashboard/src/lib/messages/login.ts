import { bilingual } from '$lib/i18n';
import { LOGIN as EN_LOGIN, PROBLEMS as EN_PROBLEMS } from './en/login';
import { LOGIN as PT_LOGIN, PROBLEMS as PT_PROBLEMS } from './pt/login';

/** Copy for the sign-in screen. */
export const LOGIN = bilingual({
	title: 'ورود',
	intro: 'برای مدیریت سایت وارد پیشخوان شوید.',
	codeTab: 'کد پیامکی',
	passwordTab: 'رمز عبور',
	codeUnavailable: 'این سایت هنوز نمی‌تواند کد بفرستد. با نام کاربری و رمز عبور وارد شوید.',
	tabsLabel: 'روش ورود',
	phone: 'شماره موبایل',
	phoneHint: 'مثل ۰۹۱۲۱۲۳۴۵۶۷',
	badPhone: 'شماره موبایل درست نیست. یک شماره موبایل ایرانی بنویسید، مثل ۰۹۱۲۱۲۳۴۵۶۷.',
	sendCode: 'فرستادن کد',
	codeSent: 'اگر این شماره حساب داشته باشد، کد ورود با پیامک (و در بله، اگر وصل کرده‌اید) فرستاده شد.',
	code: 'کد ورود',
	codeHint: 'کد ۶ رقمی؛ تا ۵ دقیقه معتبر است.',
	resend: 'فرستادن دوباره',
	resendIn: (s: string) => `فرستادن دوباره (${s} ثانیه)`,
	otherNumber: 'شماره دیگر',
	passwordNeeded: 'این حساب برای ورود، رمز عبور را هم لازم دارد.',
	wrongCode: (left: number) => `کد درست نیست. ${left.toLocaleString('fa-IR')} بار دیگر می‌توانید امتحان کنید.`,
	wrongPassword: (left: number) =>
		`رمز عبور درست نیست. ${left.toLocaleString('fa-IR')} بار دیگر می‌توانید امتحان کنید.`,
	username: 'نام کاربری',
	password: 'رمز عبور',
	againTitle: 'نشست تمام شد؛ دوباره وارد شوید',
	againSelf: 'وارد که شدید، خودش ذخیره می‌شود؛ نوشته‌هایتان سرِ جایش است.',
	againDone: 'وارد شدید. همان دکمه را دوباره بزنید.',
	againText: 'وارد که شدید، همان دکمه را دوباره بزنید؛ نوشته‌هایتان سرِ جایش است.',
	againOther: 'با حساب دیگری وارد شدید؛ صفحه از نو باز شد.',
	later: 'بعداً',
	submit: 'ورود',
	forgot: 'رمز را فراموش کرده‌اید؟ از مدیر سایت یک پیوند ورود تازه بخواهید.'
}, EN_LOGIN, PT_LOGIN);

export const PROBLEMS: Record<string, string> = bilingual<Record<string, string>>({
	'auth.invalid_phone': LOGIN.badPhone,
	'auth.code_invalid': 'این کد دیگر معتبر نیست. یک کد تازه بگیرید.',
	'auth.code_wrong': 'کد درست نیست.',
	'auth.code_burnt': 'کد چند بار اشتباه وارد شد و باطل شد. یک کد تازه بگیرید.',
	'auth.too_many_codes': 'برای این شماره کد زیادی خواسته شد. کمی بعد دوباره امتحان کنید، یا با رمز عبور وارد شوید.',
	'auth.code_unavailable': 'این سایت فعلاً نمی‌تواند کد بفرستد. با رمز عبور وارد شوید.',
	'auth.password_required': LOGIN.passwordNeeded,
	'auth.password_wrong': 'رمز عبور درست نیست.',
	'auth.phone_taken': 'این شماره برای کاربر دیگری ثبت شده است.'
}, EN_PROBLEMS, PT_PROBLEMS);
