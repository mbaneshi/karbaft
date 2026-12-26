import { bilingual } from '$lib/i18n';
import { WEEK as EN_WEEK } from '$lib/messages/en/content';
import { WEEK as PT_WEEK } from '$lib/messages/pt/content';

/** Copy for the week plan. */
export const WEEK = bilingual(
	{
		title: 'برنامهٔ هفته',
		intro: 'برای هر روز بگویید کدام نوشته کجا برود. هیچ‌چیز خودبه‌خود فرستاده نمی‌شود.',
		previous: 'هفتهٔ پیش',
		next: 'هفتهٔ بعد',
		thisWeek: 'این هفته',
		plan: 'برنامه‌ریزی نوشته',
		emptyDay: 'چیزی برنامه‌ریزی نشده',
		today: 'امروز',
		missed: 'جا مانده‌ها',
		post: 'نوشته',
		channel: 'کجا برود',
		site: 'سایت',
		bale: 'کانال بله',
		day: 'روز',
		save: 'ثبت در برنامه',
		move: 'جابه‌جا کردن',
		moveTitle: 'جابه‌جا کردن به روز دیگر',
		moveSave: 'جابه‌جا کن',
		remove: 'برداشتن از برنامه',
		cancel: 'انصراف',
		noPosts: 'اول یک نوشته بسازید.',
		newPost: 'نوشتهٔ تازه',
		noChannel: 'برای فرستادن به بله، اول کانال را معرفی کنید.',
		setChannel: 'تنظیم کانال',
		failed: 'انجام نشد:',
		publish: 'منتشر کن',
		publishTitle: 'پیش از انتشار ببینید',
		goesTo: 'می‌رود به:',
		theText: 'همین متن:',
		siteFirst: 'این نوشته هنوز روی سایت نیست؛ اول روی سایت منتشر و بعد به کانال فرستاده می‌شود.',
		noTakeBack: 'پیام کانال را از این‌جا نمی‌توان پس گرفت.',
		confirm: 'بله، منتشر کن',
		looked: 'کانال را نگاه کردم و این نوشته آن‌جا نیست.',
		refusedHelp: 'کانال پیام را نگرفت. تنظیم کانال را ببینید و دوباره بفرستید.',
		unclearHelp: 'جواب کانال نرسید. پیش از فرستادن دوباره، خود کانال را نگاه کنید.',
		noChannelButton: 'کانالی تنظیم نشده؛ تنظیم کانال',
		noBot: 'ربات بلهٔ این سایت هنوز وصل نشده است.',
		states: {
			planned: 'در برنامه',
			missed: 'جا مانده',
			sending: 'در حال فرستادن',
			refused: 'کانال نپذیرفت',
			unclear: 'معلوم نیست رفت یا نه',
			done: 'منتشر شد'
		} as Record<string, string>
	},
	EN_WEEK,
	PT_WEEK
);
