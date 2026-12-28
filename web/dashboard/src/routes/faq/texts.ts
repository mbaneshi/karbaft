import { bilingual } from '$lib/i18n';
import type { ModuleTexts } from '$lib/moduleTexts';
import { TEXTS as EN } from './en/texts';
import { TEXTS as PT } from './pt/texts';

/** The id of the module these words belong to (`crates/modules/faq/module.toml`). */
export const MODULE_ID = 'faq';

/** What the dashboard says about this module, in its own folder (see lib/moduleTexts.ts). Persian here, twins in en/ and pt/. */
export const TEXTS: ModuleTexts = bilingual<ModuleTexts>(
{
	guides: {
		'/e/faq_item': { why: 'پرسش‌هایی که مشتری زیاد می‌پرسد.', example: '«ایمپلنت درد دارد؟» و پاسخ کوتاه آن.', steps: ['پرسش را بنویسید', 'پاسخ ساده بدهید', 'منتشر کنید'] }
	},
	about: 'فهرست جداگانهٔ پرسش‌های متداول.',
	feature: 'پرسش‌های متداول'
},
EN,
PT
);
