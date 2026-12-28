import { bilingual } from '$lib/i18n';
import type { ModuleTexts } from '$lib/moduleTexts';
import { TEXTS as EN } from './en/texts';
import { TEXTS as PT } from './pt/texts';

/** The id of the module these words belong to (`crates/modules/leads/module.toml`). */
export const MODULE_ID = 'leads';

/** What the dashboard says about this module, in its own folder (see lib/moduleTexts.ts). Persian here, twins in en/ and pt/. */
export const TEXTS: ModuleTexts = bilingual<ModuleTexts>(
{
	guides: {
		'/e/lead': { why: 'کسانی که از سایت درخواست فرستاده‌اند.', example: 'مریمی برای معاینه شماره گذاشته است.', steps: ['درخواست تازه را باز کنید', 'تماس بگیرید', 'وضعیت را ثبت کنید'] }
	},
	about: 'پیام‌ها و درخواست‌هایی که بازدیدکننده‌ها از فرم‌های سایت می‌فرستند.',
	feature: 'سرنخ‌ها'
},
EN,
PT
);
