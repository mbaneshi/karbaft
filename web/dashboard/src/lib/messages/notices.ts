import { bilingual } from '$lib/i18n';
import { NOTICES as EN_NOTICES, NOTICE_ERRORS as EN_NOTICE_ERRORS } from './en/notices';

/** Copy for the addresses the site tells when a request arrives (#459). */
export const NOTICES = bilingual({
	nav: 'خبر رسیدن درخواست',
	title: 'خبر رسیدن درخواست به برنامهٔ شما',
	intro:
		'وقتی درخواست تازه‌ای می‌رسد، سایت به نشانی برنامهٔ شما خبر می‌دهد. در خبر فقط نوع و شناسهٔ آن است، نه نام و شماره و متن.',
	newTitle: 'نشانی تازه',
	url: 'نشانی',
	urlHint: 'نشانی https روی اینترنت که برنامهٔ شما در آن منتظر است.',
	eventsTitle: 'از چه چیزی خبر بدهد',
	events: {
		'lead.created': 'درخواست تماس تازه',
		'shop_request.created': 'سفارش تازهٔ فروشگاه',
		'booking.created': 'نوبت تازه',
		test: 'پیام آزمایشی'
	},
	pick: 'دست‌کم یکی را انتخاب کنید.',
	add: 'افزودن نشانی',
	secretTitle: 'رمز امضای این نشانی',
	secretOnce: 'همین حالا آن را کپی کنید و در برنامهٔ خود بگذارید. فقط همین یک بار نشان داده می‌شود.',
	secret: 'رمز امضا',
	copy: 'کپی',
	copied: 'کپی شد.',
	copyFailed: 'کپی نشد. متن را انتخاب و دستی کپی کنید.',
	done: 'ذخیره کردم',
	listTitle: 'نشانی‌ها',
	stopped: 'خاموش شده',
	why: {
		failures: 'سایت پس از ۲۰ تلاش ناموفق پشت سر هم آن را خاموش کرد. برای روشن‌کردن دوباره، آن را بردارید و از نو بیفزایید.',
		no_access: 'کسی که آن را افزوده دیگر اجازهٔ این کار را ندارد. برای روشن‌کردن دوباره، آن را بردارید و از نو بیفزایید.'
	},
	drop: 'برداشتن',
	empty: 'هنوز نشانی‌ای نیست.',
	emptyText: 'برای اینکه برنامهٔ شما از درخواست‌ها باخبر شود، نشانی آن را بیفزایید.',
	last: 'آخرین خبر',
	none: 'هنوز چیزی فرستاده نشده',
	sent: 'رسید',
	waiting: 'در صف فرستادن',
	retrying: 'نرسید؛ دوباره فرستاده می‌شود',
	failed: 'نرسید',
	lost: 'خبرهایی که نرسیدند',
	test: 'فرستادن پیام آزمایشی',
	testQueued: 'پیام آزمایشی در صف است؛ نتیجه همین‌جا دیده می‌شود.',
	testWaiting: 'یک پیام آزمایشی هنوز در راه است.',
	off: 'خاموش کن',
	offSure: 'دیگر چیزی به این نشانی نرود و رمزش پاک شود؟',
	offYes: 'بله، خاموش کن',
	cancel: 'انصراف',
	offDone: 'خاموش شد. برای روشن‌کردن دوباره، نشانی را از نو بیفزایید.'
}, EN_NOTICES);

/** Persian copy for a refused address, by error code. */
export const NOTICE_ERRORS: Record<string, string> = bilingual({
	'mcp.notice_url': 'نشانی باید با https:// شروع شود و نام کاربری در آن نباشد.',
	'mcp.notice_events': 'دست‌کم یکی را انتخاب کنید.',
	'mcp.too_many_notices': 'به بیشترین تعداد نشانی رسیده‌اید. اول یکی را خاموش کنید.',
	length: 'نشانی کوتاه‌تر یا بلندتر از اندازه است.'
}, EN_NOTICE_ERRORS);
