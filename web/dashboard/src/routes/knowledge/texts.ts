import { bilingual } from '$lib/i18n';
import type { ModuleTexts } from '$lib/moduleTexts';
import { TEXTS as EN } from './en/texts';
import { TEXTS as PT } from './pt/texts';

/** The id of the module these words belong to (`crates/modules/knowledge/module.toml`). */
export const MODULE_ID = 'knowledge';

/** What the dashboard says about this module, in its own folder (see lib/moduleTexts.ts). Persian here, twins in en/ and pt/. */
export const TEXTS: ModuleTexts = bilingual<ModuleTexts>(
{
	guides: {
		'/e/kb_source': { why: 'متن‌هایی که دستیار از روی آن‌ها پاسخ می‌دهد.', example: 'برگهٔ قیمت و ساعت کاری.', steps: ['متن را اضافه کنید', 'ذخیره کنید', 'از دستیار بپرسید'] }
	},
	about: 'منبع‌های دانش برای دستیار هوشمند.',
	feature: 'دانش'
},
EN,
PT
);
