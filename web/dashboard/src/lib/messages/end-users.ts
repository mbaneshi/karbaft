import { bilingual } from '$lib/i18n';
import { END_USERS as EN_END_USERS, PROBLEMS as EN_PROBLEMS } from './en/end-users';
import { END_USERS as PT_END_USERS, PROBLEMS as PT_PROBLEMS } from './pt/end-users';

/** Copy for the end-users screen (#91). */
export const END_USERS = bilingual({
	nav: 'کاربران سایت',
	title: 'کاربران سایت',
	intro:
		'کسانی که در سایت با کد پیامکی وارد شده‌اند. شمارهٔ موبایل برای حفظ حریم خصوصی نشان داده نمی‌شود؛ برای پیدا کردن کسی، شماره‌اش را کامل یا چهار رقم آخرش را بنویسید.',
	total: (n: number) => `${n.toLocaleString('fa-IR')} کاربر`,
	table: 'فهرست کاربران سایت',
	search: 'جست‌وجوی شمارهٔ موبایل',
	searchHint: 'شمارهٔ کامل (۰۹۱۲۱۲۳۴۵۶۷) یا فقط چهار رقم آخر (۴۵۶۷)',
	find: 'پیدا کن',
	clear: 'همه',
	notFound: 'کاربری با این شماره نیست.',
	notFoundLast4: 'شمارهٔ هیچ کاربری با این چهار رقم تمام نمی‌شود.',
	/** Shown after a last-4 search: what the masked numbers mean. */
	last4Note: (n: number) =>
		`${n.toLocaleString('fa-IR')} کاربر شماره‌شان با این چهار رقم تمام می‌شود. بقیهٔ شماره نشان داده نمی‌شود؛ برای پاک کردن حساب کسی، شماره‌اش را کامل بنویسید.`,
	empty: 'هنوز کسی در سایت وارد نشده است.',
	emptyText: 'بازدیدکننده‌ها در صفحهٔ ورود سایت شمارهٔ موبایلشان را می‌دهند، کد پیامکی می‌گیرند و بعد از ورود این‌جا می‌آیند.',
	signInLink: 'صفحهٔ ورود سایت را ببینید',
	/** `[end_users]` is absent: the sign-in pages do not exist yet. */
	offTitle: 'ورود با پیامک هنوز روشن نشده است.',
	offText:
		'برای همین هیچ‌کس هنوز نمی‌تواند در سایت عضو شود و این فهرست خالی است. وقتی روشن شود، بازدیدکننده‌ها در صفحهٔ ورود سایت (نشانی ⁦/u/sign‑in⁩) شمارهٔ موبایلشان را می‌دهند، کد پیامکی می‌گیرند و این‌جا می‌آیند.',
	/** Sign-in exists but no SMS provider is set: codes cannot go out. */
	noSmsTitle: 'سرویس پیامک هنوز وصل نشده است.',
	noSmsText:
		'صفحهٔ ورود سایت (نشانی ⁦/u/sign‑in⁩) هست، ولی بدون پیامک کد ورود به کسی نمی‌رسد؛ برای همین هیچ‌کس هنوز نمی‌تواند عضو شود و این فهرست خالی است.',
	/** No Connections page yet (Phase W): who switches it on. `operator` from `/v1/site/info`. */
	howToConnect: (operator: string) =>
		`روشن کردن ورود و وصل کردن پیامک فعلاً با ${operator} است. صفحهٔ «اتصال‌ها» برای این کار بعداً به پیشخوان اضافه می‌شود.`,
	operatorFallback: 'ارائه‌دهندهٔ سرویس',
	columns: {
		id: 'شناسه',
		phone: 'شمارهٔ موبایل',
		created_at: 'عضو از',
		last_seen_at: 'آخرین ورود',
		sessions: 'ورودهای فعال'
	} as Record<string, string>,
	erase: 'پاک کردن حساب',
	eraseTitle: 'این حساب پاک شود؟',
	eraseText:
		'حساب، ورودهای فعال و هر کد ورود زندهٔ این کاربر پاک می‌شود و برنمی‌گردد. این کار در گزارش رویدادها به نام شما ثبت می‌شود.',
	eraseConfirm: 'پاک شود',
	cancel: 'انصراف',
	erased: 'حساب پاک شد.'
}, EN_END_USERS, PT_END_USERS);

export const PROBLEMS: Record<string, string> = bilingual({}, EN_PROBLEMS, PT_PROBLEMS);
