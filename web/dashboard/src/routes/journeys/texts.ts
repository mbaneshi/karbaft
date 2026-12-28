import { bilingual } from '$lib/i18n';
import type { ModuleTexts } from '$lib/moduleTexts';
import { TEXTS as EN } from './en/texts';
import { TEXTS as PT } from './pt/texts';

/** The id of the module these words belong to (`crates/modules/journeys/module.toml`). */
export const MODULE_ID = 'journeys';

/** What the dashboard says about this module, in its own folder (see lib/moduleTexts.ts). Persian here, twins in en/ and pt/. */
export const TEXTS: ModuleTexts = bilingual<ModuleTexts>(
{
	about: 'مسیرهای گام‌به‌گام که بازدیدکننده را از نقطهٔ شروعش تا هدفش راهنمایی می‌کنند.',
	feature: 'سفرها'
},
EN,
PT
);
