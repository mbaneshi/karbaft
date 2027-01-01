import { bilingual } from '$lib/i18n';
import type { ModuleTexts } from '$lib/moduleTexts';
import { TEXTS as EN } from './en/texts';
import { TEXTS as PT } from './pt/texts';

/** The id of the module these words belong to (`crates/modules/mcp/module.toml`). */
export const MODULE_ID = 'mcp';

/** What the dashboard says about this module, in its own folder (see lib/moduleTexts.ts). Persian here, twins in en/ and pt/. */
export const TEXTS: ModuleTexts = bilingual<ModuleTexts>(
{
	about: 'کلیدهای دسترسی برای عامل‌های بیرونی، مثل دستیار رومیزی یا برنامهٔ گوشی، که به سایت وصل می‌شوند.',
	feature: 'درِ عامل‌های بیرونی (MCP)'
},
EN,
PT
);
