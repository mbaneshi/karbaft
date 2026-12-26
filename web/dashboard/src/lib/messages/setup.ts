import { bilingual } from '$lib/i18n';
import { SETUP as EN_SETUP, PROBLEMS as EN_PROBLEMS } from './en/setup';
import { SETUP as PT_SETUP, PROBLEMS as PT_PROBLEMS } from './pt/setup';

/** Copy for the owner's first-password screen (#201, one-time setup link). */
export const SETUP = bilingual({
	title: 'ساخت رمز عبور',
	intro: 'به پیشخوان سایتتان خوش آمدید. یک رمز عبور برای خودتان بگذارید؛ این پیوند فقط یک بار کار می‌کند.',
	password: 'رمز عبور تازه',
	hint: 'دست‌کم ۸ حرف',
	confirm: 'تکرار رمز عبور',
	mismatch: 'دو رمز عبور یکی نیستند.',
	weak: 'رمز عبور باید دست‌کم ۸ حرف باشد.',
	submit: 'ذخیره و ورود',
	noToken: 'این پیوند کامل نیست. پیوندی را که با پیامک گرفتید دوباره و کامل باز کنید.',
	doneTitle: 'رمز عبور ذخیره شد',
	username: 'نام کاربری شما:',
	remember: 'از این پس با همین نام کاربری و رمز عبورتان وارد می‌شوید.',
	toDashboard: 'رفتن به پیشخوان',
	toLogin: 'ورود با رمز عبور'
}, EN_SETUP, PT_SETUP);

export const PROBLEMS: Record<string, string> = bilingual({
	'auth.link_invalid': 'این پیوند معتبر نیست یا پیش‌تر استفاده شده است. اگر رمزتان را گذاشته‌اید، وارد شوید.',
	'auth.link_expired': 'مهلت این پیوند تمام شده است. از کسی که سایت را برایتان ساخته پیوند تازه بخواهید.'
}, EN_PROBLEMS, PT_PROBLEMS);
