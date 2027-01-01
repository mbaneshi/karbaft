import { afterEach, describe, expect, it, vi } from 'vitest';
import MODULE_LIST from './messages/fixtures/module-entities.json';

/**
 * Every module's card on the modules screen has its sentence in every language, so the next module
 * cannot be missing one. The list is the one the fixtures keep: every key but the note.
 * Table rows are checked by crates/server/tests/site_data_texts.rs (their sentence comes from the crate).
 */
// The site itself (pages, posts, pieces) is not a module and has no card.
const MODULES = Object.keys(MODULE_LIST).filter((k) => !k.startsWith('_') && k !== 'site');

afterEach(() => localStorage.removeItem('karb.dashboard.lang'));

describe('every module has a sentence on its card in every language', () => {
	for (const lang of ['fa', 'en', 'pt'] as const) {
		it(`${lang}`, async () => {
			localStorage.setItem('karb.dashboard.lang', lang);
			vi.resetModules();
			const { moduleAbout } = await import('$lib/moduleTexts');
			const { MODULES: SHARED } = await import('$lib/messages/modules');
			const missing = MODULES.filter((m) => !(moduleAbout[m] ?? SHARED.about[m]));
			expect(missing, `no sentence in ${lang}`).toEqual([]);
		});
	}
});
