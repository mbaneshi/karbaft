import { bilingual } from '$lib/i18n';
import type { ModuleTexts } from '$lib/moduleTexts';
import { TEXTS as EN } from './en/texts';
import { TEXTS as PT } from './pt/texts';

/** The id of the module these words belong to (`crates/modules/crm/module.toml`). */
export const MODULE_ID = 'crm';

/**
 * What the dashboard says about the customer module, in its own folder: the guides of its screens
 * and of its records, its sentence on the modules screen, its name on the usage screen, and the
 * name of its source in the inbox. Persian here, English in en/texts.ts, Portuguese in pt/texts.ts;
 * the shared dashboard finds this file by a glob (lib/moduleTexts.ts) and knows no name in it.
 */
export const TEXTS: ModuleTexts = bilingual<ModuleTexts>(
{
	guides: {
		'/e/crm_business': { why: 'شرکت‌ها و مطب‌هایی که با آن‌ها کار دارید؛ هر مشتری یا سرنخ یک کسب‌وکار است.', example: 'یک داروخانهٔ همکار.', related: 'هر کسب‌وکار مخاطبان و فرصت‌های فروش خودش را دارد، و هر فرصت فعالیت‌های خودش را.', steps: ['کسب‌وکار را ثبت کنید', 'مخاطبش را اضافه کنید', 'فرصت فروش بسازید'] },
		'/e/crm_contact': { why: 'آدم‌های هر کسب‌وکار؛ نام، سمت و راه تماس.', example: 'مسئول خرید یک شرکت.', related: 'هر مخاطب به یک کسب‌وکار وصل است؛ اول کسب‌وکار را ثبت کنید.', steps: ['نام و راه تماس را ثبت کنید', 'به کسب‌وکار وصلش کنید', 'فعالیت‌ها را بنویسید'] },
		'/e/crm_opportunity': { why: 'هر قرارداد احتمالی با یک کسب‌وکار، و اینکه در کدام مرحله است.', example: 'پیشنهاد قیمت سایت برای یک دفتر وکالت.', related: 'هر فرصت به یک کسب‌وکار وصل است؛ «خط فروش» همین فرصت‌ها را ستون‌به‌ستون نشان می‌دهد.', steps: ['فرصت را بسازید', 'مرحله را تعیین کنید', 'پیگیری را ثبت کنید'] },
		'/e/crm_activity': { why: 'تماس‌ها، جلسه‌ها و کارهای پیگیری هر فرصت فروش، انجام‌شده یا پیش رو.', example: '«شنبه تماس بگیرم».', related: 'هر فعالیت به یک فرصت فروش وصل است، و هر فرصت به یک کسب‌وکار.', steps: ['فعالیت را بنویسید', 'تاریخ بگذارید', 'ذخیره کنید'] },
		'/crm': { why: 'همان فرصت‌های فروش به‌صورت ستون‌های مرحله؛ کارت‌ها را جابه‌جا کنید.', example: 'سه پیشنهاد منتظر پاسخ‌اند.', related: 'هر کارت یک «فرصت فروش» است؛ مرحله‌ای که این‌جا عوض کنید، در فهرست فرصت‌ها هم عوض می‌شود.', steps: ['ستون‌ها را ببینید', 'فرصت را جابه‌جا کنید', 'پیگیری بگذارید'] },
		'/sales': { why: 'همهٔ فرصت‌ها در یک نگاه، با شهر، تلفن، مرحله و پیگیری بعدی.', example: 'دو کلینیک امروز پیگیری می‌خواهند.', related: 'همان فرصت‌های «خط فروش» است؛ برای تغییر مرحله، فرصت را باز کنید یا به خط فروش بروید.', steps: ['عقب‌افتاده‌ها را ببینید', 'با فیلتر مرحله یا شهر کوتاه کنید', 'فرصت را باز کنید'] },
	},
	about: 'مدیریت کامل مشتریان: کسب‌وکارها، مخاطبان، فرصت‌های فروش و خط فروش.',
	feature: 'مشتریان',
	inboxSources: { crm_outreach_draft: 'پیام آمادهٔ ارسال', crm_unreadable_no: 'پروندهٔ خوانده‌نشده' }
},
EN,
PT
);
