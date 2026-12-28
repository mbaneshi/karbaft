import { bilingual } from '$lib/i18n';
import type { ModuleTexts } from '$lib/moduleTexts';
import { TEXTS as EN } from './en/texts';
import { TEXTS as PT } from './pt/texts';

/** The id of the module these words belong to (`crates/modules/seo/module.toml`). */
export const MODULE_ID = 'seo';

/** What the dashboard says about this module, in its own folder (see lib/moduleTexts.ts). Persian here, twins in en/ and pt/. */
export const TEXTS: ModuleTexts = bilingual<ModuleTexts>(
{
	about: 'عنوان، توضیح و نشانی اصلی هر صفحه برای جست‌وجوگرها، و برچسب‌های تأیید سایت.',
	feature: 'سئو'
},
EN,
PT
);
