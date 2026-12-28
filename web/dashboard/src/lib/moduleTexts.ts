import type { ScreenGuideText } from '$lib/messages/guides';

/**
 * What a module says to its owner, brought by the module itself. A module's folder (`routes/<module>/`)
 * holds `texts.ts` with the Persian, `en/texts.ts` with the English and `pt/texts.ts` with the
 * Portuguese (the same shape; a language it lacks is a red test naming the key, as for the
 * Portuguese coverage), and may hold `names/en.json` and `names/pt.json` (the translations of the
 * labels its crate sends; lib/serverNames.ts reads them). This file is the ONE place that finds them,
 * by a glob like the menu's, so no shared file has to learn a module's name:
 *   - `guides`: what its screens and records are for, keyed by dashboard address (the shared GUIDES);
 *   - `about`: its sentence on the modules screen (MODULES.about, keyed by the module's id);
 *   - `needs`: what the owner must enter before it works (MODULES.needs);
 *   - `feature`: its name on the usage screen (USAGE.features);
 *   - `inboxSources`: the names of the sources it puts in the inbox (INBOX.sources).
 * Where this would connect to a module's own crate: the module definition could carry the same
 * words in every language (session 6's booking words), and this glob would read them from there.
 */
export interface ModuleTexts {
	guides?: Record<string, ScreenGuideText>;
	about?: string;
	/** What the owner must enter before the module works (the line under it on the modules screen). */
	needs?: string;
	feature?: string;
	inboxSources?: Record<string, string>;
}

interface Brought {
	/** The module's id, as in its `module.toml`. */
	MODULE_ID: string;
	TEXTS: ModuleTexts;
}

const brought = Object.values(import.meta.glob<Brought>('../routes/*/texts.ts', { eager: true }));

/** Every module's guides, one table. */
export const moduleGuides: Record<string, ScreenGuideText> = Object.assign({}, ...brought.map((m) => m.TEXTS.guides ?? {}));

/** One word per module id: what `pick` takes out of each module's texts. */
const byModule = (pick: (t: ModuleTexts) => string | undefined): Record<string, string> =>
	Object.fromEntries(brought.flatMap((m) => (pick(m.TEXTS) === undefined ? [] : [[m.MODULE_ID, pick(m.TEXTS)!]])));

export const moduleAbout = byModule((t) => t.about);
export const moduleNeeds = byModule((t) => t.needs);
export const moduleFeatures = byModule((t) => t.feature);
export const moduleInboxSources: Record<string, string> = Object.assign({}, ...brought.map((m) => m.TEXTS.inboxSources ?? {}));
