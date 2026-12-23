import { bilingual } from '$lib/i18n';
import { STUDIO as EN_STUDIO } from '$lib/messages/en/studio';
import { faDigits } from '$lib/components/digits';

/** Copy for the studio screens (plain words, Persian digits through `faDigits`). */
export const STUDIO = bilingual(
	{
		title: 'استودیو',
		intro: 'کاروسل بسازید: چند صفحهٔ متن و رنگ که به تصویر آماده برای انتشار تبدیل می‌شود.',
		off: 'بخش استودیو برای این سایت روشن نیست.',
		newCarousel: 'کاروسل جدید',
		none: 'هنوز کاروسلی نساخته‌اید',
		noneText: 'با «کاروسل جدید» شروع کنید؛ هر صفحه یک عنوان، یک متن و یک رنگ زمینه دارد.',
		name: 'نام کاروسل',
		nameHint: 'فقط برای پیدا کردنش در این فهرست است و روی تصویر نمی‌آید.',
		create: 'بساز',
		cancel: 'انصراف',
		createFailed: 'کاروسل ساخته نشد:',
		open: 'باز کردن',

		back: 'همهٔ کاروسل‌ها',
		pages: 'صفحه‌ها',
		pageN: (n: number) => `صفحهٔ ${faDigits(n)}`,
		addPage: 'صفحهٔ جدید',
		removePage: 'حذف این صفحه',
		noPages: 'این کاروسل هنوز صفحه‌ای ندارد',
		noPagesText: 'اولین صفحه را اضافه کنید.',
		pageTitle: 'عنوان',
		pageBody: 'متن',
		background: 'رنگ زمینه',
		siteColours: 'رنگ‌های سایت',
		primaryColour: 'اصلی',
		accentColour: 'تأکید',
		pickColor: 'انتخاب رنگ زمینه',
		previewOf: (n: number) => `پیش‌نمایش صفحهٔ ${faDigits(n)}`,
		previewHint: 'پیش‌نمایش همان تصویری است که در خروجی ذخیره می‌شود.',
		saving: 'در حال ذخیره…',
		saved: 'ذخیره شد',
		unsaved: 'ذخیره‌نشده',
		saveFailed: 'ذخیره نشد:',
		conflict: 'این کاروسل در جای دیگری عوض شده است. صفحه را تازه کنید.',
		reload: 'تازه کردن',
		notEditable: 'این سند با ابزار دیگری ساخته شده و در این صفحه ویرایش نمی‌شود.',
		tooManyPages: 'یک کاروسل بیشتر از ۲۰ صفحه نمی‌شود.',

		export: 'خروجی تصویر',
		exporting: 'در حال ساخت تصویرها…',
		exported: (n: number) => `${faDigits(n)} تصویر در «فایل‌ها»ی همین سایت ذخیره شد.`,
		exportFailed: 'خروجی ساخته نشد:',
		exportNeedsSave: 'اول صبر کنید تا تغییرها ذخیره شود.',
		files: 'تصویرهای خروجی',
		download: 'دریافت',
		downloadFailed: 'دریافت نشد:',
		allFiles: 'همهٔ فایل‌ها',

		/** Why a page could not be drawn, by the server's code. */
		renderError: (code?: string) =>
			({
				'studio.render.uncovered': 'در متن این صفحه نویسه‌ای هست که قلم آن را ندارد (مثل پیکان یا شکلک). آن را بردارید.',
				'studio.render.overflow': 'متن این صفحه در تصویر جا نمی‌شود. کوتاه‌ترش کنید.',
				'studio.render.page_budget': 'متن این صفحه بیشتر از اندازهٔ یک تصویر است. کوتاه‌ترش کنید.',
				'server.busy': 'سرور مشغول است؛ چند لحظهٔ دیگر دوباره امتحان کنید.',
				'studio.render.unsupported': 'این صفحه چیزی دارد که هنوز رسم نمی‌شود.',
				'studio.render.no_such_page': 'این صفحه دیگر وجود ندارد.',
				'studio.render.canvas_too_large': 'اندازهٔ تصویر بزرگ‌تر از حد مجاز است.'
			})[code ?? ''] ?? 'این صفحه رسم نشد. دوباره امتحان کنید.'
	},
	EN_STUDIO
);
