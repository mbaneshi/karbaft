import { bilingual } from '$lib/i18n';
import { moduleFeatures } from '$lib/moduleTexts';
import { USAGE as EN_USAGE, PROBLEMS as EN_PROBLEMS } from './en/usage';
import { USAGE as PT_USAGE, PROBLEMS as PT_PROBLEMS } from './pt/usage';

/** Copy for the Usage (wallet) page. */
const OWN_USAGE = bilingual({
	nav: 'گزارش مصرف',
	title: 'گزارش مصرف',
	freeMode: 'کیف پول هنوز فعال نشده است؛ مصرف ثبت می‌شود اما هزینه‌ای کم نمی‌شود.',
	balance: 'موجودی',
	held: 'رزروشده',
	available: 'قابل استفاده',
	holdsTitle: 'رزروهای باز',
	totalsTitle: 'مصرف به تفکیک قابلیت',
	ledgerTitle: 'گردش حساب',
	capability: 'قابلیت',
	spent: 'هزینه',
	uses: 'دفعات',
	quantity: 'مقدار',
	amount: 'مبلغ',
	kind: 'نوع',
	at: 'زمان',
	expires: 'پایان مهلت',
	note: 'توضیح',
	empty: 'موردی نیست.',
	/** Used until `/v1/site/info` names the operator: "the service provider". */
	operatorFallback: 'ارائه‌دهندهٔ سرویس',
	pricesTitle: 'تعرفه‌ها',
	/** `operator` comes from `/v1/site/info` (S2): the engine never names one itself. */
	pricesHint: (operator: string) => `تعرفه‌ها را ${operator} تعیین می‌کند و از این‌جا تغییر نمی‌کنند.`,
	holdPerCall: 'رزرو هر درخواست هوش مصنوعی',
	minCharge: 'کمترین هزینهٔ هر درخواست بدون گزارش مصرف',
	markup: 'افزوده روی هزینهٔ ارائه‌دهنده',
	model: 'مدل',
	per1kIn: 'هر هزار توکن ورودی',
	per1kOut: 'هر هزار توکن خروجی',
	unit: 'واحد',
	perUnit: 'هر واحد',
	aiCallsTitle: 'درخواست‌های هوش مصنوعی',
	aiStatus: 'وضعیت',
	aiModel: 'مدل',
	aiTokens: 'توکن (ورودی / خروجی)',
	aiEstimated: 'هزینهٔ تخمینی',
	aiCharge: 'مبلغ کم‌شده',
	aiStatuses: { ok: 'موفق', error: 'خطا', running: 'در حال انجام' } as Record<string, string>,
	aiErrors: {
		auth: 'خطای دسترسی به ارائه‌دهنده',
		quota: 'سقف مصرف ارائه‌دهنده',
		unavailable: 'ارائه‌دهنده در دسترس نبود',
		insufficient_funds: 'اعتبار کافی نبود',
		other: 'خطای دیگر'
	} as Record<string, string>,
	kinds: {
		topup: 'شارژ',
		hold: 'رزرو',
		capture: 'برداشت',
		release: 'آزادسازی',
		adjust: 'اصلاح'
	} as Record<string, string>,
	capabilities: {
		ai: 'هوش مصنوعی',
		sms: 'پیامک',
		storage: 'فضای ذخیره‌سازی'
	} as Record<string, string>,
	/** A sold feature by its module id; the ledger's key is never shown. */
	features: {
		aliases: 'نشانی‌های قدیمی با محتوا',
		appointments: 'نوبت‌دهی',
		cad: 'نقشه‌کشی',
		charges: 'اجاره و شارژ',
		content: 'محتوا',
		faq: 'پرسش‌های متداول',
		fleet: 'ناوگان',
		journeys: 'سفرها',
		knowledge: 'دانش',
		leads: 'سرنخ‌ها',
		licenses: 'مجوزها',
		mcp: 'درِ عامل‌های بیرونی (MCP)',
		redirects: 'نشانی‌های قدیمی',
		seo: 'سئو',
		shop: 'فروشگاه',
		studio: 'استودیو',
		work: 'کارها'
	} as Record<string, string>,
	otherFeature: 'امکان دیگر',
	units: { '30d': 'یک ماه', '365d': 'یک سال', message: 'هر پیام' } as Record<string, string>
}, EN_USAGE, PT_USAGE);

/** The usage screen's words; a module's name on it is its own (routes/<module>/texts.ts). */
export const USAGE = { ...OWN_USAGE, features: { ...OWN_USAGE.features, ...moduleFeatures } as Record<string, string> };

/** Problem codes of the wallet feature, merged into `problemMessage` by the index. */
export const PROBLEMS: Record<string, string> = bilingual({
	'wallet.insufficient_funds': 'اعتبار کیف پول برای این کار کافی نیست. ابتدا کیف پول را شارژ کنید.',
	'payment.unavailable': 'درگاه پرداخت فعلاً در دسترس نیست. کمی بعد دوباره امتحان کنید.',
}, EN_PROBLEMS, PT_PROBLEMS);
