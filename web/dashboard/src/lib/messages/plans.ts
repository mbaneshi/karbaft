import { bilingual, LOCALE, NUMBER_TAG, resolve } from '$lib/i18n';
import { PLANS as EN_PLANS, PLAN_FIELD_ERRORS as EN_PLAN_FIELD_ERRORS } from './en/plans';
import { beforeNegative } from './format';
import { PLANS as PT_PLANS, PLAN_FIELD_ERRORS as PT_PLAN_FIELD_ERRORS } from './pt/plans';

/** Copy for the plans screen (#92): plans end users buy, and their purchases. */
import type { PurchaseStatus } from '$lib/api/plans';

/** Rials shown as toman, in Persian digits: «۱۵۰٬۰۰۰ تومان». */
export function toman(rial: number): string {
	return `${LOCALE === 'fa' ? beforeNegative(rial) : ''}${Math.trunc(rial / 10).toLocaleString(NUM)} ${resolve(LOCALE, 'تومان', 'toman')}`;
}

const NUM = NUMBER_TAG;
export const GB = 1_000_000_000;
export const MB = 1_000_000;

export const PLANS = bilingual({
	nav: 'طرح‌ها و فروش',
	title: 'طرح‌ها و فروش',
	intro: 'طرح‌هایی که کاربران سایت می‌خرند، و خریدهای آن‌ها. پرداخت از درگاه زیبال انجام می‌شود.',
	tabs: { plans: 'طرح‌ها', purchases: 'خریدها' },
	add: 'طرح تازه',
	edit: 'ویرایش',
	empty: 'هنوز طرحی نساخته‌اید.',
	emptyText: 'یک طرح بسازید تا کاربران بتوانند آن را در صفحهٔ «طرح‌ها»ی سایت بخرند.',
	active: 'در فروش',
	archived: 'بایگانی',
	perDays: (d: number) => `برای ${d.toLocaleString('fa-IR')} روز`,
	publicLink: 'صفحهٔ طرح‌ها در سایت',
	form: {
		newTitle: 'طرح تازه',
		editTitle: 'ویرایش طرح',
		description: 'قیمت و سهمیه‌ها فقط برای خریدهای بعدی تغییر می‌کنند.',
		name: 'نام طرح',
		slug: 'نشانی (انگلیسی)',
		slugHint: 'حروف کوچک انگلیسی، رقم و خط تیره؛ مثل pro',
		text: 'توضیح کوتاه',
		price: 'قیمت (تومان)',
		duration: 'مدت (روز)',
		storage: 'فضای ذخیره (گیگابایت)',
		maxFile: 'بزرگ‌ترین فایل (مگابایت)',
		shareLinks: 'پیوند اشتراک هم‌زمان',
		quotaHint: 'خالی بگذارید اگر این طرح چنین سهمیه‌ای ندارد.',
		position: 'ترتیب نمایش',
		active: 'در فروش باشد',
		save: 'ذخیره',
		cancel: 'انصراف',
		saved: 'طرح ذخیره شد.'
	},
	quota: {
		storage_bytes: (n: number) => `فضای ذخیره: ${bytes(n)}`,
		max_file_bytes: (n: number) => `بزرگ‌ترین فایل: ${bytes(n)}`,
		share_links: (n: number) => `پیوند اشتراک هم‌زمان: ${n.toLocaleString('fa-IR')}`
	} as Record<string, (n: number) => string>,
	purchases: {
		paidOnly: 'فقط پرداخت‌شده‌ها',
		empty: 'هنوز خریدی ثبت نشده است.',
		receipt: 'رسید',
		subject: 'کاربر',
		at: 'تاریخ',
		paidAt: 'پرداخت',
		expires: 'پایان اعتبار',
		refNumber: 'شمارهٔ پیگیری',
		refunded: 'بازپرداخت',
		more: 'خریدهای قدیمی‌تر',
		refund: 'بازپرداخت',
		refundTitle: 'ثبت بازپرداخت دستی',
		refundText:
			'پول را بیرون از سامانه (پنل درگاه یا کارت به کارت) برگردانید و این‌جا ثبت کنید. با ثبت، طرح کاربر بی‌درنگ لغو می‌شود. این کار برگشت‌پذیر نیست.',
		refundAmount: 'مبلغ بازگشتی (تومان)',
		refundNote: 'یادداشت (مثلاً شمارهٔ پیگیری بازپرداخت)',
		refundSave: 'ثبت بازپرداخت',
		refundDone: 'بازپرداخت ثبت شد و طرح لغو شد.'
	},
	status: {
		pending: 'در انتظار پرداخت',
		paid: 'پرداخت‌شده',
		failed: 'ناموفق',
		expired: 'منقضی',
		refunded: 'بازپرداخت‌شده'
	} as Record<PurchaseStatus, string>
}, EN_PLANS, PT_PLANS);

function bytes(n: number): string {
	const u = bilingual({ gb: 'گیگابایت', mb: 'مگابایت', b: 'بایت' }, { gb: 'GB', mb: 'MB', b: 'bytes' });
	if (n >= GB && n % GB === 0) return `${(n / GB).toLocaleString(NUM)} ${u.gb}`;
	if (n >= MB && n % MB === 0) return `${(n / MB).toLocaleString(NUM)} ${u.mb}`;
	return `${n.toLocaleString(NUM)} ${u.b}`;
}

/** One Persian line per quota; unknown keys show their name. */
export function quotaLines(q: Record<string, number>): string[] {
	return Object.entries(q).map(([k, v]) => PLANS.quota[k]?.(v) ?? `${k}: ${v.toLocaleString(NUM)}`);
}

/** Field and root codes the plan commands return. */
export const PLAN_FIELD_ERRORS: Record<string, string> = bilingual({
	taken: 'طرح دیگری همین نشانی را دارد.',
	multipleOf: 'قیمت باید تومان کامل باشد.',
	minimum: 'کمتر از حد مجاز است.',
	maximum: 'بیشتر از حد مجاز است.',
	pattern: 'قالب درست نیست.',
	maxLength: 'بلندتر از حد مجاز است.',
	refunded: 'این خرید پیش‌تر بازپرداخت شده است.',
	not_paid: 'فقط خرید پرداخت‌شده بازپرداخت می‌شود.'
}, EN_PLAN_FIELD_ERRORS, PT_PLAN_FIELD_ERRORS);
