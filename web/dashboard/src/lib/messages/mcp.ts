import { bilingual } from '$lib/i18n';
import { MCP as EN_MCP, MCP_ERRORS as EN_MCP_ERRORS } from './en/mcp';

/** Copy for the access keys of outside assistants (the MCP door, #459). */
export const MCP = bilingual({
	nav: 'دستیارهای بیرونی',
	title: 'دسترسی دستیارهای بیرونی',
	intro:
		'با یک کلید دسترسی، دستیار هوش مصنوعیِ بیرون از این سایت (روی رایانه، گوشی یا یک سرویس دیگر) می‌تواند با استاندارد MCP با سایت کار کند. فقط فیلدهایی را می‌خواند که سایت برای دستیار باز گذاشته است. هیچ چیزی را خودش عوض نمی‌کند: هر تغییری که بخواهد، در صندوق شما می‌ماند تا تأیید کنید.',
	newTitle: 'کلید تازه',
	label: 'نام',
	labelHint: 'چه چیزی از این کلید استفاده می‌کند؛ مثلاً «دستیار رایانه». همین نام را در صندوق می‌بینید.',
	scopeTitle: 'کلید به چه چیزی دسترسی دارد',
	scopeAll: 'هر چه سایت برای دستیارها باز گذاشته',
	scopeSome: 'این کلید را به چند بخش محدود کن',
	scopeNone: 'دست‌کم یکی را انتخاب کنید.',
	noTypes: 'هنوز هیچ بخشی از این سایت برای دستیارها باز نیست.',
	can: { read: 'خواندن', propose: 'پیشنهاد تغییر' },
	create: 'ساخت کلید',
	createdTitle: 'کلید تازهٔ شما',
	createdOnce: 'همین حالا آن را کپی کنید. فقط همین یک بار نشان داده می‌شود و سایت نسخه‌ای برای نمایش دوباره نگه نمی‌دارد.',
	key: 'کلید',
	address: 'نشانی',
	copy: 'کپی',
	copied: 'کپی شد.',
	copyFailed: 'کپی نشد. متن را انتخاب و دستی کپی کنید.',
	howTo: 'در دستیار خود یک سرور MCP با این نشانی اضافه کنید و کلید را در سرآیند «Authorization: Bearer <کلید>» بفرستید.',
	done: 'ذخیره کردم',
	listTitle: 'کلیدهای فعال',
	empty: 'هنوز کلیدی نیست.',
	emptyText: 'برای وصل‌کردن یک دستیار بیرونی، یک کلید بسازید.',
	created: 'ساخته‌شده',
	expires: 'پایان',
	lastUsed: 'آخرین استفاده',
	never: 'هنوز استفاده نشده',
	scope: 'دسترسی',
	all: 'هر چه باز است',
	revoke: 'لغو',
	revokeSure: 'برای همیشه لغو شود؟',
	revokeYes: 'بله، لغو کن',
	cancel: 'انصراف',
	revoked: 'کلید لغو شد و دیگر کار نمی‌کند.',
	off: 'این بخش برای این سایت روشن نیست.'
}, EN_MCP);

/** Persian copy for a refused key, by error code. */
export const MCP_ERRORS: Record<string, string> = bilingual({
	'mcp.too_many_keys': 'به بیشترین تعداد کلید رسیده‌اید. اول یکی را لغو کنید.',
	'mcp.types': 'بخش‌های انتخاب‌شده درست نیستند.',
	length: 'نام باید ۱ تا ۶۰ نویسه باشد.'
}, EN_MCP_ERRORS);
