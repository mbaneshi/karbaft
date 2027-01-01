/**
 * Shared message helpers. Copy lives per feature in `$lib/messages/<feature>.ts`
 * (registry seam, W0): a new screen adds its own file and imports it directly.
 * A feature file (or a module's own `routes/<module>/messages.ts`) may also `export const PROBLEMS: Record<string, string>` for
 * its own problem codes; they are merged here without editing this file.
 */
import type { Problem } from '$lib/api';
import { bilingual } from '$lib/i18n';
import * as en from './en/index';
import { stoppedReply } from './agent';
import { MONEY } from './money';
import CODES from './field-codes.json';

export { rial } from './format';

/** Persian copy for API problem codes. The server's English `detail` is for developers only. */
const BASE_PROBLEMS: Record<string, string> = bilingual<Record<string, string>>({
	'auth.unauthenticated': 'لطفاً دوباره وارد شوید.',
	'auth.invalid_credentials': 'نام کاربری یا رمز عبور درست نیست.',
	'auth.wrong_password': 'رمز عبور فعلی درست نیست.',
	'auth.proof_required': 'رمز عبور فعلی یا کد شمارهٔ فعلی را بنویسید.',
	'auth.too_many_attempts': 'تلاش‌های ناموفق زیاد بود؛ چند دقیقهٔ دیگر دوباره امتحان کنید.',
	'auth.weak_password': 'رمز عبور تازه باید دست‌کم ۸ حرف باشد و با رمز عبور فعلی فرق کند.',
	'auth.forbidden': 'اجازه‌ی این کار را ندارید.',
	'command.not_found': 'این دستور وجود ندارد.',
	'command.needs_approval': 'این کار به تأیید نیاز دارد.',
	'settings.unknown_group': 'گروه تنظیمات یافت نشد.',
	'settings.conflict': 'این تنظیمات در جای دیگری تغییر کرده. صفحه را تازه کنید.',
	'entity.not_found': 'این مورد پیدا نشد.',
	'entity.conflict': 'این مورد در جای دیگری تغییر کرده. دوباره بارگذاری کنید.',
	'entity.referenced': 'موردهای دیگری هنوز به این مورد پیوند دارند؛ اول آن‌ها را تغییر دهید یا حذف کنید.',
	'changeset.not_found': 'این پیشنهاد پیدا نشد.',
	'changeset.decided': 'درباره‌ی این پیشنهاد پیش‌تر تصمیم گرفته شده است.',
	'changeset.stale': 'صفحه پس از این پیشنهاد تغییر کرده است؛ دوباره از دستیار بخواهید.',
	'approval.decided': 'درباره‌ی این مورد پیش‌تر تصمیم گرفته شده است.',
	'approval.expired': 'مهلت این مورد تمام شد و تصمیمی برایش ثبت نشد.',
	'approval.stale': 'این مورد دیگر لازم نیست؛ کاری که منتظرش بود تمام یا لغو شده است.',
	'approval.held': 'با توقف اضطراری نگه داشته شده است؛ بعد از برداشتن توقف دوباره امتحان کنید.',
	'agent.unavailable': 'دستیار هوش مصنوعی فعلاً در دسترس نیست.',
	'agent.conversation_needs_engine': 'در این گفت‌وگو سندی پیوست شده بود و اکنون ادامه‌اش ممکن نیست. گفت‌وگوی تازه‌ای باز کنید.',
	'agent.documents_off': 'دستیار این سایت فعلاً سند نمی‌پذیرد.',
	'document.too_large': 'حجم این فایل از حد مجاز بیشتر است.',
	'document.unpacks_too_large': 'محتوای فشردهٔ این فایل بیش از حد بزرگ است.',
	'document.too_slow': 'خواندن این فایل بیش از حد طول کشید.',
	'document.protected': 'این فایل رمز دارد. نسخهٔ بدون رمز آن را بفرستید.',
	'document.no_text': 'این PDF تصویر است (اسکن) و متنی برای خواندن ندارد.',
	'document.unreadable': 'این فایل خراب است یا قابل خواندن نیست.',
	'document.unsupported': 'این نوع فایل خوانده نمی‌شود.',
	'document.no_room': 'الان جای کافی برای خواندن فایل نیست. کمی بعد دوباره بفرستید.',
	'document.busy': 'الان فایل‌های دیگری در حال خواندن است. کمی بعد دوباره بفرستید.',
	'agent.conversation_not_found': 'این گفت‌وگو پیدا نشد.',
	'agent.turn_not_found': 'این نوبت پیدا نشد.',
	'agent.paused': 'دستیار فعلاً متوقف شده است. پس از راه‌اندازی دوباره، پیامتان را بفرستید.',
	'ai.off': 'هوش مصنوعی در تنظیمات این سایت خاموش است.',
	'ai.no_local_model': 'این سایت فقط از مدل محلی استفاده می‌کند و مدل محلی هنوز راه‌اندازی نشده است.',
	'ai.pictures_off': 'خواندن تصویر در تنظیمات این سایت خاموش است.',
	'ai.pictures_local_only': 'این سایت فقط از مدل محلی استفاده می‌کند و تصویر برای آن فرستاده نمی‌شود.',
	'ai.picture_unreadable': 'مدل این سایت نتوانست این تصویر را بخواند. تصویر کنار گذاشته شد؛ می‌توانید پیام را بدون آن بفرستید.',
	'block.not_found': 'این بلوک پیدا نشد.',
	'block.taken': 'شناسه‌ی این بلوک پیش‌تر استفاده شده است.',
	'block.type': 'نوع این بلوک درست نیست.',
	'module.disabled': 'این بخش فعال نیست.',
	'subscription.ended':
		'اشتراک این امکان تمام شده است. داده‌هایتان را می‌توانید ببینید و خروجی بگیرید؛ برای تغییر، آن را از صفحهٔ «امکانات سایت» تمدید کنید.',
	'capability.missing': 'این امکان برای این سایت راه‌اندازی نشده است.',
	'validation.failed': 'چند مورد را باید اصلاح کنید.',
	'request.malformed': 'درخواست نامعتبر است.',
	rate_limited: 'تلاش‌ها زیاد بود؛ کمی بعد دوباره امتحان کنید.',
	'server.busy': 'سرور مشغول است؛ چند لحظهٔ دیگر دوباره امتحان کنید.',
	internal: 'خطای سرور. دوباره امتحان کنید.'
}, en.BASE_PROBLEMS);

/** Every `PROBLEMS` export of a sibling feature file, merged over the base table. */
const featureModules = import.meta.glob<{ PROBLEMS?: Record<string, string> }>(
	// A module may bring its own codes in `routes/<module>/messages.ts`, with no change here.
	['./*.ts', '!./index.ts', '!./*.test.ts', '../../routes/*/messages.ts'],
	{ eager: true }
);
const PROBLEMS: Record<string, string> = Object.assign(
	{},
	BASE_PROBLEMS,
	...Object.values(featureModules).map((m) => m.PROBLEMS ?? {})
);

const PROBLEM_FALLBACK = bilingual('خطایی رخ داد. دوباره امتحان کنید.', en.PROBLEM_FALLBACK);

export function problemMessage(p: Problem): string {
	if (p.code === 'agent.paused' && p.unfinished) return stoppedReply(p.charged_rial);
	if (p.code === 'entity.referenced' && p.error_codes?.[''] === 'payment.recorded')
		return OWNER_FIELDS['payment.recorded'];
	// A stored record with two values for one field: what to do, on every screen.
	if (p.error_codes?.[''] === 'record.two_values') return OWNER_FIELDS['record.two_values'];
	// A rial-only action refused on a site that is not rial (any status): one plain sentence.
	if (p.error_codes?.[''] === 'currency_closed') return MONEY.closed;
	return (p.code !== undefined && PROBLEMS[p.code]) || PROBLEM_FALLBACK;
}

/**
 * The codes a visitor also sees, worded once by the server's table
 * (`crates/server/src/action.rs`, `FIELD_CODES`) and generated into
 * `field-codes.json` by `crates/server/tests/field_messages.rs`. The empty
 * code is the fallback.
 */
const shared = (code: keyof typeof CODES) => bilingual(CODES[code].fa, CODES[code].en);
const VISITOR: Record<string, string> = Object.fromEntries(
	(Object.keys(CODES) as (keyof typeof CODES)[])
		.filter((c) => c !== '' && c !== 'minLength')
		.map((c) => [c, shared(c)])
);

/** Persian copy for the JSON-Schema keyword that failed (`error_codes` values). */
const OWNER_FIELDS: Record<string, string> = bilingual<Record<string, string>>({
	pattern: 'قالب درست نیست.',
	type: 'نوع مقدار درست نیست.',
	additionalProperties: 'فیلد ناشناخته.',
	enum: 'یکی از گزینه‌ها را انتخاب کنید.',
	minimum: 'کمتر از حد مجاز است.',
	maximum: 'بیشتر از حد مجاز است.',
	minItems: 'تعداد موارد کمتر از حد مجاز است.',
	maxItems: 'تعداد موارد بیشتر از حد مجاز است.',
	contrast: 'این رنگ با زمینه‌اش خوانا نیست؛ رنگ دیگری انتخاب کنید.',
	'palette.blend': 'نوشته روی این آمیزه خوانا نمی‌شود؛ دو رنگ نزدیک‌تر به هم انتخاب کنید، یا «تا» را خالی بگذارید.',
	'palette.ground': 'زمینهٔ صفحه باید رنگی بسیار روشن و کم‌رنگ باشد، مثل کاغذ؛ رنگ روشن‌تری انتخاب کنید.',
	slug: 'نشانی فقط می‌تواند حروف کوچک انگلیسی، رقم و خط تیره داشته باشد و نباید از نشانی‌های رزروشده باشد.',
	'slug.taken': 'این نشانی پیش‌تر استفاده شده است.',
	'card.number': 'این شمارهٔ کارت درست نیست. ۱۶ رقم روی کارت را یکی‌یکی دوباره ببینید.',
	'card.holder': 'نام صاحب کارت را بنویسید تا خریدار پیش از واریز آن را ببیند.',
	'field.locked': 'این خانه با دست عوض نمی‌شود.',
	'record.two_values': 'این پرونده برای یک خانه دو مقدار دارد و معلوم نیست کدام درست است. فرمِ خودِ پرونده را باز کنید، مقدارِ درست را ببینید و ذخیره کنید؛ بعد دوباره امتحان کنید.',
	'payment.recorded': 'روی این فرصت فروش پرداختی ثبت شده است و حذف نمی‌شود.',
	ref: 'مورد انتخاب‌شده پیدا نشد؛ دوباره انتخاب کنید.',
	'block.id': 'شناسه‌ی بلوک فقط می‌تواند حروف کوچک انگلیسی، رقم و خط تیره داشته باشد.',
	'block.unknown': 'این نوع بلوک شناخته نیست.',
	'block.duplicate_id': 'شناسه‌ی این بلوک تکراری است.',
	'block.variant': 'این چیدمان برای این بلوک وجود ندارد.',
	'scale.order': 'ترتیب اندازه‌ها درست نیست: هر پله باید از پلهٔ پیش از خود بزرگ‌تر باشد.',
	'bind.shape': 'تنظیم داده‌های این بلوک درست نیست.',
	'bind.source': 'این منبع داده برای این بلوک وجود ندارد.',
	'bind.where': 'این فیلتر برای این منبع داده درست نیست.',
	'bind.limit': 'تعداد بیرون از حد مجاز این منبع داده است.',
	'bind.count': 'یک صفحه حداکثر هشت بلوک داده‌دار می‌تواند داشته باشد.',
	'node.bind': 'این بلوک داده‌ای نمی‌خواند و تنظیم داده ندارد.',
	'on.shape': 'تنظیم عمل این فرم درست نیست.',
	'on.command': 'فرم فقط می‌تواند درخواستی را ثبت کند که بازدیدکننده می‌فرستد.',
	'on.target': 'عمل فرم باید همان مقصد فرم باشد.',
	'form.sensitive': 'کد ملی، شمارهٔ کارت و حساب، رمز و مدرک را نمی‌شود در فرم پرسید: این‌ها اطلاعات حساس‌اند و نباید همراه درخواست نگه داشته شوند.',
	'form.choices_few': 'پرسش چندگزینه‌ای دست‌کم دو گزینه می‌خواهد؛ هر گزینه در یک خط.',
	'form.choices_many': 'بیش از هشت گزینه نمی‌شود؛ گزینه‌های اضافه را بردارید.',
	'form.questions_target': 'این فرم پرسش دلخواه نمی‌پذیرد؛ پرسش‌ها فقط در فرم درخواست کار می‌کنند.',
	'on.input': 'این خانه را فرم نمی‌تواند بفرستد؛ صفحه و رضایت را سایت خودش می‌گذارد.',
	'expr.path': 'این باید یک نشانی ساده مثل {{form.name}} باشد.',
	'expr.root': 'این نشانی فقط می‌تواند از خانه‌های همین فرم باشد.',
	'expr.field': 'این خانه در فرم نیست.',
	'node.on': 'این بلوک کاری انجام نمی‌دهد و تنظیم عمل ندارد.',
	'node.parent': 'این بلوک اینجا جا نمی‌گیرد.',
	'style.value': 'این ترکیب ظاهر درست نیست.',
	'style.not_yet': '«چند ستون»، «چند ردیف» و «ماندن در دید» در این نسخه فقط خوانده می‌شوند؛ نمی‌شود افزودشان یا عوضشان کرد. برداشتنشان آزاد است.',
	'layout.off': 'صفحه‌ساز خاموش است؛ آن را در تنظیمات روشن کنید.',
	'wrap.siblings': 'فقط بلوک‌های پشت سر هم در یک جا را می‌توان با هم در کادر گذاشت.',
	'wrap.container': 'فقط در یک کادر خالی می‌توان گذاشت.',
	'unwrap.container': 'فقط کادر را می‌توان برداشت.',
	'composition.unknown': 'این قطعه در کتابخانهٔ سایت نیست.',
	'composition.version': 'این نسخه از قطعه وجود ندارد.',
	'composition.cycle': 'یک قطعه نمی‌تواند خودش را، مستقیم یا از راه قطعهٔ دیگری، در خود بگذارد.',
	'composition.prop': 'این خانهٔ قطعه درست تعریف نشده است.',
	'composition.slot': 'این بلوک در این جای قطعه جا نمی‌گیرد.',
	'composition.type': 'نام این قطعه درست نیست.',
	'composition.region': 'این قطعه اینجا جا نمی‌گیرد.',
	'composition.used': 'این نسخه هنوز در صفحه‌ای به کار رفته است.',
	'composition.taken': 'این نسخه از قطعه پیش‌تر ذخیره شده است.',
	'composition.immutable': 'نسخهٔ ذخیره‌شدهٔ قطعه عوض نمی‌شود؛ نسخهٔ تازه بسازید.',
	'composition.next': 'شمارهٔ نسخهٔ تازه باید درست بعدیِ آخرین نسخه باشد.',
	'redirect.loop': 'این تغییر مسیر دوباره به خودش برمی‌گردد.',
	'seo.one_site': 'مشخصات سازمان فقط یک ردیف دارد؛ همان را ویرایش کنید.',
	'slot.taken': 'این زمان گرفته شده است؛ زمان دیگری بگذارید.',
	'fleet.purpose_fixed': 'پس از ساختن کار، نوع درخواست عوض نمی‌شود.',
	'composition.shape': 'این قطعه درست ساخته نشده است.',
	'composition.none': 'همهٔ صفحه‌ها همین نسخه را دارند.',
	'pin.instance': 'فقط قطعه را می‌توان به نسخهٔ دیگری برد.',
	'detach.instance': 'فقط قطعه را می‌توان جدا کرد.',
	'repeat.child': 'تکرار فقط یک بلوک نمونه دارد.',
	'repeat.nested': 'تکرار درون تکرار نمی‌شود.',
	'repeat.inside': 'این بلوک در تکرار جا نمی‌گیرد.',
	'repeat.field': 'این خانه در داده‌ها نیست.',
	'repeat.each': 'تکرار باید روی یک فهرست قطعه باشد.'
}, en.FIELDS, {
	'record.two_values': 'Este registo guarda dois valores para o mesmo campo e não se sabe qual está certo. Abra o formulário do próprio registo, confirme o valor e guarde; depois tente de novo.',
	'style.not_yet': 'Colunas, linhas e ficar à vista só são lidos nesta versão: não podem ser adicionados nem alterados. Podem ser removidos.',
	'composition.next': 'Uma versão nova tem de ser a seguinte à última.',
	'redirect.loop': 'Este redirecionamento volta para si mesmo.',
	'seo.one_site': 'Só há uma linha da organização; edite essa.',
	'slot.taken': 'Este horário já está ocupado; escolha outro.',
	'fleet.purpose_fixed': 'Depois de criado o trabalho, o tipo de pedido não muda.'
});

const FIELDS: Record<string, string> = { ...OWNER_FIELDS, ...VISITOR };

const FIELD_FALLBACK = shared('');

const MIN_EMPTY = shared('minLength');
const MIN_SHORT = bilingual('کوتاه‌تر از حد مجاز است.', en.MIN_LENGTH_SHORT);

/** `limit` is the schema's minLength, when the caller knows it. */
export function fieldMessage(keyword: string, limit?: number): string {
	if (keyword === 'minLength') return limit === 1 ? MIN_EMPTY : MIN_SHORT;
	return FIELDS[keyword] ?? FIELD_FALLBACK;
}
