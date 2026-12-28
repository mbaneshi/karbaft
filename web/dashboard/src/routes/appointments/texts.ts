import { bilingual } from '$lib/i18n';
import type { ModuleTexts } from '$lib/moduleTexts';
import { TEXTS as EN } from './en/texts';
import { TEXTS as PT } from './pt/texts';

/** The id of the module these words belong to (`crates/modules/appointments/module.toml`). */
export const MODULE_ID = 'appointments';

/** What the dashboard says about this module, in its own folder (see lib/moduleTexts.ts). Persian here, twins in en/ and pt/. */
export const TEXTS: ModuleTexts = bilingual<ModuleTexts>(
{
	guides: {
		'/e/location': { why: 'مکان‌هایی که نوبت می‌دهید.', example: 'مطب ملاصدرا.', steps: ['مکان را ثبت کنید', 'خدمت‌ها را اضافه کنید', 'ساعت کاری بگذارید'] },
		'/e/service': { why: 'کاری که مشتری برایش نوبت می‌گیرد.', example: '«معاینه»، ۳۰ دقیقه.', steps: ['خدمت را بسازید', 'مدت را تعیین کنید', 'به ارائه‌دهنده وصل کنید'] },
		'/e/provider': { why: 'کسی که خدمت را انجام می‌دهد.', example: 'خانم یا آقای نمونه.', steps: ['نام را ثبت کنید', 'خدمت‌هایش را وصل کنید', 'ساعت‌هایش را بگذارید'] },
		'/e/provider_service': { why: 'اینکه چه کسی کدام خدمت را می‌دهد.', example: 'خانم نمونه: یک خدمت.', steps: ['ارائه‌دهنده را انتخاب کنید', 'خدمت را انتخاب کنید', 'ذخیره کنید'] },
		'/e/resource_pool': { why: 'چیزهای مشترکی که نوبت لازم دارد.', example: 'اتاق یا یونیت.', steps: ['گروه را بسازید', 'واحدها را اضافه کنید', 'به خدمت وصل کنید'] },
		'/e/resource_unit': { why: 'هر واحد از یک گروه منابع.', example: 'یونیت شمارهٔ ۲.', steps: ['گروه را انتخاب کنید', 'نام واحد را بنویسید', 'ذخیره کنید'] },
		'/e/service_requirement': { why: 'منبعی که یک خدمت لازم دارد.', example: 'ایمپلنت یک یونیت می‌خواهد.', steps: ['خدمت را انتخاب کنید', 'منبع را انتخاب کنید', 'ذخیره کنید'] },
		'/e/availability_rule': { why: 'ساعت‌های تکرارشوندهٔ کاری.', example: 'شنبه‌ها ۹ تا ۱۳.', steps: ['روز را انتخاب کنید', 'ساعت شروع و پایان بدهید', 'ذخیره کنید'] },
		'/e/availability_override': { why: 'استثنای یک روز خاص.', example: 'پنجشنبه تعطیل است.', steps: ['تاریخ را انتخاب کنید', 'باز یا بسته را تعیین کنید', 'ذخیره کنید'] },
		'/e/booking': { why: 'همهٔ نوبت‌های ثبت‌شده.', example: 'نوبت ساعت ۱۰ شنبه.', steps: ['نوبت را پیدا کنید', 'جزئیات را ببینید', 'وضعیت را به‌روز کنید'] },
		'/e/booking_settings': { why: 'قاعده‌های نوبت‌گیری.', example: 'تا چند روز جلوتر نوبت داده شود.', steps: ['تنظیم را باز کنید', 'عدد را تغییر دهید', 'ذخیره کنید'] },
		'/appointments': { why: 'نوبت‌های امروز و روزهای بعد.', example: 'می‌بینید ساعت ۱۱ خالی است.', steps: ['روز را انتخاب کنید', 'نوبت را باز کنید', 'حاضر یا غایب را ثبت کنید'] },
		'/appointments/closed': { why: 'روزی که نیستید ببندید.', example: 'فردا تعطیل است.', steps: ['روز را انتخاب کنید', 'تعطیل یا باز را بزنید', 'ثبت کنید'] },
		'/appointments/settings': { why: 'پیامک‌ها و قاعده‌های نوبت‌دهی.', example: 'یادآوری یک روز قبل.', steps: ['گزینه را تغییر دهید', 'متن را ببینید', 'ذخیره کنید'] },
	},
	about: 'نوبت‌دهی آنلاین، روز کاری، پزشکان یا کارشناسان و خدمات.',
	needs: 'پیش از آن‌که بازدیدکننده‌ها بتوانند نوبت بگیرند، باید شعبه، خدمت، پزشک یا کارشناس و ساعت کاری را خودتان وارد کنید.',
	feature: 'نوبت‌دهی'
},
EN,
PT
);
