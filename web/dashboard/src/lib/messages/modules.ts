import { bilingual } from '$lib/i18n';
import { moduleAbout } from '$lib/moduleTexts';
import { MODULES as EN_MODULES } from './en/modules';
import { MODULES as PT_MODULES } from './pt/modules';

/** Copy for the site's features page (#366): which parts of the dashboard are on. */
const OWN_MODULES = bilingual({
	nav: 'امکانات سایت',
	title: 'امکانات سایت',
	intro: 'هر بخشی که کسب‌وکارتان لازم دارد روشن کنید؛ بخش خاموش از منو و سایت کنار می‌رود و داده‌هایش می‌ماند.',
	switched: (label: string, on: boolean) => `«${label}» ${on ? 'روشن' : 'خاموش'} شد. منو دوباره بارگذاری می‌شود.`,
	failed: 'تغییر انجام نشد:',
	auto: 'این بخش خودکار خاموش است، چون سرویسی که لازم دارد برای این سایت تنظیم نشده.',
	/** One sentence: what a locked feature does and how to get it. */
	locked: (label: string, about: string | undefined) =>
		`«${label}»${about ? ` برای ${about.replace(/\.$/, '')} است و` : ''} با «فعال‌سازی» و پرداخت از کیف پول سایت باز می‌شود؛ داده‌هایتان می‌ماند.`,
	lockedNav: (label: string) => `${label} (قفل)`,
	endedNav: (label: string) => `${label} (تمام شده)`,
	ended: (label: string, date: string) =>
		`دسترسی به «${label}» در ${date} تمام شد. داده‌هایتان می‌ماند و می‌توانید آن‌ها را ببینید؛ برای تغییر، تمدید کنید.`,
	yes: 'بله',
	no: 'خیر',
	until: (label: string, date: string) => `دسترسی به «${label}» تا ${date} باز است.`,
	cannotRenew: 'فعلاً از این‌جا تمدید نمی‌شود.',
	view: (label: string) => `دیدن ${label}`,
	/** Over a locked module's own screens. */
	readOnlyEnded: 'اشتراک این امکان تمام شده است. داده‌هایتان را می‌توانید ببینید؛ برای تغییر، آن را تمدید کنید.',
	readOnlyLocked: 'این امکان فعال نیست. داده‌هایتان را می‌توانید ببینید؛ برای تغییر، آن را فعال کنید.',
	waits: (label: string) => `منتظر «${label}»: تا فعال‌شدن آن، بازدیدکننده‌ها این بخش را نمی‌بینند.`,
	unlock: 'فعال‌سازی',
	ending: (label: string, date: string) =>
		`دسترسی به «${label}» در ${date} تمام می‌شود؛ تمدید، دورهٔ تازه را از همان تاریخ شروع می‌کند.`,
	renew: 'تمدید',
	priceChanged: 'قیمت تغییر کرده است؛ دوباره نگاه کنید.',
	offer: (rial: number, days: number) => `${rial.toLocaleString('fa-IR')} ریال برای ${days.toLocaleString('fa-IR')} روز`,
	balance: (rial: number) => `موجودی کیف پول: ${rial.toLocaleString('fa-IR')} ریال`,
	confirm: 'پرداخت از کیف پول',
	missing: (rial: number) => `کمبود موجودی: ${rial.toLocaleString('fa-IR')} ریال`,
	topup: 'افزایش اعتبار کیف پول',
	minTopup: (rial: number) =>
		`کمترین افزایش اعتبار ${rial.toLocaleString('fa-IR')} ریال است و همین مبلغ پر می‌شود؛ مازاد در کیف پول می‌ماند.`,
	maxTopup: (rial: number) =>
		`هر پرداخت حداکثر ${rial.toLocaleString('fa-IR')} ریال است و همین مبلغ پر می‌شود؛ برای باقی‌مانده دوباره اعتبار بیفزایید.`,
	noTopupRight: 'افزایش اعتبار کیف پول در دسترسی شما نیست؛ از مدیر سایت بخواهید.',
	/** What the owner fills in before visitors can use a feature. */
	needs: {
		appointments: 'پیش از آن‌که بازدیدکننده‌ها بتوانند نوبت بگیرند، باید شعبه، خدمت، پزشک یا کارشناس و ساعت کاری را خودتان وارد کنید.',
		shop: 'پیش از باز شدن فروشگاه برای بازدیدکننده‌ها، باید دست‌کم یک دسته و یک کالا را خودتان وارد و منتشر کنید.'
	} as Record<string, string>,
	notLoaded:
		'فهرست مجوزها هنوز روی این سایت بارگذاری نشده و از پنل وارد نمی‌شود؛ تا مدیر فنی آن را بارگذاری نکند، فعال‌سازی ممکن نیست.',
	noOffer: 'شرایط فعال‌سازی خوانده نشد. کمی بعد دوباره تلاش کنید.',
	/** One plain line per module id; a module without one shows only its name. */
	about: {
		appointments: 'نوبت‌دهی آنلاین، روز کاری، پزشکان یا کارشناسان و خدمات.',
		leads: 'پیام‌ها و درخواست‌هایی که بازدیدکننده‌ها از فرم‌های سایت می‌فرستند.',
		shop: 'کالاها، دسته‌ها و درخواست‌های خرید.',
		faq: 'فهرست جداگانهٔ پرسش‌های متداول.',
		knowledge: 'منبع‌های دانش برای دستیار هوشمند.',
		fleet: 'اتاق کنترل: سایت‌های مشتری و درخواست‌های سایت.',
		licenses: 'فهرست مرجع انواع مجوز برای نمایش در سایت؛ فقط خواندنی است و از پنل ویرایش نمی‌شود.',
		journeys: 'مسیرهای گام‌به‌گام که بازدیدکننده را از نقطهٔ شروعش تا هدفش راهنمایی می‌کنند.',
		studio: 'ساختن پوستر، اسلاید، ویدیوی کوتاه یا صدا از یک سند ساده.',
		seo: 'عنوان، توضیح و نشانی اصلی هر صفحه برای جست‌وجوگرها، و برچسب‌های تأیید سایت.',
		redirects: 'نشانی‌های قدیمی سایت را به نشانی تازه می‌فرستد تا پیوندهای قدیمی از کار نیفتند.',
		aliases: 'نشانی‌های قدیمی را بدون انتقال، با همان محتوای صفحهٔ تازه جواب می‌دهد.',
		work: 'کارهایی که باید انجام شود: چه کاری، تا کی، به عهدهٔ چه کسی و دربارهٔ کدام درخواست یا نوبت.'
	} as Record<string, string>
} as const, EN_MODULES, PT_MODULES);

/** The screen's words; a module's sentence about itself is its own (routes/<module>/texts.ts). */
export const MODULES = { ...OWN_MODULES, about: { ...OWN_MODULES.about, ...moduleAbout } as Record<string, string> };
