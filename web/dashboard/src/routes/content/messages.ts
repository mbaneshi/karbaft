import { bilingual } from '$lib/i18n';
import { WEEK as EN_WEEK } from '$lib/messages/en/content';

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
		states: {
			planned: 'در برنامه',
			missed: 'جا مانده',
			sending: 'در حال فرستادن',
			refused: 'کانال نپذیرفت',
			unclear: 'معلوم نیست رفت یا نه',
			done: 'منتشر شد'
		} as Record<string, string>
	},
	EN_WEEK
);
